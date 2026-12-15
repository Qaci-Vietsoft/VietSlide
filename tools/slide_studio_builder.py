#!/usr/bin/env python3
"""Executive Studio Slide Builder for VietSlide.

Renders high-craft, pixel-aligned 16:9 (960x540 pt) Vietnamese presentations
directly into a running VietSlide window via its authenticated local control
socket. Guarantees:
  - Zero leftover "Nhan de them tieu de" placeholder overlays
  - Strict 16:9 margins, grid alignment, and typography hierarchy
  - Curated dark/light palettes with high contrast
  - Multi-layer supersampled editorial visuals (with optional Gemini Image API)
  - All shapes/text rendered in ~1-2s per deck using only 1 LLM tool call
"""

from __future__ import annotations

import base64
import io
import json
import math
import os
import re
import socket
import time
from pathlib import Path
from typing import Any, Callable

THEMES: dict[str, dict[str, Any]] = {
    "midnight": {
        "name": "Midnight Executive",
        "dark": True,
        "bg_start": "#0B1220",
        "bg_end": "#16243E",
        "card": "#16233A",
        "card_alt": "#1D2D4A",
        "card_border": "#2A3E63",
        "accent": "#38BDF8",
        "accent2": "#2563EB",
        "accent_soft": "#173256",
        "title": "#F8FAFC",
        "body": "#CBD5E1",
        "muted": "#94A3B8",
        "pill_text": "#7DD3FC",
        "footer": "#64748B",
        "palette_rgb": ((11, 18, 32), (24, 46, 86), (56, 189, 248), (37, 99, 235)),
    },
    "ivory": {
        "name": "Clean Ivory Studio",
        "dark": False,
        "bg_start": "#F8FAFC",
        "bg_end": "#EEF4FC",
        "card": "#FFFFFF",
        "card_alt": "#F1F5F9",
        "card_border": "#D8E2F0",
        "accent": "#2563EB",
        "accent2": "#0EA5E9",
        "accent_soft": "#DBEAFE",
        "title": "#0F172A",
        "body": "#334155",
        "muted": "#64748B",
        "pill_text": "#1D4ED8",
        "footer": "#94A3B8",
        "palette_rgb": ((238, 244, 252), (219, 234, 254), (37, 99, 235), (14, 165, 233)),
    },
    "emerald": {
        "name": "Emerald Tech",
        "dark": True,
        "bg_start": "#051B18",
        "bg_end": "#0C332D",
        "card": "#0E3C35",
        "card_alt": "#144B43",
        "card_border": "#1F6459",
        "accent": "#34D399",
        "accent2": "#10B981",
        "accent_soft": "#103E36",
        "title": "#F0FDF4",
        "body": "#CBD5E1",
        "muted": "#94A3B8",
        "pill_text": "#6EE7B7",
        "footer": "#64748B",
        "palette_rgb": ((5, 27, 24), (14, 60, 53), (52, 211, 153), (16, 185, 129)),
    },
    "warm": {
        "name": "Warm Executive",
        "dark": False,
        "bg_start": "#FFFBF5",
        "bg_end": "#FDF1E0",
        "card": "#FFFFFF",
        "card_alt": "#FFF7ED",
        "card_border": "#EDD8BC",
        "accent": "#EA580C",
        "accent2": "#D97706",
        "accent_soft": "#FFEDD5",
        "title": "#1C1917",
        "body": "#44403C",
        "muted": "#78716C",
        "pill_text": "#C2410C",
        "footer": "#A8A29E",
        "palette_rgb": ((255, 247, 237), (254, 215, 170), (234, 88, 12), (217, 119, 6)),
    },
}


class VietSlideRpc:
    """Fast persistent-style TCP RPC helper for VietSlide control server."""

    def __init__(self, port: int, token_file: Path) -> None:
        self.port = port
        self.token_file = token_file

    def _read_token(self) -> str:
        if not self.token_file.is_file():
            raise RuntimeError(f"Token file not found: {self.token_file}")
        tok = self.token_file.read_text(encoding="utf-8").strip()
        if not tok:
            raise RuntimeError(f"Token file is empty: {self.token_file}")
        return tok

    def call(self, method: str, params: dict[str, Any] | None = None) -> Any:
        tok = self._read_token()
        with socket.create_connection(("127.0.0.1", self.port), timeout=8.0) as sock:
            sock.settimeout(25.0)
            reader = sock.makefile("rb")
            sock.sendall((json.dumps({"id": 0, "method": "auth", "params": {"token": tok}}) + "\n").encode("utf-8"))
            auth_resp = json.loads(reader.readline())
            if not auth_resp.get("ok"):
                raise RuntimeError(f"VietSlide auth failed: {auth_resp}")
            payload = {"id": 1, "method": method, "params": params or {}}
            sock.sendall((json.dumps(payload, ensure_ascii=False) + "\n").encode("utf-8"))
            resp = json.loads(reader.readline(100_000_000))
        if not resp.get("ok"):
            raise RuntimeError(f"RPC {method} error: {resp.get('error')}")
        return resp.get("result")

    def cmd(self, command: str, params: dict[str, Any] | None = None) -> Any:
        return self.call("engine.execute", {"command": command, "params": params or {}})


def _render_editorial_artwork(
    prompt: str,
    theme: dict[str, Any],
    box_w: float,
    box_h: float,
    gemini_fn: Callable[[str, str], tuple[bytes, str] | None] | None = None,
) -> tuple[bytes, str]:
    """Generate a high-craft editorial visual (Gemini image first, else 2x supersampled geometric graphic)."""
    ratio = max(0.5, min(2.0, float(box_w) / max(1.0, float(box_h))))
    ar_hint = "1:1" if 0.82 <= ratio <= 1.22 else ("4:3" if ratio > 1.22 else "3:4")
    if gemini_fn is not None and prompt.strip():
        try:
            res = gemini_fn(prompt, ar_hint)
            if res is not None:
                return res
        except Exception:
            pass

    from PIL import Image, ImageDraw, ImageFilter

    # 2x supersampling for crisp anti-aliased lines and curves
    base_w = 1000 if ratio >= 1.0 else int(round(1000 * ratio))
    base_h = int(round(base_w / ratio))
    w, h = base_w * 2, base_h * 2
    c1, c2, acc1, acc2 = theme["palette_rgb"]
    dark = theme["dark"]

    img = Image.new("RGBA", (w, h), c1 + (255,))
    draw = ImageDraw.Draw(img, "RGBA")

    # Smooth diagonal gradient backdrop
    steps = 120
    for i in range(steps):
        t = i / float(steps - 1)
        r = int(c1[0] + (c2[0] - c1[0]) * t)
        g = int(c1[1] + (c2[1] - c1[1]) * t)
        b = int(c1[2] + (c2[2] - c1[2]) * t)
        y0 = int(h * i / steps)
        y1 = int(h * (i + 1) / steps) + 2
        draw.rectangle((0, y0, w, y1), fill=(r, g, b, 255))

    # Ambient soft glow layer
    glow = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    gd = ImageDraw.Draw(glow, "RGBA")
    gd.ellipse((int(w * 0.42), int(-h * 0.12), int(w * 1.12), int(h * 0.68)), fill=acc1 + (95 if dark else 65,))
    gd.ellipse((int(-w * 0.15), int(h * 0.48), int(w * 0.60), int(h * 1.18)), fill=acc2 + (80 if dark else 55,))
    glow = glow.filter(ImageFilter.GaussianBlur(radius=110))
    img = Image.alpha_composite(img, glow)
    draw = ImageDraw.Draw(img, "RGBA")

    # Subtle architectural dot matrix
    dot_layer = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    dd = ImageDraw.Draw(dot_layer, "RGBA")
    dot_col = (255, 255, 255, 34) if dark else (15, 23, 42, 28)
    step = 68
    for gx in range(step, w - step // 2, step):
        for gy in range(step, h - step // 2, step):
            dd.ellipse((gx - 3, gy - 3, gx + 3, gy + 3), fill=dot_col)

    # Concentric orbital arcs
    cx, cy = int(w * 0.54), int(h * 0.48)
    for rad, alpha, width in ((int(min(w, h) * 0.43), 55, 3), (int(min(w, h) * 0.31), 95, 4), (int(min(w, h) * 0.19), 135, 4)):
        dd.ellipse((cx - rad, cy - rad, cx + rad, cy + rad), outline=acc1 + (alpha,), width=width)
    img = Image.alpha_composite(img, dot_layer)

    # True alpha-composited frosted glass layers
    glass = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    gl = ImageDraw.Draw(glass, "RGBA")
    variant = "network" if any(k in prompt.lower() for k in ("workspace", "ai", "flow", "network", "system", "process", "architecture")) else "analytics"

    if variant == "analytics":
        # Back frosted glass card
        r1 = (int(w * 0.10), int(h * 0.13), int(w * 0.74), int(h * 0.56))
        back_fill = (30, 50, 86, 170) if dark else (255, 255, 255, 220)
        back_stroke = (125, 211, 252, 95) if dark else (acc2[0], acc2[1], acc2[2], 90)
        gl.rounded_rectangle(r1, radius=36, fill=back_fill, outline=back_stroke, width=3)
        bar_base_y = int(h * 0.49)
        bar_x0 = int(w * 0.16)
        bar_heights = (0.10, 0.17, 0.14, 0.23, 0.29, 0.21)
        for idx, bh in enumerate(bar_heights):
            bx0 = bar_x0 + idx * int(w * 0.082)
            bx1 = bx0 + int(w * 0.050)
            by0 = bar_base_y - int(h * bh)
            col = acc1 + (245,) if idx == 4 else acc2 + (195 if dark else 160,)
            gl.rounded_rectangle((bx0, by0, bx1, bar_base_y), radius=12, fill=col)

        # Front elevated card
        r2 = (int(w * 0.28), int(h * 0.43), int(w * 0.90), int(h * 0.85))
        front_fill = (14, 26, 48, 232) if dark else (255, 255, 255, 242)
        gl.rounded_rectangle(r2, radius=38, fill=front_fill, outline=acc1 + (165,), width=4)
        pts = [
            (int(w * 0.35), int(h * 0.74)),
            (int(w * 0.47), int(h * 0.67)),
            (int(w * 0.58), int(h * 0.70)),
            (int(w * 0.70), int(h * 0.57)),
            (int(w * 0.83), int(h * 0.51)),
        ]
        gl.line(pts, fill=acc1 + (245,), width=10, joint="curve")
        for px, py in pts:
            gl.ellipse((px - 18, py - 18, px + 18, py + 18), fill=acc1 + (85,))
            gl.ellipse((px - 9, py - 9, px + 9, py + 9), fill=(255, 255, 255, 255), outline=acc1 + (255,), width=4)
        gl.rounded_rectangle((int(w * 0.34), int(h * 0.49), int(w * 0.54), int(h * 0.525)), radius=14, fill=acc1 + (215,))
        gl.rounded_rectangle((int(w * 0.34), int(h * 0.55), int(w * 0.48), int(h * 0.575)), radius=12, fill=(255, 255, 255, 85) if dark else (15, 23, 42, 50))
    else:
        # AI workflow / neural hub composition (distinct visual for split_visual slides)
        nodes = [
            (int(w * 0.24), int(h * 0.24)),
            (int(w * 0.76), int(h * 0.24)),
            (int(w * 0.50), int(h * 0.50)),
            (int(w * 0.24), int(h * 0.76)),
            (int(w * 0.76), int(h * 0.76)),
        ]
        hub = nodes[2]
        for nx, ny in nodes:
            if (nx, ny) != hub:
                gl.line((hub, (nx, ny)), fill=acc1 + (150,), width=7)
        gl.line((nodes[0], nodes[1]), fill=acc2 + (90,), width=4)
        gl.line((nodes[3], nodes[4]), fill=acc2 + (90,), width=4)
        for idx, (nx, ny) in enumerate(nodes):
            is_hub = idx == 2
            rad = int(min(w, h) * (0.145 if is_hub else 0.095))
            cfill = acc2 + (235,) if is_hub else ((22, 38, 68, 225) if dark else (255, 255, 255, 238))
            cstroke = (255, 255, 255, 200) if is_hub else acc1 + (170,)
            gl.ellipse((nx - rad - 14, ny - rad - 14, nx + rad + 14, ny + rad + 14), fill=acc1 + (55 if is_hub else 32,))
            gl.ellipse((nx - rad, ny - rad, nx + rad, ny + rad), fill=cfill, outline=cstroke, width=5)
            inner = int(rad * 0.42)
            if is_hub:
                spark = [(nx, ny - inner), (nx + inner // 3, ny - inner // 3), (nx + inner, ny), (nx + inner // 3, ny + inner // 3), (nx, ny + inner), (nx - inner // 3, ny + inner // 3), (nx - inner, ny), (nx - inner // 3, ny - inner // 3)]
                gl.polygon(spark, fill=(255, 255, 255, 245))
            else:
                gl.rounded_rectangle((nx - inner, ny - inner // 2, nx + inner, ny + inner // 2), radius=12, fill=acc1 + (220,))

    # Accent floating badge top-right (for analytics variant)
    if variant == "analytics":
        bx, by, br = int(w * 0.82), int(h * 0.21), int(min(w, h) * 0.085)
        gl.ellipse((bx - br, by - br, bx + br, by + br), fill=acc2 + (235,), outline=(255, 255, 255, 190), width=4)
        s = int(br * 0.46)
        spark = [(bx, by - s), (bx + s // 3, by - s // 3), (bx + s, by), (bx + s // 3, by + s // 3), (bx, by + s), (bx - s // 3, by + s // 3), (bx - s, by), (bx - s // 3, by - s // 3)]
        gl.polygon(spark, fill=(255, 255, 255, 245))

    img = Image.alpha_composite(img, glass)

    # Apply subtle rounded border frame matching slide card aesthetics
    border = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    bd = ImageDraw.Draw(border, "RGBA")
    bd.rectangle((2, 2, w - 3, h - 3), outline=acc1 + (90,), width=4)
    img = Image.alpha_composite(img, border)

    # Downsample 2x -> 1x with LANCZOS for silky edges
    final = img.resize((base_w, base_h), Image.Resampling.LANCZOS).convert("RGB")
    buf = io.BytesIO()
    final.save(buf, format="PNG", optimize=True)
    return buf.getvalue(), "studio-editorial"


class StudioCanvas:
    """Low-level drawing primitives over VietSlideRpc with clean typography defaults."""

    def __init__(
        self,
        rpc: VietSlideRpc,
        theme: dict[str, Any],
        assets_dir: Path,
        gemini_fn: Callable[[str, str], tuple[bytes, str] | None] | None = None,
    ) -> None:
        self.rpc = rpc
        self.theme = theme
        self.assets_dir = assets_dir
        self.gemini_fn = gemini_fn
        self.font_family = "Be Vietnam Pro"

    def ensure_document(self) -> None:
        st = self.rpc.call("ui.inspect")
        if not st.get("documents"):
            self.rpc.cmd("file.new", {})
            self.rpc.cmd("app.backstage", {"on": False})

    def prepare_clean_slide(self, reuse_current_if_empty: bool) -> None:
        """Guarantee a 100% blank canvas with ZERO leftover placeholder shapes."""
        reused = False
        if reuse_current_if_empty:
            try:
                sl = self.rpc.cmd("slide.inspect", {})
                shapes = sl.get("shapes") or []
                has_real_content = any(
                    (s.get("kind") != "placeholder") or bool(str(s.get("text") or "").strip())
                    for s in shapes
                )
                if not has_real_content:
                    self.rpc.cmd("slide.layout", {"layout": "blank"})
                    reused = True
            except Exception:
                reused = False

        if not reused:
            self.rpc.cmd("slide.new", {"layout": "blank"})
            try:
                self.rpc.cmd("slide.layout", {"layout": "blank"})
            except Exception:
                pass

        # Double-check and remove any remaining placeholder ghost shapes
        try:
            sl = self.rpc.cmd("slide.inspect", {})
            ph_ids = [s["id"] for s in (sl.get("shapes") or []) if s.get("kind") == "placeholder"]
            if ph_ids:
                self.rpc.cmd("edit.select", {"ids": ph_ids})
                self.rpc.cmd("edit.delete", {})
        except Exception:
            pass

    def background(self) -> None:
        t = self.theme
        try:
            self.rpc.cmd(
                "design.background",
                {
                    "gradient": {
                        "stops": [[0.0, t["bg_start"]], [1.0, t["bg_end"]]],
                        "kind": "linear",
                        "angle": 135.0,
                    }
                },
            )
        except Exception:
            self.rpc.cmd("design.background", {"color": t["bg_start"]})
        # Sleek 4pt top accent bar across full slide width
        self.shape("rect", 0, 0, 960, 4, fill=t["accent2"], line="none")

    def shape(
        self,
        preset: str,
        x: float,
        y: float,
        w: float,
        h: float,
        fill: str | None = None,
        line: str = "none",
        text: str | None = None,
    ) -> int:
        params: dict[str, Any] = {"preset": preset, "rect": [float(x), float(y), float(w), float(h)]}
        if text:
            params["text"] = text
        res = self.rpc.cmd("shape.insert", params)
        sid = int(res["id"])
        if fill:
            self.rpc.cmd("shape.fill", {"id": sid, "color": fill})
        if line == "none":
            self.rpc.cmd("shape.line", {"id": sid, "none": True})
        elif line:
            self.rpc.cmd("shape.line", {"id": sid, "color": line})
        return sid

    def text(
        self,
        x: float,
        y: float,
        w: float,
        h: float,
        content: str,
        size: float = 14.0,
        color: str | None = None,
        bold: bool = False,
        align: str = "left",
    ) -> int:
        clean = str(content or "").replace("\\n", "\n").strip()
        if not clean:
            return -1
        res = self.rpc.cmd("insert.textBox", {"rect": [float(x), float(y), float(w), float(h)], "text": clean})
        sid = int(res["id"])
        self.rpc.cmd("text.exit", {})
        self.rpc.cmd("edit.select", {"ids": [sid]})
        self.rpc.cmd("format.font", {"family": self.font_family})
        self.rpc.cmd("format.size", {"size": float(size)})
        self.rpc.cmd("format.color", {"color": color or self.theme["body"]})
        if bold:
            self.rpc.cmd("format.bold", {"on": True})
        if align in ("left", "center", "right", "justify"):
            self.rpc.cmd("format.align", {"align": align})
        return sid

    def image(self, prompt: str, x: float, y: float, w: float, h: float) -> str:
        self.assets_dir.mkdir(parents=True, exist_ok=True)
        raw_bytes, source = _render_editorial_artwork(prompt, self.theme, w, h, self.gemini_fn)
        slug = re.sub(r"[^a-z0-9]+", "-", (prompt or "visual").lower()).strip("-")[:32] or "visual"
        fname = f"studio-{slug}-{int(time.time() * 1000) % 100000}.png"
        (self.assets_dir / fname).write_bytes(raw_bytes)
        b64 = base64.b64encode(raw_bytes).decode("ascii")
        self.rpc.cmd("insert.picture", {"data": b64, "name": fname, "rect": [float(x), float(y), float(w), float(h)]})
        return source

    def header(self, eyebrow: str, title: str, subtitle: str = "") -> None:
        t = self.theme
        if eyebrow:
            pill_w = min(280.0, max(110.0, len(eyebrow) * 7.8 + 28.0))
            self.shape("roundRect", 52, 28, pill_w, 24, fill=t["accent_soft"], line="none")
            self.text(62, 31, pill_w - 20, 20, eyebrow.upper(), size=9.5, color=t["pill_text"], bold=True)
        self.text(52, 58, 856, 44, title, size=26, color=t["title"], bold=True)
        if subtitle:
            self.text(52, 102, 840, 28, subtitle, size=12.5, color=t["muted"])

    def footer(self, index: int, total: int, label: str = "VietSlide Studio") -> None:
        t = self.theme
        self.shape("rect", 52, 504, 856, 1, fill=t["card_border"], line="none")
        self.text(52, 510, 400, 20, label, size=9.5, color=t["footer"])
        self.text(780, 510, 128, 20, f"{index:02d} / {total:02d}", size=9.5, color=t["footer"], bold=True, align="right")

    # ---- High-craft studio slide layouts ----

    def draw_cover(self, spec: dict[str, Any], idx: int, total: int) -> None:
        t = self.theme
        eyebrow = str(spec.get("eyebrow") or "TRÌNH BÀY CHIẾN LƯỢC")
        title = str(spec.get("title") or "Tiêu đề bài thuyết trình")
        subtitle = str(spec.get("subtitle") or "")
        tags = [str(x) for x in (spec.get("tags") or spec.get("bullets") or [])[:3]]
        visual_prompt = str(spec.get("visual_prompt") or f"abstract modern executive visual for {title}")

        # Eyebrow pill
        pill_w = min(290.0, max(130.0, len(eyebrow) * 7.8 + 32.0))
        self.shape("roundRect", 56, 72, pill_w, 28, fill=t["accent_soft"], line="none")
        self.text(68, 76, pill_w - 24, 22, eyebrow.upper(), size=10, color=t["pill_text"], bold=True)

        # Accent bar
        self.shape("rect", 56, 118, 56, 5, fill=t["accent"], line="none")

        # Hero Title
        t_size = 34 if len(title) <= 34 else (29 if len(title) <= 55 else 25)
        self.text(56, 138, 444, 135, title, size=t_size, color=t["title"], bold=True)

        # Subtitle
        if subtitle:
            sub_y = 256 if len(title) <= 36 else 274
            self.text(56, sub_y, 434, 96, subtitle, size=14, color=t["muted"])

        # Bottom highlight chips
        if tags:
            chip_y = 402
            chip_w = min(142.0, (440.0 - 12.0 * (len(tags) - 1)) / len(tags))
            for i, tag in enumerate(tags):
                cx = 56 + i * (chip_w + 12)
                self.shape("roundRect", cx, chip_y, chip_w, 56, fill=t["card"], line=t["card_border"])
                self.shape("rect", cx, chip_y + 10, 4, 36, fill=t["accent"], line="none")
                self.text(cx + 12, chip_y + 16, chip_w - 20, 32, tag, size=10.5, color=t["body"], bold=True)

        # Right crisp editorial visual (clean flush frame)
        self.image(visual_prompt, 526, 62, 382, 404)
        self.footer(idx, total, str(spec.get("footer") or "VietSlide"))

    def draw_pillars(self, spec: dict[str, Any], idx: int, total: int) -> None:
        t = self.theme
        self.header(str(spec.get("eyebrow") or "TRỤ CỘT CHÍNH"), str(spec.get("title") or "Nội dung trọng tâm"), str(spec.get("subtitle") or ""))
        cards = list(spec.get("cards") or [])
        if not cards:
            bullets = list(spec.get("bullets") or [])
            cards = [{"title": f"Điểm nhấn {i+1}", "points": [b]} for i, b in enumerate(bullets[:3])]
        cards = cards[:4] or [{"title": "Trụ cột 1", "points": ["Nội dung trọng tâm"]}]

        n = len(cards)
        gap = 18.0
        total_w = 856.0
        card_w = (total_w - gap * (n - 1)) / n
        card_y = 148.0
        card_h = 334.0
        accents = [t["accent"], t["accent2"], "#8B5CF6", "#10B981"]

        for i, card in enumerate(cards):
            cx = 52.0 + i * (card_w + gap)
            acc = accents[i % len(accents)]
            self.shape("roundRect", cx, card_y, card_w, card_h, fill=t["card"], line=t["card_border"])
            self.shape("rect", cx + 18, card_y + 18, 42, 5, fill=acc, line="none")
            self.text(cx + 18, card_y + 32, 70, 34, f"{i+1:02d}", size=22, color=acc, bold=True)
            ctitle = str(card.get("title") or f"Mục {i+1}")
            self.text(cx + 18, card_y + 72, card_w - 36, 48, ctitle, size=15.5 if n <= 3 else 13.5, color=t["title"], bold=True)

            raw_pts = card.get("points") or card.get("bullets") or ([card.get("body")] if card.get("body") else [])
            pts = [str(p).strip() for p in raw_pts if str(p).strip()]
            body_text = "\n\n".join(f"• {p.lstrip('•- ')}" for p in pts[:4])
            if body_text:
                self.text(cx + 18, card_y + 128, card_w - 36, 192, body_text, size=12 if n <= 3 else 11, color=t["body"])

        self.footer(idx, total, str(spec.get("footer") or "VietSlide"))

    def draw_kpi(self, spec: dict[str, Any], idx: int, total: int) -> None:
        t = self.theme
        self.header(str(spec.get("eyebrow") or "CHỈ SỐ & KẾT QUẢ"), str(spec.get("title") or "Hiệu suất nổi bật"), str(spec.get("subtitle") or ""))
        metrics = list(spec.get("metrics") or spec.get("cards") or [])[:4]
        if not metrics:
            metrics = [
                {"value": "+42%", "label": "Tăng trưởng hiệu suất", "note": "So với cùng kỳ"},
                {"value": "3.2x", "label": "Tốc độ triển khai", "note": "Tự động hóa quy trình"},
                {"value": "98%", "label": "Mức độ hài lòng", "note": "Đánh giá người dùng"},
            ]

        n = len(metrics)
        gap = 18.0
        cw = (856.0 - gap * (n - 1)) / n
        cy = 146.0
        ch = 148.0
        for i, m in enumerate(metrics):
            cx = 52.0 + i * (cw + gap)
            self.shape("roundRect", cx, cy, cw, ch, fill=t["card"], line=t["card_border"])
            self.shape("rect", cx + 18, cy + 16, 36, 4, fill=t["accent"], line="none")
            val = str(m.get("value") or m.get("metric") or f"0{i+1}")
            lbl = str(m.get("label") or m.get("title") or "")
            note = str(m.get("note") or m.get("body") or "")
            self.text(cx + 18, cy + 28, cw - 36, 46, val, size=30 if len(val) <= 8 else 24, color=t["accent"], bold=True)
            self.text(cx + 18, cy + 78, cw - 36, 30, lbl, size=13, color=t["title"], bold=True)
            if note:
                self.text(cx + 18, cy + 108, cw - 36, 28, note, size=10.5, color=t["muted"])

        # Bottom insights + crisp theme-matched native bar chart (zero overlap!)
        chart_tsv = str(spec.get("chart_tsv") or "").strip()
        insights = [str(x).strip() for x in (spec.get("insights") or spec.get("bullets") or []) if str(x).strip()]
        chart_rows: list[tuple[str, float]] = []
        chart_title = "Xu hướng tăng trưởng"
        if chart_tsv:
            lines = [ln.strip() for ln in chart_tsv.replace("\\n", "\n").splitlines() if ln.strip()]
            if len(lines) >= 2:
                hdr = lines[0].split("\t")
                if len(hdr) >= 2 and hdr[1].strip():
                    chart_title = hdr[1].strip()
                for ln in lines[1:7]:
                    parts = ln.split("\t")
                    if len(parts) >= 2:
                        try:
                            val_num = float(re.sub(r"[^0-9.\-]", "", parts[1]))
                            chart_rows.append((parts[0].strip(), val_num))
                        except ValueError:
                            pass

        if chart_rows:
            self.shape("roundRect", 52, 314, 412, 174, fill=t["card_alt"], line=t["card_border"])
            self.shape("rect", 52, 328, 5, 146, fill=t["accent2"], line="none")
            self.text(72, 326, 376, 26, "Nhận định trọng tâm", size=14, color=t["title"], bold=True)
            body = "\n".join(f"• {x.lstrip('•- ')}" for x in insights[:3]) or "• Xu hướng tăng trưởng ổn định qua các giai đoạn."
            self.text(72, 358, 376, 120, body, size=11.5, color=t["body"])

            # Right card with precision-aligned editable bar chart
            self.shape("roundRect", 482, 314, 426, 174, fill=t["card"], line=t["card_border"])
            self.text(500, 326, 390, 24, chart_title, size=13, color=t["title"], bold=True)
            max_v = max((abs(v) for _, v in chart_rows), default=1.0) or 1.0
            n_bars = len(chart_rows)
            plot_x, plot_w = 508.0, 374.0
            base_y, max_h = 452.0, 82.0
            self.shape("rect", plot_x, base_y, plot_w, 1.5, fill=t["card_border"], line="none")
            slot_w = plot_w / n_bars
            bar_w = min(48.0, slot_w * 0.56)
            for bi, (cat, v) in enumerate(chart_rows):
                bh = max(10.0, (abs(v) / max_v) * max_h)
                bx = plot_x + bi * slot_w + (slot_w - bar_w) / 2.0
                by = base_y - bh
                bcol = t["accent"] if bi == n_bars - 1 else t["accent2"]
                self.shape("roundRect", bx, by, bar_w, bh, fill=bcol, line="none")
                v_str = f"{v:g}"
                self.text(bx - 10, by - 20, bar_w + 20, 18, v_str, size=10.5, color=t["title"], bold=True, align="center")
                self.text(bx - 12, base_y + 4, bar_w + 24, 20, cat[:10], size=10, color=t["muted"], align="center")
        else:
            self.shape("roundRect", 52, 314, 856, 174, fill=t["card_alt"], line=t["card_border"])
            self.shape("rect", 52, 330, 5, 142, fill=t["accent2"], line="none")
            self.text(74, 328, 810, 28, str(spec.get("insight_title") or "Phân tích & Hàm ý hành động"), size=15, color=t["title"], bold=True)
            body = "\n".join(f"• {x.lstrip('•- ')}" for x in insights[:4]) or "• Tập trung nguồn lực vào các hạng mục có tác động cao nhất."
            self.text(74, 364, 810, 110, body, size=12.5, color=t["body"])

        self.footer(idx, total, str(spec.get("footer") or "VietSlide"))

    def draw_split_visual(self, spec: dict[str, Any], idx: int, total: int) -> None:
        t = self.theme
        self.header(str(spec.get("eyebrow") or "PHÂN TÍCH CHUYÊN SÂU"), str(spec.get("title") or "Giải pháp & Ứng dụng"), str(spec.get("subtitle") or ""))
        items = list(spec.get("cards") or [])
        if not items:
            items = [{"title": f"Điểm nhấn {i+1}", "body": str(b)} for i, b in enumerate((spec.get("bullets") or [])[:3])]
        items = items[:3] or [{"title": "Giải pháp cốt lõi", "body": "Tối ưu quy trình và nâng cao trải nghiệm người dùng."}]

        y = 148.0
        row_h = 102.0
        gap = 14.0
        for i, it in enumerate(items):
            ry = y + i * (row_h + gap)
            self.shape("roundRect", 52, ry, 444, row_h, fill=t["card"], line=t["card_border"])
            self.shape("rect", 52, ry + 14, 5, row_h - 28, fill=t["accent"] if i % 2 == 0 else t["accent2"], line="none")
            self.text(72, ry + 14, 408, 28, str(it.get("title") or f"Hạng mục {i+1}"), size=14.5, color=t["title"], bold=True)
            desc = str(it.get("body") or " • ".join(str(p) for p in (it.get("points") or [])))
            self.text(72, ry + 44, 408, 48, desc, size=11.5, color=t["body"])

        visual_prompt = str(spec.get("visual_prompt") or f"modern AI workspace illustration {spec.get('title', 'innovation')}")
        self.image(visual_prompt, 522, 148, 386, 334)
        self.footer(idx, total, str(spec.get("footer") or "VietSlide"))

    def draw_roadmap(self, spec: dict[str, Any], idx: int, total: int) -> None:
        t = self.theme
        self.header(str(spec.get("eyebrow") or "LỘ TRÌNH TRIỂN KHAI"), str(spec.get("title") or "Kế hoạch hành động"), str(spec.get("subtitle") or ""))
        steps = list(spec.get("steps") or spec.get("cards") or [])[:4]
        if not steps:
            steps = [
                {"phase": "GĐ 1", "title": "Khảo sát & Chuẩn hóa", "points": ["Đánh giá hiện trạng", "Xác định mục tiêu"]},
                {"phase": "GĐ 2", "title": "Thử nghiệm (Pilot)", "points": ["Triển khai nhóm mẫu", "Đo lường hiệu quả"]},
                {"phase": "GĐ 3", "title": "Nhân rộng toàn diện", "points": ["Đào tạo vận hành", "Tối ưu liên tục"]},
            ]

        n = len(steps)
        gap = 18.0
        cw = (856.0 - gap * (n - 1)) / n
        # Connector line across circles
        self.shape("rect", 90, 182, 780, 4, fill=t["accent2"], line="none")

        for i, st in enumerate(steps):
            cx = 52.0 + i * (cw + gap)
            badge_x = cx + cw / 2.0 - 24.0
            self.shape("ellipse", badge_x, 160, 48, 48, fill=t["accent2"], line=t["accent"])
            phase = str(st.get("phase") or f"0{i+1}")[:6]
            self.text(badge_x + 2, 172, 44, 24, phase, size=12, color="#FFFFFF", bold=True, align="center")

            self.shape("roundRect", cx, 224, cw, 256, fill=t["card"], line=t["card_border"])
            self.text(cx + 16, 240, cw - 32, 46, str(st.get("title") or f"Bước {i+1}"), size=14.5, color=t["title"], bold=True)
            pts = st.get("points") or st.get("bullets") or ([st.get("body")] if st.get("body") else [])
            body = "\n\n".join(f"• {str(p).lstrip('•- ')}" for p in pts[:4] if str(p).strip())
            if body:
                self.text(cx + 16, 294, cw - 32, 174, body, size=11.5, color=t["body"])

        self.footer(idx, total, str(spec.get("footer") or "VietSlide"))

    def draw_closing(self, spec: dict[str, Any], idx: int, total: int) -> None:
        t = self.theme
        eyebrow = str(spec.get("eyebrow") or "KẾT LUẬN & HÀNH ĐỘNG")
        title = str(spec.get("title") or "Sẵn sàng cho bước chuyển mình tiếp theo")
        subtitle = str(spec.get("subtitle") or "")
        actions = [str(x).strip() for x in (spec.get("actions") or spec.get("bullets") or []) if str(x).strip()][:3]

        self.shape("roundRect", 360, 88, 240, 28, fill=t["accent_soft"], line="none")
        self.text(370, 92, 220, 22, eyebrow.upper(), size=10, color=t["pill_text"], bold=True, align="center")
        self.text(90, 136, 780, 96, title, size=34 if len(title) <= 45 else 28, color=t["title"], bold=True, align="center")
        if subtitle:
            self.text(140, 238, 680, 56, subtitle, size=14, color=t["muted"], align="center")

        if actions:
            gap = 18.0
            cw = (820.0 - gap * (len(actions) - 1)) / len(actions)
            for i, act in enumerate(actions):
                cx = 70.0 + i * (cw + gap)
                self.shape("roundRect", cx, 326, cw, 118, fill=t["card"], line=t["card_border"])
                self.shape("rect", cx + 18, 342, 34, 4, fill=t["accent"], line="none")
                self.text(cx + 18, 356, cw - 36, 76, act, size=12.5, color=t["body"], bold=True)

        self.footer(idx, total, str(spec.get("footer") or "Cảm ơn đã lắng nghe"))

    def render_deck(self, slides: list[dict[str, Any]], replace_empty_first_slide: bool = True) -> dict[str, Any]:
        self.ensure_document()
        total = len(slides)
        built = []
        for idx, spec in enumerate(slides, start=1):
            self.prepare_clean_slide(reuse_current_if_empty=(idx == 1 and replace_empty_first_slide))
            self.background()
            layout = str(spec.get("layout") or ("cover" if idx == 1 else "pillars")).strip().lower()
            if layout in ("cover", "hero", "title"):
                self.draw_cover(spec, idx, total)
            elif layout in ("kpi", "metrics", "stats", "dashboard"):
                self.draw_kpi(spec, idx, total)
            elif layout in ("split_visual", "split", "visual", "two_column"):
                self.draw_split_visual(spec, idx, total)
            elif layout in ("roadmap", "timeline", "steps"):
                self.draw_roadmap(spec, idx, total)
            elif layout in ("closing", "cta", "conclusion", "thank_you"):
                self.draw_closing(spec, idx, total)
            else:
                self.draw_pillars(spec, idx, total)
            built.append({"slide": idx, "layout": layout, "title": spec.get("title", "")})
        # Jump back to slide 1 so the user sees the cover first
        try:
            self.rpc.cmd("slide.go", {"index": 0})
        except Exception:
            pass
        return {"ok": True, "theme": self.theme["name"], "slides_built": len(built), "slides": built}


def make_build_presentation_deck_tool(
    control_port: int,
    token_file: Path,
    assets_dir: Path,
    gemini_fn: Callable[[str, str], tuple[bytes, str] | None] | None = None,
):
    """Create the single-turn high-craft slide deck builder tool for the Antigravity SDK agent."""

    def build_presentation_deck(
        slides_json: str,
        theme: str = "midnight",
        replace_empty_first_slide: bool = True,
    ) -> str:
        """Builds 1 to 6 executive-grade, pixel-aligned 16:9 slides directly in the live VietSlide
        window in ONE tool call (zero placeholder overlap, clean Vietnamese typography, curated
        theme palette, and automatic editorial visuals).

        Args:
            slides_json: JSON array string of slide objects. Each slide object supports:
                - layout: "cover" | "pillars" | "kpi" | "split_visual" | "roadmap" | "closing"
                - eyebrow: Short uppercase kicker (2-4 words)
                - title: Concise Vietnamese slide title
                - subtitle: 1-sentence subtitle
                - tags: (for cover) list of 2-3 short highlight chips
                - visual_prompt: (for cover / split_visual) English visual description (no text in image)
                - cards: (for pillars / split_visual) list of {"title": "...", "points": ["...", "..."]} or {"title": "...", "body": "..."}
                - metrics: (for kpi) list of {"value": "+42%", "label": "...", "note": "..."}
                - insights: (for kpi) list of 2-3 short insight bullets
                - chart_tsv: (optional for kpi) tab-separated data e.g. "Quy\\tDoanh thu\\nQ1\\t12\\nQ2\\t18\\nQ3\\t26\\nQ4\\t35"
                - steps: (for roadmap) list of {"phase": "Q1", "title": "...", "points": ["...", "..."]}
                - actions: (for closing) list of 2-3 short next-step takeaways
                - footer: Optional footer label
            theme: Visual theme name: "midnight" (dark navy, default), "ivory" (clean light), "emerald" (dark teal), or "warm" (editorial cream).
            replace_empty_first_slide: If true, cleanly replaces an untouched blank Slide 1 instead of leaving an empty Slide 1 behind.
        """
        try:
            parsed = json.loads(slides_json)
            if isinstance(parsed, dict) and "slides" in parsed:
                parsed = parsed["slides"]
            if not isinstance(parsed, list) or not parsed:
                return json.dumps({"ok": False, "error": "slides_json must be a non-empty JSON array of slides"})
        except Exception as exc:
            return json.dumps({"ok": False, "error": f"Invalid slides_json: {exc}"})

        chosen = THEMES.get((theme or "midnight").strip().lower(), THEMES["midnight"])
        rpc = VietSlideRpc(control_port, token_file)
        canvas = StudioCanvas(rpc, chosen, assets_dir, gemini_fn)
        try:
            result = canvas.render_deck(parsed[:6], replace_empty_first_slide=bool(replace_empty_first_slide))
            print(f"[tool] build_presentation_deck OK ({result['slides_built']} slides, theme={chosen['name']})", flush=True)
            return json.dumps(result, ensure_ascii=False)
        except Exception as exc:
            print(f"[tool] build_presentation_deck FAILED: {exc}", flush=True)
            return json.dumps({"ok": False, "error": str(exc)}, ensure_ascii=False)

    return build_presentation_deck
