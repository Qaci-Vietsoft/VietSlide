# Kiểm tra cuối sau Antigravity — 09/12/2026

> Cập nhật sau review: ba vấn đề dưới đây đã được xử lý ở lượt tiếp theo. Xem [kết quả fix và binary mới](../fix-final-2026-12-09/RESULT.md). Nội dung bên dưới giữ làm bằng chứng lịch sử.

Chưa thể chốt toàn bộ chức năng đã sạch lỗi. Không sửa source sản phẩm hoặc thay kết quả của Antigravity trong lượt review này.

## 1. Bản chạy chưa chứa hai bản sửa mới

- `deckcraft-base/crates/ui-egui/src/phone.rs` sửa lúc 11:51:54 và `assistant.rs` lúc 11:52:26.
- `dist/VietSlide.exe` và `dist/VietSlide-Day2-Day3.exe` vẫn có timestamp 11:10:56, hash `2BFECC58C1F70231C4128010A39EE710E8A7286DF666E679A25543DB551C7F09`, đúng bản Codex build trước đó.
- Log regression Antigravity lúc 11:31 cũng có trước hai sửa đổi này.

Vì vậy các sửa dịch radio AI và đóng socket chưa được nghiệm thu trên executable mới. Cần build lại một lần sau khi chốt fix và chạy lại ca liên quan, ghi hash mới; kết quả test bản cũ không chứng minh source mới đã được đóng gói.

## 2. Tái hiện được lỗi HTTP điện thoại trên bản đang phát

Đã chạy process QA riêng, bind trực tiếp `127.0.0.1`, dùng `http.client` để tránh proxy và tự theo redirect. Thử POST `/next` ngoài show, kỳ vọng HTTP 409 có body hoàn chỉnh:

| Body | Số lần nhận đủ HTTP 409 / 5 | Lỗi |
|---|---:|---|
| 0 byte | 4 | 1 lần `ConnectionAbortedError`, WinError 10053 |
| 1 byte | 5 | Không |
| 4.096 byte | 0 | 5 lần `ConnectionResetError`, WinError 10054 |
| 65.536 byte | 0 | 5 lần `ConnectionResetError`, WinError 10054 |

Bằng chứng: [phone-http-repro.json](phone-http-repro.json).

Source `phone.rs:48` chỉ đọc đến hết header. Hai cặp `flush()` / `shutdown(Write)` mới thêm ở dòng 83–84 và 101–102 không tiêu thụ phần request body còn lại. Do đó chúng chưa xử lý căn nguyên của trường hợp body chưa được đọc khi đóng TCP. Cần phân tích/giới hạn Content-Length và hoàn tất hoặc từ chối request có kiểm soát trước khi đóng socket; thêm regression cho body được gửi qua nhiều đợt, body rỗng và đọc response bằng HTTP client chuẩn. Không tự retry POST khi kết quả chưa rõ, vì lệnh có thể đã được xếp hàng.

Lượt cuối của Antigravity có D3-10 PASS không phủ định lỗi tái hiện: runner chỉ thử một lượt với `data=b""` và tự theo 303, còn lỗi có tính không ổn định.

## 3. Ca D3-16 có thể PASS sai

Trong `reports/antigravity-day2-day3/run_qa_day2_day3.py:1105`:

- Dùng provider `openaiCompat`; code hiện tại chỉ nhận `ollama`, `gemini`, `openai`.
- Dùng `apiKeyEnv`; trường cấu hình đúng là `key_env`.
- Bắt mọi exception rồi đặt `blocked_no_consent=True`.
- Nhánh có `GEMINI_API_KEY` chỉ kiểm tra biến tồn tại và biến boolean trên, không thực hiện generation thật với `allowExternal=True`.

Đã thử đúng payload của runner trên CLI đang phát: nó trả lỗi **chọn provider không hợp lệ**, trước khi kiểm tra sự đồng ý gửi dữ liệu. Bằng chứng: [consent-test-config-error.log](consent-test-config-error.log).

Cần dùng cấu hình hợp lệ, kiểm tra đúng nguyên nhân từ chối và dùng mock để chứng minh chưa gửi HTTP. Ca Gemini thật phải thật sự gửi request và kiểm tra draft; nếu thiếu khóa thì giữ BLOCKED. Các bằng chứng Gemini thật của Codex ở lượt trước vẫn là bằng chứng riêng, không biến ca này thành PASS.

## 4. Báo cáo và phạm vi PASS cần đồng bộ

- Matrix hiện tại: **22 PASS, 0 FAIL, 5 BLOCKED**, tổng 27 ca.
- `RESULT.md` đã cập nhật bảng tổng nhưng phần “Day 3 highlights” còn ghi **13 PASS, 2 FAIL, 2 BLOCKED**, không khớp matrix mới (Day 3 hiện 14 PASS, 0 FAIL, 3 BLOCKED).
- D2-09 PASS chỉ chứng minh hệ thống báo thiếu từ điển: `vi-VN available=False`, issues=0. Chưa chứng minh sửa lỗi chính tả/thesaurus tiếng Việt offline; nên tách ca báo thiếu từ điển PASS và ca chức năng phụ thuộc từ điển BLOCKED.
- D3-17 tự ghi PASS sau khi chụp dark/light; chưa assert nhãn tiếng Việt, keyboard hoặc DPI. Cần giữ riêng các phần đã kiểm tra và phần chưa có bằng chứng.

## Kiểm tra của Codex

- `cargo fmt --all --check`: PASS.
- Clippy engine + UI `--all-targets -- -D warnings`: PASS, log và exit code trong thư mục này.
- Kiểm tra HTTP độc lập: tái hiện lỗi như bảng trên, không dùng API key và không sửa tài liệu người dùng.
- Kiểm tra payload API consent của runner: xác nhận lỗi provider bị bắt nhầm thành consent rejection.
- Focused test trên source hiện tại cho phone/assistant: **3/3 PASS**, exit 0 (`focused-tests.log`). Các test này không có POST body lớn, nên không thay thế ca HTTP vừa tái hiện trên bản phát.
- Hai lỗi font baseline vẫn được báo trong regression trước: thiếu Hangul và glyph `漢`; chưa có bằng chứng đã khắc phục.

Ưu tiên: sửa HTTP + ca test sai → build executable mới → chạy lại và cập nhật một bộ báo cáo thống nhất. Các ca mic, hai màn hình, điện thoại thật và Gemini của lượt Antigravity còn BLOCKED thì chưa đánh dấu nghiệm thu.
