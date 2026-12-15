# Prompt bàn giao — đóng gói demo VietSlide

Hãy tiếp tục đóng gói bản demo Windows của VietSlide. Ưu tiên hoàn thành bản chạy
được để demo; chưa mở rộng thêm tính năng hoặc thiết kế lại UI.

## Trạng thái đã làm

- Workspace: `D:/VietSlide`; mã ứng dụng: `D:/VietSlide/deckcraft-base`.
- EXE hiện tại **đã build thành công**, không cần build lại nếu không sửa source:
  `D:/VietSlide-reference-deckcraft/target/debug/deckcraft.exe`.
- Đã chép EXE mới vào:
  `D:/VietSlide/dist/VietSlide-Demo-2026-12-14/VietSlide-Demo.exe`.
- Thư mục demo có `HUONG-DAN.txt`, `BUILD-INFO.json`, `SHA256.txt`, bài mẫu
  `Mau-Bo-Cuc-VietSlide.pptx` (24 slide), LICENSE/NOTICE/ATTRIBUTION và licenses.
- Log build: `D:/VietSlide/reports/vietslide-demo-build.log` — Finished dev,
  41,41 giây. Đây là bản demo dev, chưa phải release tối ưu hoặc nghiệm thu cuối.
- Log test: `D:/VietSlide/reports/slide-design-review-ui-tests.log` — **19 passed**.
- Vừa sửa Ctrl+A trong ô chat chọn nhầm đối tượng slide; regression test đã qua.
- Bản nguồn mới có gallery 8 bố cục × 3 theme, chọn mẫu cho AI, mode thiết kế v2,
  xem trước/sau, xem lớn, cảnh báo bố cục, Apply/Cancel và Undo/Redo.
- **Chưa chạy smoke test trên EXE trong thư mục demo; chưa tạo ZIP**. Không báo hai
  việc này đã thành công trước khi thực hiện và lưu bằng chứng.

## Việc cần hoàn tất

1. Đọc `AGENTS.md` áp dụng cho workspace/source. Giữ toàn bộ thay đổi chưa commit;
   không reset, stash, clean, xóa target hoặc ghi đè các bản EXE cũ trong dist.
2. Đối chiếu hash EXE với `BUILD-INFO.json`/`SHA256.txt`; kiểm tra bộ demo không kèm
   `.env`, API key, hội thoại, profile hoặc cấu hình cá nhân. Không in credential.
3. Chạy smoke test trên **EXE đã đóng gói**, không chạy nhầm bản cũ:
   `python D:/VietSlide/reports/vietslide-demo-smoke.py`
   Script đã chuẩn bị nhưng chưa được thực thi/xác nhận. Đọc trước khi chạy. Nó mở
   EXE bằng profile riêng và control API có token, mở bài mẫu 24 trang, render PNG,
   mở gallery offline, lưu một PPTX trong reports, chụp ảnh kèm accessibility tree
   rồi đóng đúng process đã tạo. Không dùng API AI hoặc credential thật.
4. Kiểm tra kết quả tại `reports/vietslide-demo-smoke-result.json` và ảnh/log của
   lần chạy. Nếu script lỗi do tham số control, sửa script theo source/docs thật;
   không giả kết quả. Có thể kiểm tra tay nếu cần, ghi rõ phần nào đã kiểm tra.
5. Nếu có lỗi khiến app không mở hoặc demo cơ bản không dùng được, sửa tối thiểu,
   chạy test liên quan và build lại. Không mở rộng scope thành làm toàn bộ bước 8.
6. Nếu cần build lại, dùng PowerShell trong `D:/VietSlide/deckcraft-base`:

   ```powershell
   $env:CARGO_TARGET_DIR='D:/VietSlide-reference-deckcraft/target'
   $env:CRAFT_FONTS_DIR='D:/VietSlide/craft-fonts'
   cargo build -j2 -p deckcraft --config profile.dev.package.deckcraft-engine.opt-level=0 --config profile.dev.package.deckcraft-engine.debug=0 --config profile.dev.package.deckcraft-ui-egui.opt-level=0 --config profile.dev.package.deckcraft-ui-egui.debug=0 --config profile.dev.package.deckcraft.opt-level=0 --config profile.dev.package.deckcraft.debug=0
   ```

   Chép EXE mới vào đúng thư mục demo và cập nhật hash sau khi build thành công.
   Không chuyển target về ổ C; không đổi sang release cold build chỉ để đóng gói
   tạm. Không chạy hai Cargo build cạnh tranh cùng target.
7. Sau khi smoke test đạt, cập nhật BUILD-INFO với bằng chứng thật rồi nén cả thư
   mục thành `D:/VietSlide/dist/VietSlide-Demo-2026-12-14.zip`. Giữ nguyên giấy phép
   và bài mẫu. Kiểm tra ZIP mở được, có EXE/README/bài mẫu và hash khớp sau giải nén.
8. Bàn giao đường dẫn EXE + ZIP, dung lượng và cách mở: giải nén rồi nhấp đúp EXE,
   không cần Rust/Cargo. Nêu rõ đây là demo tạm, AI cần API key riêng hoặc Ollama.

## Ràng buộc

- Không đưa khóa từng xuất hiện trong chat vào source, binary, ZIP hoặc test.
- Không gọi Gemini/model thật khi làm task đóng gói này. Ngân sách 12 lượt cho
  PoC/nghiệm thu vẫn chưa dùng; khóa mới chưa được xác nhận cấu hình.
- Không nhầm bản đóng gói demo với việc hoàn tất mục tiêu thiết kế slide đến bước
  8. OpenSpec `vietslide-agent-slide-design` hiện xác minh **15/33**; các phần UI
  vừa làm còn cần cập nhật nghiệm thu riêng, vision/model thật và 15×7 chưa hoàn tất.
- Không sửa đồng loạt source hoặc dọn/xóa các artifact của người dùng. Không phát
  hành lên Internet, commit hoặc push trong task này.
