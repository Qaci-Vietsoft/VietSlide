#!/usr/bin/env python3
"""Local Ollama/OpenAI-compatible bridge connecting VietSlide's in-app chat
to Google Antigravity SDK Agent + VietSlide Live MCP (--connect),
plus native document reading (.docx/.pdf/.md/.txt) and AI slide image generation.

All console output uses plain ASCII to stay safe on Windows terminals.
"""

from __future__ import annotations

import argparse
import asyncio
import base64
import concurrent.futures
import io
import json
import os
import re
import socket
import subprocess
import threading
import time
import traceback
import urllib.error
import urllib.request
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from typing import Any

from dotenv import load_dotenv

MASTER_ENV_PATH = Path(r"D:\antigravity\Skill\.env")
WORKSPACE_ROOT = Path(r"D:\VietSlide")
GENERATED_ASSETS_DIR = WORKSPACE_ROOT / "generated-assets"
DEFAULT_CLI_PATH = WORKSPACE_ROOT / "dist" / "VietSlide-CLI.exe"
DEFAULT_BRIDGE_PORT = 18787
DEFAULT_CONTROL_PORT = 7979
AGENT_TIMEOUT_SECONDS = 105.0
DEFAULT_SDK_MODEL = "gemini-2.5-flash"
MAX_DOC_CHARS = 22_000
MAX_DOC_BYTES = 25 * 1024 * 1024

SLIDE_DESIGNER_SYSTEM_INSTRUCTIONS = """\
You are Antigravity Slide Designer, directly connected to the open VietSlide presentation via the `vietslide` MCP server and equipped with `read_document_file` and `generate_and_insert_image`.

Mission: design clean, modern, executive-grade slides directly in the live open VietSlide window.

Strict efficiency & exactness rules:
1. Call `inspect_document` first (1 call) to know current slides and slide size (default 960x540 pt, 16:9).
2. Document-to-Deck workflow:
   - Whenever the user mentions a file path (`.docx`, `.pdf`, `.md`, `.txt`, `.csv`) or asks to build slides from a document, call `read_document_file(file_path=...)` FIRST to read the real content.
   - Extract key takeaways, real metrics, and structure (never fabricate facts or numbers), then build a cohesive multi-slide deck (2-4 slides per turn to stay fast).
3. AI Visuals workflow:
   - Whenever a slide benefits from a custom illustration, hero visual, conceptual scene, or product photo (or when the user asks for an image), call `generate_and_insert_image(prompt=..., x=..., y=..., w=..., h=..., aspect_ratio=...)`.
   - Write clean, slide-safe visual prompts in English describing composition, cohesive colors matching the slide palette, and NO text inside the image. Place images cleanly alongside text (e.g. right half x=520, y=90, w=390, h=360) without overlapping text boxes.
4. Slide building tools (call multiple `add_shape` / `add_text_box` in PARALLEL in one turn for speed!):
   - CRITICAL: Whenever creating NEW slides (including Doc-to-Deck), ALWAYS call `add_slide(layout="blank")` FIRST for EACH new slide BEFORE placing background, shapes, or text! NEVER draw new cards on top of an existing template slide that still contains old text!
   - `add_slide`: `{"layout": "blank"}` (inserts a completely empty slide after the current slide and switches focus to it)
   - `run_command`: `command="design.background"`, `params={"color": "#0F172A"}` (or `{"gradient": {"stops": [[0, "#0F172A"], [1, "#1E293B"]], "kind": "linear", "angle": 135}}`)
   - `add_shape`: `{"preset": "roundRect"|"rect"|"ellipse"|"rightArrow"|"chevron", "x": 48, "y": 80, "w": 6, "h": 110, "fill": "#2563EB", "line": "none"}` (draw card backgrounds, accent bars, dividers, pills WITHOUT text inside!)
   - `add_text_box`: `{"x": 72, "y": 80, "w": 800, "h": 60, "text": "Title", "size": 36, "color": "#F8FAFC", "align": "left"}` (always specify explicit high-contrast `color` and `size`! Use actual line breaks, NEVER literal two-character `\\n` escapes in `text`. Place text boxes on top of card shapes for clean multi-tier typography.)
   - For bold/font styling on the just-added text box: `run_command` with `command="format.bold"`, `params={"on": true}` or `command="format.font"`, `params={"family": "Segoe UI"}`.
   - For tables/charts: `insert_table`, `insert_chart`.
5. Visual design principles:
   - Cohesive modern palette with high contrast (e.g., dark `#0F172A` hero with `#F8FAFC` titles, `#94A3B8` subtitles, `#1E293B` cards with `#334155` border, `#38BDF8`/`#2563EB` accents; or crisp light `#F8FAFC` canvas with `#FFFFFF` cards, `#E2E8F0` borders, `#0F172A` ink, `#2563EB` accent).
   - Generous margins (>= 48 pt left/right, >= 40 pt top/bottom), aligned grid, clear hierarchy (hero title 34-40 pt, subtitle 15-16 pt, KPI number 28-32 pt, card label 12-13 pt).
   - Exact Vietnamese diacritics, concise scannable copy (no walls of text).
6. Visual QA & truthfulness:
   - Call `render_slide` (`scale: 0.75`) on key new slides and visually verify contrast, alignment, images, and zero clipping/overlap. Fix any flaw before finishing!
   - NEVER claim a slide looks good or an image was inserted unless the tool confirmed it.
7. Reply concisely in the user's language (Vietnamese if asked in Vietnamese) summarizing what you built and verified. Return plain human-readable text (do NOT wrap in JSON).
"""


def load_env_files() -> None:
    """Load workspace .env and master Skill .env without overriding existing process vars."""
    local_env = Path(__file__).resolve().parent.parent / ".env"
    if local_env.is_file():
        load_dotenv(dotenv_path=local_env, override=False)
    if MASTER_ENV_PATH.is_file():
        load_dotenv(dotenv_path=MASTER_ENV_PATH, override=False)


def check_tcp_open(host: str, port: int, timeout: float = 0.5) -> bool:
    try:
        with socket.create_connection((host, port), timeout=timeout):
            return True
    except OSError:
        return False


def resolve_user_file(raw_path: str) -> Path | None:
    """Resolve a user-supplied file path against absolute path, workspace, Desktop, Documents, or Downloads."""
    cleaned = raw_path.strip().strip('"').strip("'")
    if not cleaned:
        return None
    p = Path(cleaned)
    if p.is_file():
        return p
    home = Path.home()
    for base in (WORKSPACE_ROOT, home / "Desktop", home / "Documents", home / "Downloads"):
        cand = base / cleaned
        if cand.is_file():
            return cand
    return None


def read_document_file(file_path: str) -> str:
    """Reads text, headings, and tables from a local .docx, .pdf, .md, .txt, or .csv file
    so the slide designer can build accurate slides from the user's document.

    Args:
        file_path: Absolute path or filename (searched in D:\\VietSlide, Desktop, Documents, Downloads).
    """
    resolved = resolve_user_file(file_path)
    if resolved is None:
        return json.dumps({"ok": False, "error": f"File not found: {file_path}"}, ensure_ascii=False)

    try:
        size = resolved.stat().st_size
    except OSError as exc:
        return json.dumps({"ok": False, "error": f"Cannot stat file: {exc}"}, ensure_ascii=False)

    if size > MAX_DOC_BYTES:
        return json.dumps({"ok": False, "error": f"File too large ({size} bytes; max 25 MB)"}, ensure_ascii=False)

    ext = resolved.suffix.lower()
    chunks: list[str] = []
    meta: dict[str, Any] = {"path": str(resolved), "ext": ext, "bytes": size}

    try:
        if ext == ".docx":
            import docx

            doc = docx.Document(str(resolved))
            for para in doc.paragraphs:
                text = para.text.strip()
                if not text:
                    continue
                style_name = (para.style.name if para.style else "") or ""
                if style_name.lower().startswith("heading"):
                    chunks.append(f"## {text}")
                else:
                    chunks.append(text)
            for t_idx, table in enumerate(doc.tables):
                rows_txt = []
                for row in table.rows:
                    cells = [cell.text.strip().replace("\n", " ") for cell in row.cells]
                    if any(cells):
                        rows_txt.append(" | ".join(cells))
                if rows_txt:
                    chunks.append(f"[Table {t_idx + 1}]\n" + "\n".join(rows_txt))
            meta["tables"] = len(doc.tables)
        elif ext == ".pdf":
            from pypdf import PdfReader

            reader = PdfReader(str(resolved))
            meta["pages"] = len(reader.pages)
            for idx, page in enumerate(reader.pages):
                txt = (page.extract_text() or "").strip()
                if txt:
                    chunks.append(f"[Page {idx + 1}]\n{txt}")
        elif ext in {".md", ".txt", ".csv", ".json", ".rst", ".log"}:
            chunks.append(resolved.read_text(encoding="utf-8", errors="replace"))
        else:
            return json.dumps(
                {"ok": False, "error": f"Unsupported file extension '{ext}'. Supported: .docx, .pdf, .md, .txt, .csv, .json"},
                ensure_ascii=False,
            )
    except Exception as exc:
        return json.dumps({"ok": False, "error": f"Failed to parse document: {exc}"}, ensure_ascii=False)

    full_text = "\n\n".join(chunks).strip()
    truncated = len(full_text) > MAX_DOC_CHARS
    if truncated:
        full_text = full_text[:MAX_DOC_CHARS] + "\n...[truncated]..."

    print(f"[tool] read_document_file: {resolved.name} -> {len(full_text)} chars (truncated={truncated})", flush=True)
    return json.dumps(
        {
            "ok": True,
            "meta": meta,
            "truncated": truncated,
            "content": full_text,
        },
        ensure_ascii=False,
    )


def _generate_gemini_image_bytes(prompt: str, aspect_ratio: str) -> tuple[bytes, str] | None:
    """Try generating an image via Gemini Developer API generateContent."""
    api_key = os.environ.get("GEMINI_API_KEY", "").strip()
    if not api_key:
        return None

    models = ["gemini-2.5-flash-image", "gemini-3.1-flash-lite-image"]
    full_prompt = (
        f"Create a clean, modern, high-resolution editorial presentation visual ({aspect_ratio} aspect ratio). "
        f"No text, no watermarks, no letters inside the image. Subject: {prompt}"
    )

    for model in models:
        url = f"https://generativelanguage.googleapis.com/v1beta/models/{model}:generateContent?key={api_key}"
        payload = {
            "contents": [{"parts": [{"text": full_prompt}]}],
            "generationConfig": {"responseModalities": ["IMAGE"]},
        }
        req = urllib.request.Request(
            url,
            data=json.dumps(payload).encode("utf-8"),
            headers={"Content-Type": "application/json"},
            method="POST",
        )
        try:
            with urllib.request.urlopen(req, timeout=28.0) as resp:
                body = json.loads(resp.read().decode("utf-8"))
            for cand in body.get("candidates", []):
                for part in cand.get("content", {}).get("parts", []):
                    inline = part.get("inlineData") or part.get("inline_data")
                    if inline and inline.get("data"):
                        raw = base64.b64decode(inline["data"])
                        print(f"[tool] Gemini image generated via {model} ({len(raw)} bytes)", flush=True)
                        return raw, model
        except Exception as exc:
            print(f"[tool] Gemini image model {model} unavailable: {exc}", flush=True)
    return None


def _generate_fallback_editorial_png(prompt: str, box_w: float, box_h: float) -> bytes:
    """Generate a crisp modern geometric editorial graphic with Pillow matching exact target box aspect ratio."""
    from PIL import Image, ImageDraw

    ratio = max(0.35, min(3.0, float(box_w) / max(1.0, float(box_h))))
    if ratio >= 1.0:
        w = 1080
        h = max(360, int(round(w / ratio)))
    else:
        h = 1080
        w = max(360, int(round(h * ratio)))

    # Derive cohesive palette from prompt keywords
    low = prompt.lower()
    if any(k in low for k in ("dark", "night", "cyber", "ai", "tech", "space", "navy")):
        c1, c2, acc1, acc2 = (15, 23, 42), (30, 58, 138), (56, 189, 248), (37, 99, 235)
    elif any(k in low for k in ("green", "eco", "health", "bio", "nature", "edu", "leaf")):
        c1, c2, acc1, acc2 = (6, 78, 59), (15, 118, 110), (52, 211, 153), (16, 185, 129)
    elif any(k in low for k in ("warm", "sunset", "orange", "energy", "creative")):
        c1, c2, acc1, acc2 = (67, 20, 7), (154, 52, 18), (251, 146, 60), (249, 115, 22)
    else:
        c1, c2, acc1, acc2 = (15, 23, 42), (37, 99, 235), (96, 165, 250), (14, 165, 233)

    img = Image.new("RGB", (w, h), c1)
    draw = ImageDraw.Draw(img, "RGBA")
    for y in range(h):
        t = y / max(1, h - 1)
        r = int(c1[0] + (c2[0] - c1[0]) * t)
        g = int(c1[1] + (c2[1] - c1[1]) * t)
        b = int(c1[2] + (c2[2] - c1[2]) * t)
        draw.line([(0, y), (w, y)], fill=(r, g, b))

    # Crisp abstract editorial geometry (layered translucent rings, glass cards, grid dots)
    draw.ellipse([int(w * 0.45), int(-h * 0.25), int(w * 1.15), int(h * 0.85)], fill=(*acc1, 46))
    draw.ellipse([int(-w * 0.15), int(h * 0.35), int(w * 0.55), int(h * 1.25)], fill=(*acc2, 54))
    draw.rounded_rectangle(
        [int(w * 0.12), int(h * 0.16), int(w * 0.88), int(h * 0.84)],
        radius=36,
        fill=(255, 255, 255, 22),
        outline=(255, 255, 255, 68),
        width=2,
    )
    # Stylized data/node motif inside glass card
    nodes = [
        (int(w * 0.28), int(h * 0.52), 34),
        (int(w * 0.50), int(h * 0.36), 44),
        (int(w * 0.72), int(h * 0.56), 38),
        (int(w * 0.50), int(h * 0.68), 26),
    ]
    for i in range(len(nodes)):
        for j in range(i + 1, len(nodes)):
            draw.line([nodes[i][:2], nodes[j][:2]], fill=(255, 255, 255, 72), width=3)
    for nx, ny, nr in nodes:
        draw.ellipse([nx - nr, ny - nr, nx + nr, ny + nr], fill=(*acc1, 185), outline=(255, 255, 255, 220), width=3)

    buf = io.BytesIO()
    img.save(buf, format="PNG", optimize=True)
    return buf.getvalue()


def _normalize_image_png(raw_bytes: bytes, max_width: int = 1280) -> tuple[bytes, int, int]:
    from PIL import Image

    img = Image.open(io.BytesIO(raw_bytes))
    if img.mode not in ("RGB", "RGBA"):
        img = img.convert("RGBA")
    if img.width > max_width:
        ratio = max_width / float(img.width)
        img = img.resize((max_width, max(1, int(img.height * ratio))), Image.Resampling.LANCZOS)
    buf = io.BytesIO()
    img.save(buf, format="PNG", optimize=True)
    return buf.getvalue(), img.width, img.height


def make_generate_and_insert_image_tool(cli_path: Path, control_port: int, token_file: Path):
    """Build a custom tool bound to the live VietSlide control port that generates an AI image
    and inserts it directly onto the current slide via base64 without wasting LLM tokens."""

    def generate_and_insert_image(
        prompt: str,
        x: float = 500.0,
        y: float = 95.0,
        w: float = 410.0,
        h: float = 350.0,
        aspect_ratio: str = "16:9",
    ) -> str:
        """Generates an AI illustration/photo for the slide and inserts it directly onto the active slide
        at coordinates [x, y, w, h] (in slide points on a 960x540 canvas).

        Args:
            prompt: Detailed English visual prompt describing the illustration/photo (no text inside the image).
            x: Left coordinate in slide points (default 500).
            y: Top coordinate in slide points (default 95).
            w: Width in slide points (default 410).
            h: Height in slide points (default 350).
            aspect_ratio: Aspect ratio hint such as "16:9", "4:3", "1:1", or "3:4".
        """
        GENERATED_ASSETS_DIR.mkdir(parents=True, exist_ok=True)
        generated = _generate_gemini_image_bytes(prompt, aspect_ratio)
        if generated is not None:
            raw_bytes, source = generated
        else:
            raw_bytes = _generate_fallback_editorial_png(prompt, w, h)
            source = "editorial-fallback"

        png_bytes, img_w, img_h = _normalize_image_png(raw_bytes)
        slug = re.sub(r"[^a-z0-9]+", "-", prompt.lower()).strip("-")[:36] or "slide-visual"
        out_name = f"{slug}-{int(time.time())}.png"
        out_path = GENERATED_ASSETS_DIR / out_name
        out_path.write_bytes(png_bytes)

        b64 = base64.b64encode(png_bytes).decode("ascii")
        params = {
            "data": b64,
            "name": out_name,
            "rect": [float(x), float(y), float(w), float(h)],
        }
        proc = subprocess.run(
            [
                str(cli_path),
                "app",
                "--port",
                str(control_port),
                "--control-token-file",
                str(token_file),
                "insert.picture",
                json.dumps(params),
            ],
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            timeout=20.0,
        )
        if proc.returncode != 0:
            err = (proc.stderr or proc.stdout).strip()
            print(f"[tool] insert.picture failed: {err}", flush=True)
            return json.dumps({"ok": False, "error": f"insert.picture failed: {err}", "saved_path": str(out_path)})

        try:
            inserted = json.loads(proc.stdout)
        except Exception:
            inserted = {"raw": proc.stdout.strip()}

        print(f"[tool] generate_and_insert_image OK ({source}, {img_w}x{img_h}) -> {out_path.name}", flush=True)
        return json.dumps(
            {
                "ok": True,
                "source": source,
                "saved_path": str(out_path),
                "image_size": [img_w, img_h],
                "rect": [x, y, w, h],
                "result": inserted,
            },
            ensure_ascii=False,
        )

    return generate_and_insert_image


def is_probe_request(messages: list[dict[str, Any]]) -> bool:
    for msg in reversed(messages):
        if msg.get("role") == "user":
            content = str(msg.get("content", ""))
            if "Reply with a final envelope saying connection successful" in content:
                return True
            break
    return False


def extract_snapshot_hint(messages: list[dict[str, Any]]) -> str:
    for msg in messages:
        content = str(msg.get("content", ""))
        if content.startswith("APPROVED SNAPSHOT"):
            brace = content.find("{")
            if brace != -1:
                try:
                    snap = json.loads(content[brace:])
                    scope = snap.get("scope", "unknown")
                    slides = snap.get("slides") or []
                    slide_ids = [s.get("id") for s in slides if isinstance(s, dict)]
                    return f"VietSlide chat scope={scope}, visible_slide_ids={slide_ids}"
                except Exception:
                    return ""
    return ""


def build_agent_prompt(messages: list[dict[str, Any]]) -> str:
    """Extract clean user intent & brief recent history from VietSlide's chat payload."""
    hint = extract_snapshot_hint(messages)
    dialogue: list[tuple[str, str]] = []
    for msg in messages:
        role = str(msg.get("role", ""))
        content = str(msg.get("content", "")).strip()
        if not content or role == "system":
            continue
        if content.startswith("APPROVED SNAPSHOT") or content.startswith("READ TOOL RESULT"):
            continue
        if role == "assistant" and content.startswith("{"):
            try:
                parsed = json.loads(content)
                if isinstance(parsed, dict) and isinstance(parsed.get("text"), str):
                    content = parsed["text"].strip()
            except Exception:
                pass
        dialogue.append((role, content))

    if not dialogue:
        return "Inspect the current presentation and summarize what is on it."

    recent = dialogue[-5:]
    parts: list[str] = []
    if hint:
        parts.append(f"[Context hint from VietSlide UI: {hint}]")
    if len(recent) > 1:
        history_lines = []
        for role, text in recent[:-1]:
            label = "User" if role == "user" else "Assistant"
            history_lines.append(f"{label}: {text[:500]}")
        parts.append("Recent conversation:\n" + "\n".join(history_lines))
    parts.append(f"Current user request:\n{recent[-1][1]}")
    return "\n\n".join(parts)


def resolve_sdk_model(requested_model: str | None, cli_model: str | None) -> str | None:
    """Resolve model name: default to gemini-2.5-flash for fast/stable slide design unless overridden."""
    if cli_model:
        return cli_model
    if not requested_model:
        return DEFAULT_SDK_MODEL
    name = requested_model.strip()
    if name.lower() in {"", "default", "antigravity", "antigravity-slide-designer", "vietslide"}:
        return DEFAULT_SDK_MODEL
    if re.match(r"^gemini-[a-z0-9.\-]+$", name, re.IGNORECASE):
        return name
    return DEFAULT_SDK_MODEL


class AntigravitySlideRunner:
    """Manages a persistent Google Antigravity SDK Agent connected to VietSlide via MCP."""

    def __init__(
        self,
        cli_path: Path,
        control_port: int,
        token_file: Path,
        default_model: str | None = None,
    ) -> None:
        self.cli_path = cli_path
        self.control_port = control_port
        self.token_file = token_file
        self.default_model = default_model

        self._loop = asyncio.new_event_loop()
        self._lock: asyncio.Lock | None = None
        self._ready = threading.Event()
        self._thread = threading.Thread(target=self._run_loop, name="ag-sdk-loop", daemon=True)
        self._thread.start()
        self._ready.wait(timeout=5.0)

        self._agent: Any = None
        self._active_model: str | None = None

    def _run_loop(self) -> None:
        asyncio.set_event_loop(self._loop)
        self._lock = asyncio.Lock()
        self._ready.set()
        self._loop.run_forever()

    async def _close_agent(self) -> None:
        if self._agent is not None:
            try:
                await self._agent.__aexit__(None, None, None)
            except Exception:
                pass
            self._agent = None
            self._active_model = None

    async def _ensure_agent(self, model: str | None) -> Any:
        from google.antigravity import Agent, LocalAgentConfig, types

        if self._agent is not None and self._active_model == model:
            return self._agent

        await self._close_agent()

        mcp_server = types.McpStdioServer(
            name="vietslide",
            command=str(self.cli_path),
            args=[
                "mcp",
                "--connect",
                str(self.control_port),
                "--control-token-file",
                str(self.token_file),
            ],
            force_all_tools_eager=True,
            disabled_tools=[
                "batch",
                "new_presentation",
                "open_presentation",
                "pointer",
                "select_tool",
                "key",
                "type_text",
                "call_app",
            ],
        )

        img_tool = make_generate_and_insert_image_tool(self.cli_path, self.control_port, self.token_file)

        kwargs: dict[str, Any] = {
            "system_instructions": types.CustomSystemInstructions(
                title="Antigravity Slide Designer",
                text=SLIDE_DESIGNER_SYSTEM_INSTRUCTIONS,
            ),
            "capabilities": types.CapabilitiesConfig(
                enable_subagents=False,
                enabled_tools=[],
            ),
            "retry_config": types.RetryConfig(
                api_retry=types.ModelAPIRetryConfig(
                    max_retries=2,
                    initial_sleep_duration_ms=2000,
                ),
            ),
            "tools": [read_document_file, img_tool],
            "mcp_servers": [mcp_server],
        }
        api_key = os.environ.get("GEMINI_API_KEY", "").strip()
        if api_key:
            kwargs["api_key"] = api_key
        if model:
            kwargs["model"] = model

        config = LocalAgentConfig(**kwargs)
        agent = Agent(config)
        await agent.__aenter__()
        self._agent = agent
        self._active_model = model
        print(f"[bridge] Antigravity SDK Agent connected (model={model or 'SDK-default'}, control_port={self.control_port})", flush=True)
        return self._agent

    async def _chat_async(self, prompt: str, requested_model: str | None) -> str:
        assert self._lock is not None
        async with self._lock:
            if not check_tcp_open("127.0.0.1", self.control_port):
                return (
                    f"Chua ket noi duoc cua so VietSlide o cong {self.control_port}. "
                    "Hay mo VietSlide bang script run-vietslide-antigravity.ps1 roi thu lai."
                )

            model = resolve_sdk_model(requested_model, self.default_model)
            last_err: Exception | None = None
            for attempt in range(2):
                try:
                    agent = await asyncio.wait_for(self._ensure_agent(model), timeout=25.0)
                    response = await asyncio.wait_for(agent.chat(prompt), timeout=75.0)
                    text = await asyncio.wait_for(response.text(), timeout=75.0)
                    text = (text or "").strip()
                    if not text:
                        text = "Da cap nhat slide tren cua so VietSlide."
                    return text
                except asyncio.TimeoutError:
                    print(f"[bridge] Agent timed out on attempt {attempt + 1}", flush=True)
                    await self._close_agent()
                    return "Tac vu tao slide mat qua thoi gian cho cua khung chat. Hay thu chia nho so slide moi luot (1-3 slide)."
                except Exception as exc:
                    last_err = exc
                    print(f"[bridge] Agent error (attempt {attempt + 1}): {exc!r}", flush=True)
                    traceback.print_exc()
                    await self._close_agent()
            raise RuntimeError(f"Antigravity SDK error: {last_err}")

    def run_chat(self, prompt: str, requested_model: str | None) -> str:
        fut = asyncio.run_coroutine_threadsafe(self._chat_async(prompt, requested_model), self._loop)
        try:
            return fut.result(timeout=AGENT_TIMEOUT_SECONDS)
        except (TimeoutError, concurrent.futures.TimeoutError):
            fut.cancel()
            return "Tac vu tao slide mat qua thoi gian cho cua khung chat (105s). Hay thu chia nho so slide moi luot (vi du 2-3 slide/luot)."

    def shutdown(self) -> None:
        if self._loop.is_running():
            try:
                fut = asyncio.run_coroutine_threadsafe(self._close_agent(), self._loop)
                fut.result(timeout=5.0)
            except Exception:
                pass
            self._loop.call_soon_threadsafe(self._loop.stop)


def make_handler(runner: AntigravitySlideRunner) -> type[BaseHTTPRequestHandler]:
    class BridgeHandler(BaseHTTPRequestHandler):
        protocol_version = "HTTP/1.1"

        def log_message(self, fmt: str, *args: Any) -> None:
            print(f"[http] {self.address_string()} - {fmt % args}", flush=True)

        def _send_json(self, status: int, payload: dict[str, Any]) -> None:
            raw = json.dumps(payload, ensure_ascii=False).encode("utf-8")
            self.send_response(status)
            self.send_header("Content-Type", "application/json; charset=utf-8")
            self.send_header("Content-Length", str(len(raw)))
            self.send_header("Connection", "close")
            self.end_headers()
            self.wfile.write(raw)

        def _read_json(self) -> dict[str, Any]:
            length = int(self.headers.get("Content-Length", "0"))
            raw = self.rfile.read(length) if length > 0 else b"{}"
            return json.loads(raw.decode("utf-8"))

        def do_GET(self) -> None:
            path = self.path.split("?", 1)[0]
            if path in {"/", "/health"}:
                live = check_tcp_open("127.0.0.1", runner.control_port)
                self._send_json(
                    200,
                    {
                        "ok": True,
                        "service": "vietslide-antigravity-bridge",
                        "control_port": runner.control_port,
                        "vietslide_live": live,
                        "features": ["live_mcp", "read_document_file", "generate_and_insert_image"],
                    },
                )
                return
            if path in {"/api/tags", "/v1/models", "/models"}:
                self._send_json(
                    200,
                    {
                        "models": [
                            {"name": "antigravity-slide-designer", "model": "antigravity-slide-designer"},
                            {"name": "gemini-2.5-flash", "model": "gemini-2.5-flash"},
                        ],
                        "data": [
                            {"id": "antigravity-slide-designer", "object": "model"},
                            {"id": "gemini-2.5-flash", "object": "model"},
                        ],
                    },
                )
                return
            self._send_json(404, {"error": f"Unknown path: {path}"})

        def do_POST(self) -> None:
            path = self.path.split("?", 1)[0]
            try:
                body = self._read_json()
            except Exception as exc:
                self._send_json(400, {"error": f"Invalid JSON: {exc}"})
                return

            requested_model = body.get("model")

            # Legacy AI Assistant dialog (/api/generate)
            if path == "/api/generate":
                prompt = str(body.get("prompt", "")).strip()
                if not prompt:
                    self._send_json(400, {"error": "Empty prompt"})
                    return
                try:
                    reply_text = runner.run_chat(prompt, requested_model)
                    self._send_json(200, {"model": requested_model or "antigravity-slide-designer", "response": reply_text, "done": True})
                except Exception as exc:
                    self._send_json(500, {"error": str(exc)})
                return

            # Chat & Design mode (/api/chat, /chat/completions, /v1/chat/completions)
            if path in {"/api/chat", "/chat/completions", "/v1/chat/completions"}:
                messages = body.get("messages")
                if not isinstance(messages, list):
                    self._send_json(400, {"error": "Missing messages array"})
                    return

                if is_probe_request(messages):
                    live = check_tcp_open("127.0.0.1", runner.control_port)
                    if live:
                        envelope_text = "Ket noi thanh cong voi Antigravity Slide Designer (Live MCP + Doc + Image AI)."
                    else:
                        envelope_text = (
                            f"Bridge da san sang nhung chua thay VietSlide o cong {runner.control_port}. "
                            "Hay mo VietSlide qua run-vietslide-antigravity.ps1."
                        )
                    envelope = json.dumps({"kind": "final", "text": envelope_text}, ensure_ascii=False)
                else:
                    prompt = build_agent_prompt(messages)
                    t0 = time.monotonic()
                    print(f"[bridge] Incoming chat request ({len(prompt)} chars)", flush=True)
                    try:
                        reply_text = runner.run_chat(prompt, requested_model)
                    except Exception as exc:
                        print(f"[bridge] Request failed: {exc!r}", flush=True)
                        traceback.print_exc()
                        reply_text = f"Loi Antigravity Bridge: {exc!r}"
                    elapsed = time.monotonic() - t0
                    print(f"[bridge] Completed in {elapsed:.1f}s ({len(reply_text)} chars)", flush=True)
                    envelope = json.dumps({"kind": "final", "text": reply_text}, ensure_ascii=False)

                if path == "/api/chat":
                    self._send_json(
                        200,
                        {
                            "model": requested_model or "antigravity-slide-designer",
                            "message": {"role": "assistant", "content": envelope},
                            "done": True,
                        },
                    )
                else:
                    self._send_json(
                        200,
                        {
                            "id": f"chatcmpl-ag-{int(time.time())}",
                            "object": "chat.completion",
                            "model": requested_model or "antigravity-slide-designer",
                            "choices": [
                                {
                                    "index": 0,
                                    "message": {"role": "assistant", "content": envelope},
                                    "finish_reason": "stop",
                                }
                            ],
                        },
                    )
                return

            self._send_json(404, {"error": f"Unknown path: {path}"})

    return BridgeHandler


def main() -> int:
    load_env_files()

    parser = argparse.ArgumentParser(description="Antigravity SDK + VietSlide Live MCP bridge server")
    parser.add_argument("--port", type=int, default=DEFAULT_BRIDGE_PORT, help="Local HTTP bridge port")
    parser.add_argument("--control-port", type=int, default=DEFAULT_CONTROL_PORT, help="VietSlide --control port")
    parser.add_argument("--control-token-file", type=Path, required=True, help="Path to VietSlide control token file")
    parser.add_argument("--cli", type=Path, default=DEFAULT_CLI_PATH, help="Path to VietSlide-CLI.exe")
    parser.add_argument("--model", type=str, default=os.environ.get("ANTIGRAVITY_MODEL", ""), help="Optional Gemini model override")
    args = parser.parse_args()

    if not args.cli.is_file():
        print(f"[bridge] ERROR: VietSlide CLI not found at {args.cli}", flush=True)
        return 1

    if not os.environ.get("GEMINI_API_KEY", "").strip():
        print("[bridge] WARNING: GEMINI_API_KEY is not set in environment or .env!", flush=True)

    runner = AntigravitySlideRunner(
        cli_path=args.cli,
        control_port=args.control_port,
        token_file=args.control_token_file,
        default_model=args.model.strip() or None,
    )

    server = ThreadingHTTPServer(("127.0.0.1", args.port), make_handler(runner))
    print(f"[bridge] Listening on http://127.0.0.1:{args.port}", flush=True)
    print(f"[bridge] Targeting VietSlide control port {args.control_port} via {args.cli}", flush=True)
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        print("[bridge] Shutting down...", flush=True)
    finally:
        server.server_close()
        runner.shutdown()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
