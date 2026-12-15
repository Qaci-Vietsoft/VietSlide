# Spec Delta

## Purpose

Cho Agent thiết kế nội dung và hình thức slide bằng công cụ có phạm vi, kiểm tra bản nháp và đưa người dùng duyệt trước khi thay đổi bài đang mở.

## ADDED Requirements

### Requirement: Công bố khả năng và giữ tương thích

Hệ thống SHALL công bố khả năng đọc/sửa/render/vision thực có. Plan v1 đang có SHALL tiếp tục được xử lý theo hợp đồng cũ; schema thiết kế mới chỉ được dùng khi ứng dụng công bố hỗ trợ. Dữ liệu/công cụ không nhận diện SHALL bị từ chối.

#### Scenario: Model cũ gửi plan v1
- **WHEN** provider trả plan v1 với bốn thao tác đang hỗ trợ
- **THEN** preview/apply cũ vẫn hoạt động; không yêu cầu model sinh thêm trường thiết kế mới.

#### Scenario: Model đoán một công cụ
- **WHEN** model gửi thao tác chưa hỗ trợ hoặc version không biết
- **THEN** tài liệu không đổi và Agent báo giới hạn, không tự thực thi tên command hoặc shell mà model gửi.

### Requirement: Ngữ cảnh thiết kế đúng phạm vi

Khi được bật, context thiết kế SHALL gồm tỷ lệ trang, hình học/định dạng hiệu lực, vai trò đối tượng, lock state, catalog và asset được phép trong phạm vi đã chọn. Không tự lấy thêm slide, ghi chú, file path hoặc tài sản ngoài phạm vi.

#### Scenario: Chọn một nhóm đối tượng
- **WHEN** người dùng chọn nhóm xoay và yêu cầu căn lại
- **THEN** dữ liệu thiết kế thể hiện đúng quan hệ cha/con và transform hiệu lực của nhóm được phép; không đưa ghi chú hoặc đối tượng ngoài phạm vi vào request.

### Requirement: Kế hoạch thiết kế có kiểu và giới hạn

Agent SHALL đề xuất thay đổi thông qua các trường/giá trị đã công bố cho bố cục, theme, chữ, hình học và asset. ID, số hữu hạn, slot bắt buộc và lock state SHALL được kiểm tra trước preview; cả kế hoạch không hợp lệ SHALL bị từ chối nguyên tử.

#### Scenario: Thử sửa đối tượng khóa
- **WHEN** một thao tác hợp lệ đi cùng thao tác đổi vị trí đối tượng khóa hoặc tham số NaN
- **THEN** preview báo lỗi cụ thể và không có thay đổi dở dang trong tài liệu/lịch sử.

### Requirement: Render và kiểm tra bản nháp biệt lập

Hệ thống SHALL dựng plan lên bản sao và render các slide bị tác động bằng pipeline cục bộ, không commit bản gốc. Kiểm tra SHALL nêu vị trí tràn chữ, ngoài canvas, font thiếu và các ứng viên đè nhau; overlay có chủ đích không mặc nhiên là lỗi.

#### Scenario: Kiểm tra phát hiện tràn chữ
- **WHEN** bản nháp có đoạn tiếng Việt dài vượt hộp chữ
- **THEN** preview chỉ ra slide/đối tượng và lỗi quan sát được; model không được báo “đã kiểm tra đẹp” chỉ từ JSON hợp lệ.

### Requirement: Quyền gửi ảnh và lựa chọn model

Chỉ model có hỗ trợ hình ảnh và quyền gửi dữ liệu tương ứng mới SHALL nhận ảnh render. Ảnh SHALL chỉ chứa phạm vi đã duyệt; lựa chọn đối tượng không được làm lộ toàn slide. Model text-only SHALL dùng kiểm tra cục bộ và báo chưa kiểm tra thẩm mỹ bằng ảnh.

#### Scenario: Chưa đồng ý gửi ảnh
- **WHEN** người dùng đã đồng ý gửi chữ nhưng chưa cho gửi ảnh
- **THEN** hệ thống không gửi ảnh lên API và không tự mở rộng đồng ý cũ; vẫn có thể đưa đề xuất chữ/layout cùng kiểm tra cục bộ.

#### Scenario: Vision không được hỗ trợ trên model đang chọn
- **WHEN** yêu cầu có bước nhìn ảnh nhưng adapter/model chưa công bố hỗ trợ
- **THEN** không đổi provider/model âm thầm và không báo đã xem ảnh; người dùng thấy giới hạn thật.

### Requirement: Giới hạn vòng sửa và chi phí

Agent SHALL có giới hạn số lần gọi, ảnh, kích thước request và token công bố trước khi chạy. Mặc định đề xuất tối đa một lần sinh và hai lượt sửa; hết ngân sách SHALL dừng, giữ draft và báo việc chưa đạt, không tự tăng token hoặc trả phí lại.

#### Scenario: Sửa hai lượt vẫn còn lỗi
- **WHEN** bản nháp vẫn tràn chữ sau hai lượt sửa
- **THEN** Agent dừng với lỗi còn lại và lựa chọn sửa thủ công/đổi bố cục; không báo hoàn tất và không gọi tiếp ngầm.

### Requirement: Duyệt và áp dụng một bước

Preview SHALL thể hiện trước/sau và liệt kê thay đổi nội dung, hình thức, phạm vi/theme bị ảnh hưởng cùng lỗi chưa xử lý. Chỉ Apply mới commit kế hoạch còn đúng UID/revision; Cancel giữ nguyên tài liệu, revision và dirty state. Undo/Redo SHALL đi theo toàn bộ kế hoạch.

#### Scenario: Sửa tay khi Agent đang làm
- **WHEN** người dùng sửa nội dung hoặc asset sau snapshot
- **THEN** draft cũ không ghi đè bài mới và yêu cầu tạo lại; không tự dùng target đang chọn mới.

#### Scenario: Đổi theme tác động nhiều trang
- **WHEN** người dùng chỉ duyệt một slide nhưng theme/master đang dùng chung
- **THEN** preview không làm thay đổi các slide ngoài phạm vi; dùng override hoặc theme riêng, hoặc yêu cầu phạm vi phù hợp trước khi đề xuất.

### Requirement: Nội dung nguyên bản và khả năng đọc

Hệ thống SHALL giữ nguyên số liệu, nguồn và yêu cầu nguyên văn. Nếu nội dung không vừa, Agent SHALL đề nghị tách trang/layout khác thay vì cắt nội dung hoặc giảm cỡ chữ tùy tiện. Thay số liệu hay ý nghĩa SHALL được nêu rõ trong preview.

#### Scenario: Đoạn nguyên văn quá dài
- **WHEN** người dùng yêu cầu giữ nguyên nội dung dài
- **THEN** Agent đưa phương án chứa đủ nội dung hoặc báo không đủ khả năng; không âm thầm rút gọn để đạt kiểm tra.

### Requirement: Nghiệm thu đầu ra và nền tảng

Bộ nghiệm thu SHALL có ba bài tiếng Việt 5–10 slide theo mục đích khác nhau; không có lỗi nghiêm trọng đã xác nhận về tràn/mất nội dung, tài sản hoặc quyền riêng tư. Native SHALL có luồng thiết kế theo khả năng adapter; WASM SHALL giữ catalog/render cục bộ và báo mạng Agent chưa hỗ trợ khi chưa có adapter.

#### Scenario: Người dùng nghiệm thu một bài
- **WHEN** bài đã qua kiểm tra hình học và lưu/mở lại PPTX
- **THEN** người dùng xem contact sheet và slide đầy đủ để đánh giá phân cấp, khoảng trắng, tính đồng nhất, khả năng đọc; nếu chưa ưng phong cách thì kết quả không được coi là hoàn thành chỉ vì test tự động qua.
