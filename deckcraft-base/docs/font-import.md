# Thêm phông chữ vào VietSlide

Trong hộp thoại **Phông chữ**, chọn **Thêm phông chữ…**, rồi chọn một hoặc nhiều
file `.ttf` / `.otf`. Với font tải dưới dạng ZIP, giải nén trước khi chọn.
Font được đưa vào danh sách dùng chung của VietSlide; tên họ font vừa nhập được
chọn trong hộp thoại. Nhấn **Đồng ý** để áp dụng cho chữ đang chọn.

Font được lưu trong `%LOCALAPPDATA%/VietSlide/Fonts` trên Windows và tự nạp khi
mở lại ứng dụng. Không cài font vào Windows và không sửa file font gốc. Việc thêm
font không phải chỉnh sửa tài liệu: hủy hộp thoại giữ nguyên định dạng chữ, nhưng
font đã thêm vẫn nằm trong thư viện ứng dụng.

Giới hạn: 20 MB mỗi file; thư viện tối đa 128 file / 128 MB. Chưa nhập trực tiếp
ZIP, WOFF/WOFF2 hoặc TTC. File lỗi bị từ chối. Nếu một kiểu font đã có trong bộ
nạp, VietSlide giữ kiểu đang dùng và thông báo font đã có sẵn; không thay thế nóng.

Automation dùng `font.import {"path":"D:/fonts/MyFont.ttf"}`; kết quả chứa
`family`, `addedFaces`, `path`, `persistent`. Lệnh tuân thủ cả read root cho file
được chọn và read/write root cho thư viện font khi chạy dưới chế độ giới hạn.

Đây là chức năng thêm font cho ứng dụng. Đóng gói font vào tài liệu là chức năng
riêng (`font.embed`) và vẫn kiểm tra quyền nhúng của font.
