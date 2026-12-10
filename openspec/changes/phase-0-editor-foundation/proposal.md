# Proposal

## Why

VietSlide chưa có mã nguồn; tài liệu đã mô tả sản phẩm nhưng tích hợp IME, PPTX, PDF và media/cửa sổ chưa được kiểm chứng. Cần một lát cắt nhỏ có nghiệm thu trước khi xây đầy đủ M1/M2.

## What Changes

- Khởi tạo workspace 5 crate và pin bộ toolchain/dependency sau compile probe.
- Xây phiên editor tối thiểu: deck, slide, text, ảnh PNG/JPEG, hình chữ nhật, Command và Undo/Redo; kiểm tra lỗi không đổi state.
- Kiểm chứng IME tiếng Việt, text autosave khi còn focus và hủy drag.
- Chia sẻ layout CPU cho màn hình/PDF; mở/sửa/lưu PPTX theo subset có kiểm tra passthrough.
- PoC media và cửa sổ Native/WASM tách biệt để ra quyết định codec, không coi đã có sản phẩm media hoàn chỉnh.
- Ghi bằng chứng từng gate; không tự ghi pass cho OS chưa chạy.

In-Scope: nền tảng và thử nghiệm Phase 0. Out-of-Scope: đầy đủ 7 layout/6 theme, Master editor hoàn chỉnh, bảng/biểu đồ, animation, AI/collab, đóng gói production. Đây không phải change hoàn thiện M1/M2.

## Capabilities

### New Capabilities
- `editor-session`: trạng thái tài liệu, command và thao tác editor tối thiểu.
- `vietnamese-text-editing`: nhập text, IME, Undo và snapshot khi đang focus.
- `document-interoperability`: subset PPTX, bảo toàn tài nguyên và ghi file an toàn.
- `slide-output`: layout chung và PDF nhất quán với màn hình.
- `platform-presentation`: kiểm chứng cửa sổ và media backend theo nền tảng.

### Modified Capabilities
Không có; kho main spec đang trống.

## Impact

Dự kiến tác động apps/vietslide-desktop, crates/model, engine, render, pptx; web dùng harness PoC độc lập trước khi tách app chính. ERD liên quan DECK, THEME, SLIDE_MASTER, SLIDE_LAYOUT, PLACEHOLDER, SLIDE, ELEMENT, ASSET; chỉ subset được triển khai. Không tạo database SQL. Các artifact hiện là kế hoạch, không phải bằng chứng đã build/test. Chưa có breaking change vì chưa có code phát hành.
