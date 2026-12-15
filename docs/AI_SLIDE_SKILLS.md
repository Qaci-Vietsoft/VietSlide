# Skill hỗ trợ slide cho VietSlide

Đặt tại `D:/VietSlide/.agents/skills/`, cùng thư mục skill dự án đã có. Codex dùng các skill mới từ lượt tiếp theo. Với Antigravity/Claude, đưa đường dẫn SKILL.md vào yêu cầu nếu công cụ đó không tự khám phá thư mục này.

## Đã cài

| Skill | Vai trò |
|---|---|
| [pptx](../.agents/skills/pptx/SKILL.md) | Đọc/tạo/sửa PPTX bằng quy trình công cụ bên ngoài |
| [slide-visual-director](../.agents/skills/slide-visual-director/SKILL.md) | Định hướng ảnh và bố cục ảnh minh họa |
| [presentation-qa](../.agents/skills/presentation-qa/SKILL.md) | Kiểm tra slide đã render: tràn chữ, đè nhau, font, nội dung và nguồn |
| [ppt-template-creator](../.agents/skills/ppt-template-creator/SKILL.md) | Tạo skill tái sử dụng từ file template người dùng |
| [slides](../.agents/skills/slides/SKILL.md) | Tham khảo quy trình JSON → PPTX có thể chỉnh sửa |
| [vietslide-slide-design](../.agents/skills/vietslide-slide-design/SKILL.md) | Hướng dẫn riêng, ánh xạ vào engine Rust và phân biệt công cụ coding agent/chat trong app |

Nguồn, revision cố định, hash nội dung, kích thước và giấy phép được ghi tại [ai-slide-skills.json](ai-slide-skills.json). Đã giữ giấy phép đi kèm hoặc bổ sung giấy phép upstream. Các helper Node/Python và gói phụ thuộc chưa được chạy/cài. Skill là hướng dẫn và mã hỗ trợ; không thay thế model hoặc API key.

## Dùng với coding agent

```text
Dùng $vietslide-slide-design tại D:/VietSlide/.agents/skills/vietslide-slide-design/SKILL.md.
Đọc bài đang mở bằng công cụ VietSlide hiện có. Đề xuất rút gọn nội dung,
chọn layout phù hợp và thêm ghi chú trong phạm vi cho phép.
Giữ đối tượng chỉnh sửa được. Preview trước Apply, giữ Undo.
Nếu có công cụ render thì render và kiểm tra; nếu không, nói rõ chưa kiểm tra hình thức.
```

Để tạo template tái sử dụng, cung cấp PPTX/POTX của bạn và gọi `ppt-template-creator`. Để làm file PPTX độc lập ngoài ứng dụng, dùng `pptx` hoặc `slides` với môi trường phụ thuộc của chúng. Không đưa các script JavaScript này vào runtime Rust chỉ để sử dụng hướng dẫn thiết kế.

## Đã nối vào chat trong ứng dụng

`deckcraft-base/crates/engine/src/cmd/ai_chat/transport.rs` ghép chính sách gọn từ `slide_design.md` vào system prompt. Không nạp toàn bộ 5 skill vào từng API request. Đã build bản [VietSlide-AI-Skills.exe](../dist/VietSlide-AI-Skills.exe) có chính sách mới; bản xem trước UI cũ được giữ nguyên.

Các thao tác vẫn chỉ là `set_text`, `set_notes`, `set_layout`, `add_slide`. Luồng giữ nguyên: snapshot → đề xuất → Preview → người dùng Apply → thay đổi có Undo. Không thêm quyền shell/web, mở rộng phạm vi đọc hay tự gửi API.

## Kiểm tra với model thật sau khi cấu hình

1. “Rút gọn trang hiện tại và giữ nguyên số liệu”: đề xuất sửa chữ, chưa tự áp dụng.
2. “Tạo 3 slide kết luận theo layout có sẵn”: dùng ID layout trong snapshot và phạm vi cho phép.
3. “Giữ nguyên câu này, chỉ dịch sang tiếng Anh”: không tự rút ngắn theo quy tắc thiết kế.
4. “Đổi font, thêm ảnh và kiểm tra hình thức”: giải thích các phần chat chưa có công cụ; không báo đã đổi/render.

Kiểm tra bằng model thật mới đánh giá được chất lượng slide. Test bằng API giả lập chỉ xác nhận giao thức, giới hạn và hành vi áp dụng, không chứng minh slide đẹp hơn.
