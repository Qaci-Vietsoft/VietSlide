# Spec Delta

## Purpose

Xác định khả năng trình chiếu và phát media thực tế theo nền tảng trước khi cam kết các định dạng và chức năng đa cửa sổ trong sản phẩm.

## ADDED Requirements

### Requirement: Đồng bộ hai màn hình thử nghiệm
Hệ thống SHALL cho thử hai cửa sổ Native cùng phiên và hai cửa sổ web cùng bài; chuyển slide giữ trạng thái nhất quán, mục tiêu trễ <=33ms Native và <=100ms WASM khi các cửa sổ hoạt động.

#### Scenario: Chuyển slide thử nghiệm
- **WHEN** chuyển giữa hai slide fixture trên hai cửa sổ đang hoạt động
- **THEN** cả hai hiện cùng slide và báo độ trễ từ thao tác đến frame cập nhật, kèm phiên bản OS/browser và số lượt đo.

#### Scenario: Web chặn cửa sổ phụ
- **WHEN** trình duyệt từ chối mở cửa sổ Presenter
- **THEN** hệ thống hiện chế độ điều khiển trong cửa sổ hiện tại và thông báo không có màn hình Presenter riêng; không báo mở thành công giả.

### Requirement: Công bố codec theo kết quả thử
Hệ thống SHALL kiểm tra tổ hợp container/video/audio thực tế; chỉ định dạng đã phát, seek và loop đoạn thành công mới được ghi hỗ trợ cho nền tảng đã chạy.

#### Scenario: Container có codec không hỗ trợ
- **WHEN** mở file mang đuôi được nhận diện nhưng codec bên trong chưa có decoder
- **THEN** báo không hỗ trợ codec, không crash và không coi container là đủ chứng minh khả năng phát.

### Requirement: Thử vòng đời media
Hệ thống SHALL kiểm chứng play/pause/seek/volume, loop đoạn và dừng media khi thoát; đồng bộ hình tiếng có sai lệch timestamp tuyệt đối mục tiêu <=80ms trên clip fixture.

#### Scenario: Thoát khi đang phát
- **WHEN** người dùng kết thúc phiên thử trong lúc clip có tiếng đang chạy
- **THEN** không còn âm thanh, playback và tài nguyên tác vụ được dừng; báo số đo sync và giới hạn nếu không đạt.

### Requirement: Bằng chứng gate trung thực
Hệ thống MUST phân biệt đạt, không đạt và chưa kiểm chứng theo từng OS/browser/backend; chưa chạy một nền tảng không được coi là gate đã hoàn tất.

#### Scenario: Thiếu máy mục tiêu
- **WHEN** chỉ có Windows để chạy còn macOS/Linux chưa chạy
- **THEN** lưu kết quả Windows và danh sách kiểm tra còn thiếu, cho tiếp tục thử nghiệm Windows nhưng không công bố đủ hỗ trợ đa nền tảng.

Ví dụ bản ghi: `{"os":"Windows","container":"webm","video":"av1","audio":"opus","result":"unverified"}`. Tất cả backend ban đầu chưa kiểm chứng.
