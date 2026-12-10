# VietSlide — Giới hạn khi làm tương đương PowerPoint 2016

## Hiểu đúng “không thể copy”

Không phải text, bảng, chart, SmartArt hay animation là bất khả thi. Chúng có thể được tái triển khai nhưng cần model, renderer, UI và IO thật. Mục tiêu hành vi không cung cấp code/runtime nội bộ Microsoft. Tài liệu này phân biệt giới hạn cơ bản của baseline với việc chức năng còn chưa code; không đưa kết luận pháp lý về giấy phép của một tài nguyên cụ thể.

| Phần | Giới hạn thực tế | VietSlide có thể làm gì | Trạng thái cam kết |
|---|---|---|---|
| Code nguồn, DLL/EXE, engine render PowerPoint | Không có mã nguồn/redistribution grant trong dự án; không thể copy từ screenshot để chạy như library | Viết engine riêng dựa trên đặc tả file/hành vi | Không dùng binary Microsoft như runtime mặc định |
| Logo, icon, theme/template stock, media/font Microsoft | Screenshot không cung cấp asset nguồn hoặc quyền phân phối | Tạo asset riêng, nhận template người dùng và font được phép sử dụng | Không hứa nguyên bộ tài nguyên thương mại |
| VBA/PPTM/PPAM | File chứa macro không có nghĩa app Rust có VBA runtime và PowerPoint object model | Bảo toàn opaque macro parts, không execute; làm command scripting riêng | Không tương thích execution nguyên trạng |
| COM/VSTO/Office.js/add-ins | Phụ thuộc Office host/object model; app egui không phải host Office | Plugin API riêng; adapter Windows tùy chọn nếu người dùng có phần mềm/phụ thuộc phù hợp | Không plug-and-play toàn bộ add-ins |
| OLE/ActiveX/Excel nhúng hoặc liên kết | Cần ứng dụng server/object activation; browser không thể chạy COM desktop | Giữ payload, hiển thị preview; Excel chart data có thể đọc bằng parser riêng; native adapter được thử riêng | Không chỉnh sửa in-place mọi object trên mọi nền tảng |
| OneDrive/SharePoint/Office coauthor/IRM | Cần tài khoản, quyền, API và backend; không thể clone hạ tầng từ UI | Dịch vụ chia sẻ/CRDT riêng hoặc tích hợp qua API đã được phép | Không giả endpoint/cơ chế IRM Office |
| Smart Lookup/Translate/Designer và dịch vụ online | Tùy edition/nguồn dịch vụ; server gốc không nằm trong app | Từ điển/translation/layout service riêng, người dùng bật và cấu hình | Không hứa dùng server Microsoft miễn phí |
| Online video/codec DRM | Provider/codec/DRM và API/điều kiện có thể thay đổi | Decoder hợp lệ theo build; URL allowlist/capability check; giữ poster khi không phát | Không bảo đảm mọi codec/URL/DRM |
| Pixel-perfect và PPTX round-trip 100% | Text metrics, fonts, extension, embedded object và legacy behavior khác nhau | Subset compatibility matrix, fixtures, preserve original XML/media, báo trước khi mất dữ liệu | Không hứa mọi file giống từng pixel |
| Password/encryption/digital signatures | Có thể tự triển khai OOXML encryption; sửa nội dung thay đổi chữ ký, trust/IRM là chuyện riêng | Mã hóa theo chuẩn sau audit, báo chữ ký không còn hợp lệ khi sửa; certificate theo OS | Không giữ chữ ký cũ là hợp lệ sau khi đổi nội dung |
| Format cũ PPT/POT/PPS, EMF/WMF | Có thể đọc/ghi bằng parser riêng nhưng là dự án interop lớn, chưa có code hiện tại | Import readonly/preview, chuyển định dạng, bảo toàn nguồn và thông báo rõ | Chưa hỗ trợ không đồng nghĩa bất khả thi |
| Mac/Linux/WASM tương đương Win32 | Clipboard, filesystem, cửa sổ, printer, codec và COM khác nhau | Capability theo nền tảng; Windows 2016 là chuẩn đầu tiên, web có fallback công khai | Không gọi portable 100% cho OLE/VBA/ActiveX |
| Nút WPS PDF/AI Generate Slides/Parallel Translate trong ảnh | Add-in của bên khác, không thuộc PowerPoint 2016 gốc | Dựng tính năng tương tự độc lập nếu có yêu cầu sau | Ngoài baseline hiện tại |
| Copilot, modern 3D/Icons, tạo Morph và các tính năng đời mới | Không mặc định là tính năng Office 2016 perpetual | Giữ roadmap bổ sung riêng, kiểm chứng build với chức năng gây tranh cãi | Không dùng chúng để thay đổi chuẩn người dùng đã chọn |

## Những phần khó nhưng vẫn có thể làm

- Rich text, IME, WordArt, diagram editable, bảng gộp ô, chart/data workbook: cần các schema và engine thật; hiện mới có Text/Image/Rectangle subset.
- Motion paths, per-paragraph animation, media triggers và timeline: cần scheduler xác định và cùng runtime giữa Preview/Slideshow/Export.
- Ghi âm, ghi màn hình, dựng video, in và background removal: cần backend/thư viện, kiểm thử OS và tài nguyên; không bị cấm bởi Rust.
- Comment, compare, version history, collaboration: có thể xây riêng nhưng khả năng tương tác Office không tự xuất hiện chỉ vì cùng tên chức năng.

## Quy tắc thông báo

Báo rõ không hỗ trợ trước khi mất dữ liệu; giữ file gốc và part chưa hiểu. Cho lưu bản sao giảm tính năng chỉ khi người dùng chọn sau danh sách ảnh hưởng. Macro và embedded code không tự thực thi khi mở file. Không báo “clone 100%” nếu còn hành vi unknown/partial/unsupported.

Nguồn baseline và đối chiếu được ghi tại [checklist parity](./POWERPOINT_2016_PARITY.md). Các giới hạn kỹ thuật/khả năng tái triển khai ở đây là đánh giá thiết kế VietSlide, không phải khẳng định Microsoft cung cấp các runtime đó cho app khác.
