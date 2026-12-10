# Tái sử dụng Ribbon DeckCraft — kiểm tra 2026-12-08

## Yêu cầu
Người dùng ưu tiên tiết kiệm thời gian bằng cách lấy nguyên thanh công cụ thay vì tự dựng từng nút. Người dùng đã chọn dùng DeckCraft làm nền. Các phương án bên dưới ghi lại đánh giá trước quyết định; tiến độ thực thi hiện ở DECKBASE_MIGRATION.md. Mã PoC cũ vẫn được giữ.

## Bằng chứng từ source
- Reference: D:/VietSlide-reference-deckcraft, revision đang theo dõi 27dd4570b7e34c4479d46fe5371df72c17aa83a7.
- crates/ui-egui/src/ribbon.rs::show nhận `&mut SlideApp`, dùng craft::menu::Ribbon, RibbonLook/RibbonRow, BodyCx, command registry; gọi các module từng tab.
- crates/ui-egui/src/ribbon/home.rs dùng session, selected shapes, state formatting, color dialogs, galleries, font manager và app.run; không có interface độc lập nhận một danh sách callback đơn giản.
- crates/ui-egui/Cargo.toml phụ thuộc craft với nhiều feature cùng deckcraft model/engine/render/fonts/text/anim/media. Không thể copy riêng ribbon.rs và coi mọi nút dùng được.
- DeckCraft pin egui/eframe 0.37 cùng fork egui 07c20531f89717e461c0f387dd1f9649553f9321 và craft-libs 82ae5969349f2f70175011e01983eea32e4ae905. VietSlide hiện dùng egui/eframe 0.38, wgpu 30. Hai loại egui::Ui không thể đưa trực tiếp qua lại chỉ bằng thêm dependency.

## Phương án A: DeckCraft làm nền
Tạo checkout/fork riêng cho VietSlide, giữ core hiện tại nguyên trạng để tham chiếu. Trước hết build upstream nguyên bản với dependencies pinned, kiểm tra Ribbon và luồng file/slide/text thực tế. Sau đó thêm thương hiệu VietSlide trong code sở hữu, giữ license/attribution và loại hoặc cấu hình lại các liên kết dịch vụ/update/automation theo phạm vi sản phẩm. Không xóa attribution bản quyền. Rà lại toàn bộ chức năng upstream, không mặc định có nút là đã hoạt động.

Ưu điểm: tái sử dụng đồng bộ UI và command/model gốc, giảm việc viết adapter giữa hai mô hình. Đổi lại: đây là thay nền ứng dụng, không phải chỉ thay UI. Không tự coi các test và bảo toàn OOXML của VietSlide là bằng chứng cho upstream. Cần kiểm tra tính năng và định dạng lại.

## Phương án B: Giữ lõi VietSlide
Tách framework Ribbon/widget/icon tương ứng sang module có ranh giới rõ; chọn chiến lược phiên bản egui nhất quán trước khi tích hợp. Tạo interface state/action của VietSlide, ánh xạ lệnh từng nhóm, vô hiệu hóa chức năng thiếu thật sự. Kiểm tra UI, command, Undo, roundtrip cho từng adapter. Có thể tái sử dụng nhiều source thay vì vẽ tay, nhưng chưa có bằng chứng đường này nhanh hơn A hay nhanh hơn mọi phần port thủ công.

## Quyết định của người dùng

Người dùng đã chọn **Dùng DeckCraft làm nền cho VietSlide**. Từ đây triển khai phương án A, không tiếp tục dựng lẻ Ribbon cũ. Checkout riêng: `deckcraft-base/`. Các crate VietSlide cũ được giữ lại, không bị xóa.

## Trạng thái kiểm tra ban đầu (trước quyết định)
Đã xác minh phụ thuộc trong source; chưa thực hiện PoC build tích hợp Ribbon vào egui 0.38, chưa thay frontend production, chưa quyết định migration. Không hứa copy nguyên thư mục là chạy và không đưa ước lượng thời gian chưa đo.
