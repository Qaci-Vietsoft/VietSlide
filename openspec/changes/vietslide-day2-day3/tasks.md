# Tasks

- [x] Rà các chức năng nền của ngày 2 và sơ đồ/Zoom/rehearsal của ngày 3.
- [x] Kết nối Ollama và API tương thích OpenAI, bản nháp được duyệt và áp dụng qua engine.
- [x] Thêm trích chữ DOCX/TXT/MD và bước duyệt trước khi gửi AI.
- [x] Thêm các tác vụ AI: dàn ý, ghi chú, dịch, sửa chính tả, bố cục, mô tả đối tượng; ảnh slide là tùy chọn cần vision model.
- [x] Thêm kiểm tra quyền nhúng font và báo cáo font bị bỏ qua.
- [x] Thêm trang điều khiển điện thoại LAN, QR và thu hồi phiên.
- [x] Thêm hướng dẫn dùng nhập giọng nói hệ điều hành, ghi rõ giới hạn.
- [x] Sửa binding dịch nhóm Ribbon và bổ sung nhãn tiếng Việt.
- [x] Chạy và ghi kết quả fmt/clippy/unit/regression/layering/WASM/release build; báo cáo ghi rõ 1.195 PASS và hai lỗi font baseline, không tuyên bố toàn bộ xanh.
- [x] Test Gemini thật qua engine (notes + năm tác vụ), Apply/Undo/PPTX và native GUI release với screenshot/accessibility tree.
- [x] Test font embedding qua file PPTX với fixture CC0, gồm từ chối preview-only và nhúng editable.
- [x] Việt hóa radio tác vụ AI; đã build lại và xác nhận screenshot/accessibility tree trên executable mới.
- [ ] Nghiệm thu generation Ollama thật, font trên máy không cài font, mic, hai màn hình và điện thoại thật; Gemini thật đã có kết quả riêng ở trên.
- [ ] Antigravity chạy automation GUI theo prompt và ma trận ca kiểm thử, ghi bằng chứng cho từng chức năng.

## Follow-up sau review HTTP và QA

- [x] Đọc đủ body trước dispatch, giới hạn framing/dung lượng/deadline và đóng TCP có kiểm soát.
- [x] Regression cho body phân mảnh 0/1/4096/65536 byte và request sai không được enqueue; 5 test phone/assistant PASS.
- [x] Sửa provider/key_env và điều kiện PASS của ca API; bốn ca regression cho runner PASS, thiếu key vẫn BLOCKED.
- [x] Sinh báo cáo từ cases.json/CSV cùng lượt, không ghi PASS cho từ điển/DPI chưa nghiệm thu; thu hồi token sau QA.
- [x] Build lại executable, HTTP 100/100 PASS; automation 20 PASS/0 FAIL/7 BLOCKED, giữ nguyên các giới hạn chưa nghiệm thu.
