# Báo cáo Kiểm kê Môi trường Phát triển — Phase 0 (`phase-0-editor-foundation`)

> **Mục tiêu:** Ghi nhận hiện trạng phần cứng, toolchain Rust/WASM, C/C++ linker và các công cụ kiểm thử PoC trên máy Windows trước khi triển khai Phase 0 (Task 1.1).  
> **Trạng thái tổng quan:** **READY (ĐÃ SẴN SÀNG)** — Đã xác minh đầy đủ **Rust/WASM toolchain** (`rustup 1.29.3`, `rustc 1.100.1`, `cargo 1.100.1`, `rustfmt`, `clippy`, `wasm32-unknown-unknown`, `trunk 0.22.2`), **Visual Studio 2022 Build Tools (`VCTools` 17.14.45 / MSVC `14.44.35207`)** cùng toàn bộ công cụ nền tảng và kiểm thử PoC (`PowerPoint`, `Chrome`, `Edge`, `UniKey`, `ffmpeg`).

---

## 1. Hệ điều hành, Phần cứng & Màn hình (OS / Hardware / DPI)

| Hạng mục | Giá trị ghi nhận |
|---|---|
| **Hệ điều hành** | Microsoft Windows 11 Home Single Language 24H2 (Version `10.0.26100`, Build `26100.9711`, 64-bit) |
| **CPU** | 12th Gen Intel(R) Core(TM) i7-12700H (14 nhân vật lý / 20 luồng logic) |
| **RAM** | 31.63 GB (~32 GB) |
| **GPU rời** | NVIDIA GeForce RTX 3060 Laptop GPU (Driver `32.0.15.9200`) |
| **GPU tích hợp** | Intel(R) Iris(R) Xe Graphics (Driver `32.0.101.6790`, xuất hình `1920x1080 @ 144Hz`) |
| **Màn hình** | 1 màn hình chính (`\\.\DISPLAY1`), độ phân giải vật lý `1920x1080 @ 144Hz`, kích thước logic `1536x864` |
| **DPI / Scaling** | `AppliedDPI = 120` (tỷ lệ scale **125%**, `devicePixelRatio = 1.25`) — phù hợp kiểm thử HiDPI canvas |

---

## 2. Rust Toolchain & Công cụ WebAssembly (READY)

- **Thư mục binary:** `C:\Users\Admin\.cargo\bin` (cài qua `winget install --id Rustlang.Rustup -e`).
- **Toolchain mặc định:** `stable-x86_64-pc-windows-msvc` (active, default).

| Công cụ / Lệnh kiểm tra | Trạng thái | Phiên bản / Kết quả xác minh |
|---|---|---|
| `rustc --version` | Có | `rustc 1.100.1 (20ddd0171 2026-11-25)` |
| `cargo --version` | Có | `cargo 1.100.1 (3acc79c0c 2026-11-05)` |
| `rustup --version` | Có | `rustup 1.29.3 (edbc831ce 2026-11-02)` |
| `rustup target list --installed` | Có | `x86_64-pc-windows-msvc`, `wasm32-unknown-unknown` |
| `rustfmt` & `clippy` | Có | Đã cài sẵn và cập nhật mới nhất trong toolchain `stable` |
| `trunk --version` | Có | `trunk 0.22.2` (`C:\Users\Admin\.cargo\bin\trunk.exe`, bản dựng sẵn từ GitHub Release `v0.22.2`) |
| `wasm-pack --version` | Tùy chọn | Chưa cài (không bắt buộc cho Phase 0 khi đã có `trunk`) |

---

## 3. C/C++ Linker (MSVC Build Tools) & Công cụ Phát triển Chung (READY)

| Công cụ | Trạng thái | Phiên bản / Đường dẫn / Chi tiết |
|---|---|---|
| **VS 2022 Build Tools (`VCTools`)** | Có | Phiên bản `17.14.45` — `C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools` (xác minh qua `vswhere.exe -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) |
| `cl.exe` | Có | `C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Tools\MSVC\14.44.35207\bin\Hostx64\x64\cl.exe` |
| `link.exe` | Có | `C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Tools\MSVC\14.44.35207\bin\Hostx64\x64\link.exe` |
| `vswhere.exe` | Có | `C:\Program Files (x86)\Microsoft Visual Studio\Installer\vswhere.exe` (v3.1.7) |
| `winget` | Có | `v1.29.380` (`C:\Users\Admin\AppData\Local\Microsoft\WindowsApps\winget.exe`) |
| `git` | Có | `git version 2.53.0.windows.2` (`D:\Git\cmd\git.exe`) |
| `node` | Có | `v24.14.0` (`C:\Program Files\nodejs\node.exe`) |
| `python` | Có | `Python 3.11.9` (`C:\Users\Admin\AppData\Local\Programs\Python\Python311\python.exe`) |

---

## 4. Công cụ Kiểm thử PoC (PoC Test Tools — READY)

| Công cụ | Trạng thái | Phiên bản / Đường dẫn |
|---|---|---|
| **Microsoft PowerPoint** | Có | `v16.0.4266.1001` (`C:\Program Files\Microsoft Office\Office16\POWERPNT.EXE`) |
| **Google Chrome** | Có | `v158.0.8127.108` (`C:\Program Files\Google\Chrome\Application\chrome.exe`) |
| **Microsoft Edge** | Có | `v158.0.4370.61` (`C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe`) |
| **Bộ gõ tiếng Việt (UniKey / EVKey)** | Có (đang chạy) | `UniKeyNT.exe` (`C:\Program Files\UniKey\UniKeyNT.exe`) đang chạy nền; không thấy EVKey. |
| **FFmpeg** | Có | `ffmpeg version 8.1.1-full_build-www.gyan.dev` (`...\Gyan.FFmpeg...\bin\ffmpeg.exe`) |

---

## 5. Lưu ý khi Chạy lệnh PowerShell trong Phase 0

- Trong các shell mở mới trước khi hệ thống nạp lại User `PATH`, thêm tiền tố `$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"` để gọi `cargo`, `rustc`, `rustup`, `trunk`.
- `cargo` tự động tìm MSVC linker (`link.exe`) thông qua `vswhere`/VS 2022 Build Tools đã cài đặt.
