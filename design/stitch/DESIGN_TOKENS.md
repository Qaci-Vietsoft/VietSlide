# VietSlide — Hệ Thống Design Tokens (`DESIGN_TOKENS.md`)

- **Phong cách**: Desktop Ribbon gọn, sáng, quen thuộc kiểu phần mềm trình chiếu; nhận diện **VietSlide Cam ấm**, tiếng Việt có dấu rõ ràng, ưu tiên không gian Canvas tối đa.
- **Nguyên tắc**: Mọi màu sắc, khoảng cách, bán kính bo góc, cỡ chữ đều là **token** (dễ đổi sau này, dùng chung cho Light & Dark), không hardcode màu rải rác trong widget.

---

## 1. Bảng Màu (Light & Dark Mode)

| Token | Light Mode (Mặc định) | Dark Mode | Vai trò sử dụng |
|---|---|---|---|
| `brand.primary` | `#2563EB` (VietSlide/VietWord Blue — đã chốt Hướng 2) | `#3B82F6` | Nút Primary, tab đang chọn, trạng thái Active |
| `brand.onPrimary` | `#FFFFFF` (**tương phản 5.17:1 ≥ 4.5:1 WCAG AA**) | `#FFFFFF` (hoặc `#0F172A` trên `#60A5FA`) | Chữ & icon nằm trên nền `brand.primary` |
| `brand.accentDecorative` | `#3B82F6` | `#60A5FA` | Viền chọn slide, gạch chân tab, điểm nhấn đồ họa |
| `brand.primaryHover` | `#1D4ED8` (trên `#FFFFFF`: 6.70:1) | `#60A5FA` | Hover nút Primary |
| `brand.primaryPressed` | `#1E40AF` (trên `#FFFFFF`: 8.59:1) | `#2563EB` | Pressed nút Primary |
| `brand.primarySubtle` | `#EFF6FF` | `#1E3A8A` | Nền nút đang chọn (Toggle On), highlight nhẹ |
| `surface.app` | `#F3F4F6` | `#18191C` | Nền tổng thể cửa sổ, vùng quanh canvas |
| `surface.chrome` | `#FFFFFF` | `#222429` | Nền Ribbon card, Title bar, Status bar, Side pane |
| `surface.sidebar` | `#F8F9FA` | `#1E2025` | Nền cột Thumbnail trái |
| `surface.elevated` | `#FFFFFF` | `#2A2D34` | Dialog, Popup Menu, Tooltip, Floating Presenter |
| `surface.canvasBackdrop` | `#E5E7EB` | `#111215` | Vùng trống xung quanh trang slide giúp slide trắng nổi bật |
| `border.subtle` | `#E2E5EA` | `#32363F` | Đường chia nhóm Ribbon, viền pane, viền status bar |
| `border.strong` | `#C7CDD6` | `#464C59` | Viền input, viền nút outline, viền thumbnail thường |
| `border.focus` | `#E85D1A` | `#F47B3B` | Viền focus bàn phím (2px solid) |
| `text.primary` | `#1A1D23` | `#F1F3F6` | Nhãn công cụ, tiêu đề, văn bản chính |
| `text.secondary` | `#525B6B` | `#A4ACB9` | Nhãn nhóm Ribbon, thông tin phụ, số slide |
| `text.disabled` | `#9CA3AF` | `#5C6370` | Chữ nút Disabled / Chưa hỗ trợ |
| `state.hover` | `#EEF0F4` | `#2E323B` | Nền hover nút Ribbon / Menu item |
| `state.pressed` | `#E2E6EC` | `#383D47` | Nền nhấn nút |
| `state.selected` | `#FFF1E8` | `#3B2317` | Nền mục đang chọn |
| `semantic.success` | `#15803D` | `#4ADE80` | Đã lưu, xuất tệp thành công |
| `semantic.warning` | `#B45309` | `#FBBF24` | Chưa lưu (`*`), cảnh báo giới hạn |
| `semantic.error` | `#DC2626` | `#F87171` | Lỗi dữ liệu biểu đồ, lỗi mở/lưu tệp, lỗi API |
| `contextual.accent` | `#0F766E` (Teal) | `#2DD4BF` | Đánh dấu nhóm Tab Ngữ Cảnh (Bảng/Ảnh/Hình/Biểu đồ/Sơ đồ/Media) |
| `master.accent` | `#7C3AED` (Violet) | `#A78BFA` | Đánh dấu chế độ Bản cái (Slide/Handout/Notes Master) |

---

## 2. Kiểu Chữ (Typography — Hỗ Trợ Tiếng Việt Đầy Đủ)

- **Font ưu tiên trên Windows**: `Segoe UI`, fallback `Inter` / `Noto Sans` (đảm bảo dấu tiếng Việt `ệ, ứ, ỗ, ặ` không dính nhau hoặc bị cắt đỉnh).
- `type.titleBar`: `13pt` SemiBold (line-height `18pt`)
- `type.ribbonTab`: `12.5pt` Medium / SemiBold khi active
- `type.ribbonLabel`: `11.5pt` Regular (nhãn nút Stacked/Inline, không cắt chữ giữa từ)
- `type.ribbonGroup`: `10.5pt` Regular, `text.secondary` (tên nhóm ở đáy Ribbon)
- `type.dialogTitle`: `16pt` SemiBold
- `type.body`: `13pt` Regular
- `type.caption`: `11pt` Regular (status bar, số trang, badge)

---

## 3. Kích Thước Khung & Responsive (DPI 100% / 150% / 200%)

> Lưu ý: Kích thước dưới đây là **egui points tham chiếu** (tính cả title bar hệ điều hành), không đồng nhất cứng với pixel vật lý.

| Thành phần | 1440×900 (Chuẩn) | 1280×720 (Thu gọn) | 1920×1080 (Rộng) |
|---|---|---|---|
| Title bar + QAT | `36pt` | `34pt` | `38pt` |
| Ribbon Tab Strip | `30pt` | `28pt` | `30pt` |
| Ribbon Card (mở) | `84pt` | `80pt` | `86pt` |
| Cột Thumbnail trái | `216pt` | `180pt` | `240pt` |
| Side Pane phải (chỉ khi mở) | `300pt` (mặc định **đóng**) | `280pt` (mặc định **đóng**) | `320pt` (mặc định **đóng**) |
| Status Bar | `26pt` | `24pt` | `28pt` |
| Tỷ lệ Canvas còn lại | **Chưa đo thực nghiệm trên build egui** (mục tiêu rộng tối đa do đóng mặc định pane phải; khi mở pane Bình luận 300pt, canvas tự co theo vùng còn lại) | **Chưa đo thực nghiệm** (thumbnail thu gọn 180pt, Ribbon thu gọn nhóm) | **Chưa đo thực nghiệm** |

### Hành vi co giãn khi thiếu chiều ngang
- Nhóm Ribbon tự thu gọn theo cấp độ (`Full` → `Compact` → `Overflow Button` mở popup menu), **không dùng một thanh cuộn ngang khổng lồ duy nhất**.
- Mọi nút thu gọn đều giữ `tooltip` đầy đủ tên tiếng Việt + phím tắt + lý do nếu bị `disabled`.

---

## 4. Ánh Xạ Sang Rust / `egui` + `craft-libs`
- **Tái sử dụng trực tiếp**: `craft::menu::Ribbon`, `RibbonGroup`, `RibbonRow`, `Button` (`Arrangement::Stacked` / `Inline`), `ViewportWindow`, `ParamDialog`, `theme.rs`, `app/scheme.rs`.
- **Phần gần nhất trong egui**:
  - Đổ bóng mềm (CSS `box-shadow`) → ánh xạ thành `egui::Shadow` nhẹ (`blur: 8`, alpha thấp) + viền `1.0pt border.subtle`.
  - Glass/blur nền → không dùng trong egui desktop để giữ FPS 60 mượt; thay bằng màu đặc `surface.elevated`.
  - Biểu tượng đồng nhất → dùng bộ `Icon` sẵn có trong `crates/ui-egui/src/icons.rs`.
