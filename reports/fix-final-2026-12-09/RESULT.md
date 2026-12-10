# Kết quả sửa HTTP, QA API và cập nhật executable — 09/12/2026

Đã sửa ba vấn đề của lượt review và cập nhật `dist/VietSlide.exe`, `dist/VietSlide-Day2-Day3.exe`. Bản staging cùng nội dung là `dist/VietSlide-Http-Fixed.exe`. Bản trước được giữ ở `dist/VietSlide-Before-Http-Fix.exe`.

GUI SHA256: `48ED1918D1508A6B76DBD15CF6F42B60BCE18D5C1CB9B4388B74CCF5BF5B8B9C`.
CLI SHA256: `158746B24F0609069D2BF306392C8D952BD521C3D54B7743157FB3E7B83FDFB2`.

## Đã thay đổi

- Server điện thoại đọc đủ Content-Length trước khi enqueue; tối đa 8 KiB header, 64 KiB body và hai giây để đọc request. Từ chối Content-Length lặp/sai, Transfer-Encoding không hỗ trợ và body thiếu mà không điều hướng.
- Sau khi trả response, half-close chiều ghi và chờ/drain chiều đọc có giới hạn, tránh Windows reset kết nối khi đóng socket còn dữ liệu chưa đọc.
- Ca D3-16 dùng `provider=gemini`, `key_env=GEMINI_API_KEY`, yêu cầu đúng lỗi consent. Nhánh có khóa phải thực sự gọi Rust CLI và nhận draft không rỗng, không PASS chỉ vì biến môi trường tồn tại.
- Test điện thoại dùng loopback trực tiếp, bỏ proxy, không tự theo redirect để kiểm tra 303; thêm POST body lớn lặp nhiều lần và yêu cầu đúng nội dung ghi chú đã escape.
- Markdown/CSV/JSON lấy cùng một bộ case, không còn số liệu cũ ở phần highlights. Từ điển chưa cài và keyboard/DPI chưa nghiệm thu giữ BLOCKED. Token QA bị xóa sau khi process kết thúc.
- Bản build mới cũng đã chứa sửa Việt hóa radio AI của Antigravity. Screenshot và accessibility tree xác nhận có “Tạo trang chiếu”, không còn “Create slides”.

## Kết quả thực tế

| Kiểm tra | Kết quả | Bằng chứng |
|---|---|---|
| Test phone/assistant | **5/5 PASS** | `tests.log` |
| Regression cho logic runner API | **4/4 PASS**: lỗi provider không phải consent, thiếu key BLOCKED, chỉ có key chưa PASS, phải có draft thật | `qa-runner-regression.json` |
| Clippy engine/UI all-targets, `-D warnings` | PASS | `clippy.log`, exit 0 |
| Windows release | PASS, 8 phút 16 giây | `release-build.log`, exit 0 |
| HTTP trên executable mới | **100/100 PASS**, không có reset/abort; 25 lần cho mỗi body 0, 1, 4096, 65536 byte | `native-http/result.json` |
| Automation matrix trên executable mới | **20 PASS, 0 FAIL, 7 BLOCKED** | `../antigravity-day2-day3/cases.json`, `RESULT.md`, `logs/qa-runner.log` |
| Toàn bộ GUI suite, chạy tuần tự | **392 PASS, 2 FAIL, 1 ignored** | `ui-serial.log` |
| OpenSpec strict validation | PASS | `openspec validate vietslide-day2-day3 --strict` |

Hai FAIL của GUI suite vẫn là baseline font: thiếu Hangul và glyph `漢`. Không xóa, ignore hoặc hạ điều kiện test. Lượt chạy song song với build có thêm hai ca nhạy thời gian bị trượt (`a_file_that_cant_be_opened_says_why`, `a_settled_sorter_renders_nothing_more`); cả hai PASS khi chạy riêng và khi chạy toàn bộ tuần tự. Giữ cả `ui-regression.log`, `timing-recheck.log` và `ui-serial.log`, không tuyên bố lượt song song đã xanh.

7 BLOCKED: nghe âm thanh thật, presenter hai màn hình thật, từ điển tiếng Việt offline chưa cài, microphone dictation, điện thoại Wi-Fi thật, Gemini của lượt runner chưa có biến môi trường key, và keyboard/DPI đầy đủ chưa nghiệm thu. Test HTTP loopback và Ollama thật đã chạy thành công; không gộp chúng thành chứng nhận thiết bị thật hoặc Gemini thật.

Các lần gọi Gemini thật của lượt Codex trước vẫn nằm trong `../day2-day3-gemini-*`. Lượt sửa này không đưa khóa từ chat vào file hay giả lập PASS cho ca thiếu khóa.

## Chạy lại

```powershell
python D:\VietSlide\tools\qa_phone_http.py --exe D:\VietSlide\dist\VietSlide.exe --out D:\VietSlide\reports\http-retest
python D:\VietSlide\reports\antigravity-day2-day3\run_qa_day2_day3.py
```

Chỉ dùng profile QA và tài liệu giả lập. Runner tự tạo phiên riêng, không đóng cửa sổ/tài liệu người dùng. Hướng dẫn Gemini: `D:/VietSlide/run-vietslide-gemini.ps1`.
