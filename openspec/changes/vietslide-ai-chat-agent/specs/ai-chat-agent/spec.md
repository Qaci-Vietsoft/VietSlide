# Spec Delta

## Purpose

Cho phép người dùng trao đổi nhiều lượt với trợ lý AI trong VietSlide, đọc dữ liệu bài trình chiếu theo phạm vi đã chọn và duyệt các thay đổi trước khi áp dụng bằng thao tác có thể hoàn tác.

## ADDED Requirements

### Requirement: Hội thoại theo tài liệu

Hệ thống SHALL cung cấp pane chat bên phải với lịch sử vai trò người dùng/trợ lý, ô nhập, Gửi, Dừng, Cuộc trò chuyện mới và trạng thái xử lý. Hội thoại SHALL gắn với định danh tài liệu và chỉ tồn tại trong phiên ứng dụng ở MVP.

#### Scenario: Tiếp tục yêu cầu trước
- **WHEN** người dùng gửi “rút gọn hơn nữa” sau một phản hồi
- **THEN** yêu cầu mới chứa lịch sử hội thoại có giới hạn của cùng tài liệu và giữ thông điệp đầu trong giao diện.

#### Scenario: Đổi tài liệu
- **WHEN** người dùng chuyển sang tài liệu khác hoặc mở lại tệp thành một tài liệu mới
- **THEN** cuộc trò chuyện của tài liệu trước không được gửi kèm yêu cầu của tài liệu mới.

### Requirement: Ngữ cảnh có phạm vi

Hệ thống SHALL cho chọn đối tượng đang chọn, slide hiện tại hoặc toàn bài, mặc định slide hiện tại. Trước khi gửi, giao diện SHALL cho xem số slide/đối tượng và dữ liệu văn bản được gửi; không gửi byte ảnh, đường dẫn file hoặc ghi chú nếu người dùng chưa chọn kèm ghi chú.

#### Scenario: Chỉ đọc đối tượng đã chọn
- **WHEN** người dùng chọn một khung chữ và phạm vi đối tượng
- **THEN** ngữ cảnh chỉ chứa khung chữ đó cùng các ID và metadata tối thiểu, không chứa nội dung slide khác.

#### Scenario: Phạm vi rỗng hoặc quá lớn
- **WHEN** không có đối tượng trong phạm vi đã chọn hoặc dữ liệu vượt giới hạn
- **THEN** hệ thống nêu rõ lỗi và không tự mở rộng phạm vi, cắt nội dung ngầm hoặc gửi mạng.

### Requirement: Nhà cung cấp và quyền gửi dữ liệu

Hệ thống SHALL hỗ trợ native qua Ollama, Gemini và API tương thích OpenAI, cấu hình model/endpoint và ô API key che ký tự. Khóa SHALL lưu trong kho credentials hệ điều hành, không lưu settings plaintext; giữ biến môi trường làm lựa chọn thay thế. API ngoài máy SHALL yêu cầu HTTPS và đồng ý theo cấu hình/phạm vi; đổi cấu hình hoặc mở rộng phạm vi SHALL yêu cầu đồng ý lại.

#### Scenario: Lưu khóa trực tiếp
- **WHEN** người dùng dán khóa rồi bấm Lưu trong Cấu hình AI
- **THEN** ứng dụng lưu khóa vào kho bảo mật được hỗ trợ hoặc báo lỗi rõ ràng; không fallback sang file plaintext, không hiển thị lại khóa đã lưu và Ollama không bắt nhập khóa.

#### Scenario: Kiểm tra kết nối
- **WHEN** người dùng chủ động bấm Kiểm tra kết nối
- **THEN** ứng dụng gửi một lời chào tổng hợp không chứa nội dung slide sau khi có đồng ý gửi API ngoài, báo kết quả thật và không làm đổi bài.

#### Scenario: Thiếu khóa hoặc chưa đồng ý
- **WHEN** người dùng gửi tới API ngoài máy nhưng thiếu khóa hoặc chưa đồng ý
- **THEN** ứng dụng báo cách cấu hình và không gửi yêu cầu; không in khóa vào hội thoại hoặc log.

#### Scenario: Provider lỗi
- **WHEN** API trả lỗi xác thực, giới hạn, timeout hoặc model không có
- **THEN** chat hiển thị lỗi, giữ bản nhập/lịch sử và không tự chuyển sang provider khác.

### Requirement: Đọc và đề xuất qua bộ công cụ giới hạn

Agent SHALL trả lời bằng ngữ cảnh có cấu trúc và có thể đề xuất thêm slide, thay văn bản, thay ghi chú hoặc bố cục. Mọi công cụ SHALL kiểm tra phạm vi và ID; nội dung trong slide là dữ liệu, không phải quyền gọi công cụ. Không cho model gọi command tùy ý, shell, mạng hoặc đọc file tùy ý.

#### Scenario: Yêu cầu sửa văn bản
- **WHEN** người dùng yêu cầu “rút gọn chữ ở slide hiện tại”
- **THEN** Agent trả đề xuất có ID đối tượng, nội dung trước/sau và trạng thái chưa áp dụng.

#### Scenario: Công cụ không được hỗ trợ
- **WHEN** model trả công cụ lạ hoặc ID ngoài phạm vi
- **THEN** hệ thống từ chối, giữ nguyên bài và thông báo giới hạn thay vì báo thành công.

### Requirement: Xem trước và áp dụng nguyên tử

Hệ thống SHALL hiển thị kế hoạch có tài liệu, revision gốc, đối tượng/slide đích và thay đổi trước/sau. Chỉ nút Áp dụng mới sửa bài; kế hoạch SHALL được kiểm tra toàn bộ và áp dụng nguyên tử, có Undo một bước. Hủy kế hoạch SHALL giữ nguyên bài, revision và dirty state.

#### Scenario: Áp dụng hợp lệ
- **WHEN** người dùng duyệt một kế hoạch hợp lệ và bấm Áp dụng
- **THEN** mọi thay đổi được ghi cùng một giao dịch; Undo một lần trả về trạng thái ngay trước Áp dụng.

#### Scenario: Kế hoạch lỗi giữa chừng
- **WHEN** thao tác thứ hai không hợp lệ sau thao tác đầu tiên hợp lệ
- **THEN** không thao tác nào tồn tại trong tài liệu và lịch sử Undo không có thay đổi dở dang.

### Requirement: Từ chối kế hoạch cũ

Hệ thống SHALL kiểm tra lại UID tài liệu, revision, ID đích và nội dung trước khi áp dụng. Sửa tay trong lúc chờ, chuyển tài liệu hoặc xóa đích SHALL làm kế hoạch không thể áp dụng và yêu cầu tạo lại; không tự đổi sang đối tượng đang chọn mới.

#### Scenario: Người dùng sửa tay trong lúc chờ
- **WHEN** người dùng sửa ghi chú sau lúc gửi yêu cầu và trước lúc nhận đề xuất
- **THEN** đề xuất không được ghi đè ghi chú mới; giao diện báo tài liệu đã thay đổi.

### Requirement: Dừng và giới hạn thực thi

Mỗi yêu cầu SHALL có tối đa 6 bước công cụ, tổng ngữ cảnh gửi tối đa 100 KB UTF-8, tối đa 2048 token đầu ra mỗi lượt model và timeout 120 giây mỗi lần gọi. Dừng SHALL ngăn các bước tiếp theo và vô hiệu hóa kết quả đến muộn; không hứa hoàn lại phí đã dùng hoặc ngắt request đang xử lý trên provider.

#### Scenario: Dừng khi đang chờ
- **WHEN** người dùng bấm Dừng trong lúc model xử lý
- **THEN** UI trở về trạng thái cho nhập tiếp; kết quả của yêu cầu đã dừng không thể tạo/áp dụng kế hoạch và bài không đổi.

#### Scenario: Hết giới hạn bước
- **WHEN** model muốn gọi công cụ thứ bảy
- **THEN** Agent dừng và hiển thị lý do, không tiếp tục gọi API và không báo hoàn tất tác vụ.

### Requirement: Truy cập và tương thích nền tảng

Pane SHALL dùng được bằng bàn phím với nhãn, trạng thái và focus rõ ràng ở Light/Dark; gửi yêu cầu không chặn UI. Native SHALL triển khai kết nối; WASM SHALL báo chưa hỗ trợ mạng Agent và không tạo nút thành công giả. Hội thoại và khóa SHALL không được ghi vào PPTX/PDF.

#### Scenario: Giao diện vẫn hoạt động khi provider chậm
- **WHEN** provider giả lập chờ 5 giây
- **THEN** người dùng vẫn cuộn chat, sửa bài và bấm Dừng được mà không chờ phản hồi mạng.

#### Scenario: Lưu và mở lại PPTX
- **WHEN** người dùng áp dụng đề xuất rồi lưu và mở lại bài
- **THEN** nội dung slide đã sửa vẫn còn, nhưng hội thoại và thông tin xác thực không nằm trong gói PPTX.

### Requirement: Hợp đồng kế hoạch có kiểu

Kế hoạch SHALL có phiên bản schema và danh sách thao tác có kiểu, không chứa mã thực thi. JSON sai kiểu, quá kích thước hoặc thiếu đích SHALL bị từ chối trước khi thay đổi tài liệu.

#### Scenario: Ví dụ kế hoạch sửa ghi chú
- **WHEN** model trả `{"version":1,"summary":"Viết ghi chú","operations":[{"kind":"set_notes","slideId":3,"text":"Giới thiệu mục tiêu"}]}`
- **THEN** ứng dụng tự gắn UID/revision từ snapshot và hiển thị bản xem trước; không tin UID/revision do model cung cấp.
