"""V2 report data. Current verdicts are derived from fresh execution, never from v1 prose."""
from pathlib import Path
import json

CASE_MAP={4:['F01','F02','F03','F04','F25','F27','F29'],5:['F34','E13'],6:['F32'],7:['F26','F35','E14'],8:['F05','F06','F07'],9:['F08'],10:['F09','F10','F11','E05'],11:[],12:['E09','E10','D01'],13:['F30','F31','E07','E08','D01'],14:['F12','F13','E02','E03','E04'],15:['F14','E06'],16:['F15'],17:[],18:['F36'],19:['E01','F16'],20:['F28'],21:[],22:[],23:['F17'],24:['F18'],25:['F19'],26:['F23','E11'],27:['F24'],28:['U07'],29:[],30:['P01','P02'],31:['F33'],32:[],33:[],34:['F16'],35:[],36:['F20','U02','U03','U08'],37:['F21','U08'],38:['F22','U04'],39:['F02','F20','F30','E14','D01'],40:['F10','F11'],41:['F17','F23','E12'],42:[],43:['F08','F16']}
CAVEATS={
4:'PPTX/native, ODP cơ bản, PDF và ảnh; chưa chứng nhận PPT cũ/ODP phức tạp hay tương thích toàn bộ OOXML.',
5:'Chỉ nhúng face có quyền được engine chấp nhận; không thay thế nghĩa vụ license của font.',
6:'Ca F32 kiểm việc từ chối MP4 an toàn; PASS của ca này không có nghĩa đã xuất được video.',
7:'AutoRecover/PDF notes-handout được kiểm; lịch sử phiên bản đầy đủ và máy in vật lý chưa nghiệm thu trong v2.',
8:'Các ca thêm/layout/reset/Section; không suy ra mọi biến thể chỉnh sửa master.',
9:'Gộp một slide từ file; không phải cộng tác trực tiếp.',
10:'Chưa nghiệm thu IME tiếng Việt thực, mọi kiểu đoạn/chữ và toàn bộ 134 ký tự theo checklist riêng.',
11:'Nhận giọng nói hệ điều hành/thiết bị không chạy trong đợt này.',
12:'Catalog/preview/render/QA/apply cục bộ; chưa gọi model/vision thật.',
13:'DOCX và kế hoạch tổng hợp có kiểm soát; chưa nghiệm thu sinh nội dung từ API thật.',
14:'Equation và mọi tổ hợp đối tượng chưa kiểm riêng.',
15:'Chart và TSV; kết nối ứng dụng VietCell trực tiếp chưa nghiệm thu.',
16:'Process ba nút và sửa node; chưa bao phủ toàn bộ kiểu sơ đồ.',
18:'Tạo Slide Zoom; chưa nghiệm thu tất cả click/summary/section zoom.',
19:'Link/action lưu vào OOXML và comment; chưa mở URL ngoài khi trình chiếu.',
20:'WAV chèn/đóng gói; chưa nghe loa và kiểm phát từng codec video/audio.',
21:'Screen Recording/Photo Album GA không thuộc đợt sửa được nghiệm thu lần này.',
22:'Nét bút/ink bằng thiết bị và workflow đầy đủ chưa nghiệm thu lần này.',
23:'Theme/nền lưu lại; chưa kiểm mọi variant/slide size.',
24:'Fade và cấu hình; chưa nghiệm thu thị giác mọi Morph, âm thanh và auto-advance.',
25:'Animation model/pane; chưa nghiệm thu mọi trigger/path/painter.',
26:'Start/end, skip hidden và thứ tự custom show; không bao phủ thiết bị trình chiếu.',
27:'Chụp Presenter riêng và hai màn hình vật lý là hai mức bằng chứng khác nhau.',
28:'Tab Record được kiểm truy cập; ghi thuyết minh/diễn tập đầy đủ chưa nghiệm thu.',
30:'HTTP loopback next/previous/black; chưa kiểm điện thoại vật lý cùng Wi-Fi.',
31:'Nạp từ điển và smoke spelling; không chứng nhận đầy đủ độ phủ, gợi ý và ngữ pháp tiếng Việt.',
32:'AI alt text và accessibility toàn bài chưa nghiệm thu riêng.',
33:'Dịch bằng AI thật/ngôn ngữ đầy đủ chưa nghiệm thu trong v2.',
34:'Comment đối tượng, reply, resolve; không phải cùng sửa nhiều người.',
35:'Compare GA không thuộc phạm vi kiểm chứng đợt sửa.',
36:'Các view đã chạy; chưa bao phủ toàn bộ thao tác từng chế độ.',
37:'Ba master vào đúng canvas; chưa chứng nhận mọi chỉnh sửa và in master.',
38:'Zoom không sửa nội dung; viewport lớn phụ thuộc giới hạn OS/DPI; snap chưa nghiệm thu riêng.',
39:'Notes thủ công, PDF, kế hoạch AI tổng hợp; chưa sinh notes từ provider thật.',
40:'Move/rotate/group/Undo; chưa mọi biến thể order/align/distribute.',
41:'Hidden slide/show/PDF và đổi theme được kiểm.',
42:'Markdown/Marp GA không thuộc đợt sửa.',
43:'Chỉ reuse/comment có ca trong đợt này; giao/khóa/cùng sửa slide cần nghiệm thu riêng.'}

def build_matrix(results,extra,out):
    data={r['id']:r for r in results};matrix={}
    for row,ids in CASE_MAP.items():
        actual=[data[i] for i in ids if i in data]
        if row in (17,29):status='Ngoài phạm vi';note='Theo ranh giới đã ghi trong feature matrix.'
        elif not actual:status='Chưa nghiệm thu v2';note=CAVEATS.get(row,'Không có ca thực thi riêng trong đợt này.')
        else:
            states=[r.get('report_status',r['status']) for r in actual]
            status='Còn ca không đạt' if 'FAIL' in states else 'Có giới hạn môi trường' if 'BLOCKED' in states else 'Đạt phần đã kiểm'
            note='; '.join(r['id']+': '+r.get('report_status',r['status']) for r in actual)+'. '+CAVEATS.get(row,'')
        if row==6 and data.get('F32',{}).get('status')=='PASS':status='MP4 chưa hỗ trợ'
        if row==31 and extra.get('A04',{}).get('status')=='PASS':status='Đã xác minh nạp từ điển'
        if row==5 and (out/'font-embedding.json').exists():
            e=json.loads((out/'font-embedding.json').read_text('utf8'));note+=f" Kết quả mới: {e.get('embedded',0)} face nhúng; {len(e.get('skipped',[]))} style bị bỏ qua có lý do."
        matrix[row]=(status,note,', '.join(ids) or 'Ngoài phạm vi thực thi v2')
    return matrix

def build_findings(results,extra,ui_failures,old_ui):
    data={r['id']:r for r in results};records=[]
    def add(id,title,ids,detail,boundary='',extra_id=None):
        rs=[data.get(i,{'status':'NOT_RUN'}) for i in ids]
        ok=all(r.get('report_status',r['status'])=='PASS' for r in rs)
        if extra_id:ok=ok and extra.get(extra_id,{}).get('status')=='PASS'
        status='Đã xác minh' if ok else 'Chưa đạt/đủ bằng chứng'
        observed='; '.join(i+': '+data.get(i,{}).get('report_status',data.get(i,{}).get('status','NOT_RUN')) for i in ids)
        if extra_id:observed+='; bổ sung '+extra_id+': '+extra.get(extra_id,{}).get('status','NOT_RUN')
        records.append((id,status,title,observed,detail,boundary))
    add('A01','Remote loopback HTTP',['P01','P02'],'Kiểm token sai, trang ghép đôi, next, previous, black bật/tắt và next lần nữa.','Chưa nghiệm thu điện thoại/Wi-Fi vật lý.')
    add('A02','Thu gọn/mở Ribbon thực sự',['U06'],'Kiểm cờ thu gọn, chiều cao canvas, mở lại và không làm đổi dirty; có ảnh hàng công cụ đã ẩn.')
    add('A03','Tab Ghi hình mặc định và chọn được',['U07'],'Tìm tab trong cây tiếp cận mặc định, click bằng ID và kiểm tab hiện hành là Record.')
    add('A04','Từ điển Việt từ bản phân phối',['F33'],'Xác minh available, found trỏ dist/dictionaries, kiểm checksum ba file và smoke spelling.','Không chứng nhận độ phủ/ngữ pháp toàn bộ ngôn ngữ.',extra_id='A04')
    add('A05','Cô lập Recovery và Dictionaries',['F35'],'Tạo file recovery thật và kiểm đường dẫn trong profile VietSlide; dictionary search không dùng thành phần thư mục DeckCraft.','Thực thi trên Windows; chưa chạy OS khác.',extra_id='A05')
    add('A06','Việt hóa placeholder mặc định',[],'Đối chiếu ảnh tiêu đề/phụ đề/nội dung, ảnh master và text master trong PPTX.','Đạt phạm vi placeholder; vẫn có nhãn như Preserve/Footers/Title Slide, không tuyên bố Việt hóa 100%.',extra_id='A06')
    add('A12','Notes Page sang cả ba Master',['U08'],'Lần lượt Slide/Handout/Notes Master: view về Normal, target không còn slides; lưu ảnh thực thi mới.')
    old_pass=sum(r['status']=='PASS' for r in old_ui)
    records.append(('A13','Đã xác minh' if not ui_failures and old_pass==len(old_ui) and len(old_ui)>0 else 'Chưa đạt/đủ bằng chứng','Hồi quy UI nguồn',f'{old_pass}/{len(old_ui)} tên ca lỗi v1 xuất hiện PASS trong log mới; {len(ui_failures)} ca FAILED hiện tại.','Đối chiếu từng tên ca cũ với log chạy lại; không đánh dấu đạt nếu bị xóa/đổi tên/ignore.','Giữ riêng ca soak dài ignored có sẵn.'))
    for id,case,title in [('A07','F24','Presenter và màn hình thứ hai'),('A08','U04','Viewport lớn và DPI')]:
        r=data.get(case,{});status=r.get('report_status',r.get('status','NOT_RUN'))
        records.append((id,'Giới hạn nghiệm thu' if status!='PASS' else 'Đạt ca cục bộ',title,case+': '+status,r.get('error','Ca cục bộ đạt; không suy ra kiểm thiết bị thật.'),'Không tự coi là lỗi chức năng hay chứng nhận hai màn hình/viewport vật lý lớn.'))
    records.extend([
      ('A09','Ngoài đợt sửa','Các hạng mục sản phẩm/nghiệm thu riêng','MP4: xem F32; các hạng mục GA và workflow mở rộng không được chứng nhận bằng các ca sửa v2.','Lịch sử phiên bản đầy đủ, ghi thuyết minh, giao/khóa/cùng sửa cần kế hoạch nghiệm thu riêng.','Không gộp AutoRecover thành version history hoặc safe rejection thành xuất video thành công.'),
      ('A10','Chưa nghiệm thu riêng','Provider AI thật và vision','Không gọi API trả phí hay dùng khóa nhà cung cấp trong đợt này.','AI v1/v2 dùng kế hoạch tổng hợp; kiểm engine/draft không thay nghiệm thu model/ảnh thật.','Cần provider được chọn, quyền gửi dữ liệu và bộ bài nghiệm thu riêng.'),
      ('A11','Chưa nghiệm thu riêng','Corpus, thiết bị, hiệu năng và nền tảng','Không chạy benchmark p95, corpus phức tạp hay macOS/Linux/WASM.','Loa, micro, máy in, điện thoại và hai màn hình vật lý chưa được chứng nhận.','Không suy thành hỗ trợ đầy đủ PowerPoint từ các ca synthetic.')])
    return records

def build_flows(results,extra):
    data={r['id']:r for r in results};flows=[]
    for title,steps,ids,a,b in FLOW_DEFS:
        detail='; '.join(i+': '+data.get(i,{}).get('report_status',data.get(i,{}).get('status','NOT_RUN')) for i in ids)
        if not ids:detail='A06 bổ sung: '+extra.get('A06',{}).get('status','NOT_RUN')
        detail+=' - chỉ kết luận trong phạm vi ca được nêu; giới hạn xem bảng tính năng và phần 2.'
        flows.append((title,steps,detail,a,b))
    return flows

FLOW_DEFS=[['Tạo bài mới từ mẫu', 'Tệp → Mới → Bảo vệ đồ án → sửa tiêu đề trong bài mới.', ['F01'], '00-start', '02-template'], ['Thêm slide, đổi bố cục và Section', 'Trang chủ → Trang chiếu mới → Bố cục; nhập chữ trước khi đổi layout. Section → thêm/đổi tên.', ['F05', 'F06', 'F07'], '03-layout', '04-section'], ['Lưu/mở lại và xuất file', 'Tệp → Lưu thành → PPTX hoặc ODP; mở lại. Tệp → Xuất → PDF/PNG/JPEG.', ['F02', 'F03', 'F04', 'F25', 'F26', 'F27', 'F29'], '32-file-save', '33-file-export'], ['Định dạng và chèn ảnh', 'Chèn → Ảnh → chọn ảnh; Trang chủ → Phông chữ → đậm/nghiêng. Chọn hình → xoay hoặc Ctrl+Z/Ctrl+Y.', ['F09', 'F10', 'F12', 'E02'], '05-picture-clean', '25-wordart-fit'], ['Chèn bảng và biểu đồ', 'Chèn → Bảng 2×2 → nhập ô → Bố cục bảng → thêm hàng. Chèn → Biểu đồ → sửa dữ liệu.', ['F13', 'F14'], '06-table', '07-chart'], ['Sơ đồ và dữ liệu bảng tính', 'Chèn → Sơ đồ → quy trình; sửa nút. Biểu đồ → dán dữ liệu TSV từ bảng tính.', ['F15', 'E06'], '08-diagram', '26-tsv-chart-fit'], ['Bình luận đối tượng', 'Chọn hình → Xem lại → Bình luận mới → nhập nội dung → trả lời → đánh dấu đã giải quyết.', ['F16', 'E01'], '09-comments', '24-link-action-fit'], ['Theme và chuyển cảnh', 'Thiết kế → chọn theme/nền → áp dụng toàn bài. Chuyển trang → Fade → thời lượng.', ['F17', 'F18'], '10-design', '11-transition'], ['Hoạt ảnh và trình chiếu', 'Chọn hình → Hoạt ảnh → Fade → mở ngăn hoạt ảnh. Trình chiếu → từ đầu; ẩn trang giữa rồi điều hướng.', ['F19', 'F23', 'E11'], '12-animation', '16-slide-show'], ['Notes Page và Notes Master', 'Nhập Ghi chú diễn giả ở dưới; Xem → Trang ghi chú. Xem → Notes Master để chỉnh mẫu trang in ghi chú.', ['F20', 'E14'], '13-notes-page', '14-notesMaster'], ['Slide Master và Handout Master', 'Xem → Slide Master / Handout Master. Chỉnh mẫu rồi đóng chế độ bản cái. Tệp → Xuất → handout.', ['F21', 'F26'], '14-slideMaster', '14-handoutMaster'], ['Phông chữ, nhúng font và media', 'Trang chủ → Phông chữ → thêm font TTF/OTF; Tệp → quản lý nhúng font. Chèn → Âm thanh → file local.', ['F34', 'E13', 'F28'], '34-font-dialog', '18-audio-fit'], ['Trợ lý AI và cấu hình', 'Bấm Trợ lý AI → Cấu hình AI → chọn Ollama/Gemini/OpenAI → nhập khóa trên thiết bị → lưu; chọn phạm vi trước khi gửi.', ['U01', 'F30', 'F31', 'D01'], '19-ai-chat', '20-ai-settings'], ['Kho bố cục thiết kế', 'Mở trợ lý/kho bố cục → chọn bố cục/theme → xem trước → áp dụng → Ctrl+Z.', ['E09', 'U03'], '27-layout-recipe', '22-dark'], ['Đường truy cập tab và thu gọn', 'Bấm lần lượt 9 tab; dùng Ctrl+F1 để thu gọn/mở Ribbon.', ['U05', 'U06', 'U07'], '28-tab-0', '29-collapsed'], ['Co giãn cửa sổ và ngăn AI', 'Mở AI; thay kích thước cửa sổ 1280 và 1440 điểm logic; kiểm thanh nhập, tab và canvas.', ['U04'], '23-window-1280x720', '23-window-1440x900'], ['Notes Page sang các chế độ bản cái', 'Xem → Trang ghi chú → Slide Master. Đối chiếu với mở Slide Master từ chế độ Bình thường.', ['U08'], '35-master-from-notes', '14-slideMaster'], ['Việt hóa placeholder mặc định', 'Tạo bài trống; thêm bố cục Title and Content; quan sát gợi ý tiêu đề, phụ đề và nội dung.', [], '39-vietnamese-title', '40-vietnamese-body'], ['Placeholder trang cái và tab Ghi hình', 'Xem → Slide Master → chọn master; quay lại và chọn Ghi hình.', ['U07', 'U08'], '41-vietnamese-master', '36-record-tab']]

REPOS=[('storytold/deckcraft', 'MIT OR Apache-2.0', 'Nền editor Rust đang dùng; ưu tiên theo dõi fixes/PPTX/render/command từ upstream.', 'Không phải bằng chứng VietSlide đã có mọi tính năng upstream. Không thay revision hàng loạt trong audit.'), ('storytold/craft-libs', 'MIT OR Apache-2.0', 'Ưu tiên cao cho OOXML, media/audio/video, GUI và phần dùng chung trong kiến trúc hiện tại.', 'Duy trì một revision thống nhất, kiểm hồi quy theo nhóm thay đổi.'), ('scanny/python-pptx', 'MIT', 'Tốt cho công cụ QA ngoài app: đọc package, đếm shape, tạo corpus PPTX có thể chỉnh sửa.', 'Không phải renderer hay editor desktop; không chứng nhận toàn bộ hiệu ứng.'), ('dotnet/Open-XML-SDK', 'MIT', 'Tốt cho công cụ QA .NET để validate cấu trúc/quan hệ OOXML và đọc/ghi thành phần PPTX.', 'API thấp; cần công cụ phụ ngoài Rust, không cung cấp UI giống PowerPoint hay renderer đầy đủ.'), ('gitbrent/PptxGenJS', 'MIT', 'Tạo fixture tham chiếu text/table/chart/master/notes để kiểm import/export.', 'JS/TS: dùng công cụ ngoài app, không thêm runtime JS vào lõi Rust. Không tái sử dụng asset không rõ quyền.'), ('yingkitw/ppt-rs', 'Apache-2.0', 'Ứng viên Rust cho tạo PPTX/Markdown và kiểm package; phù hợp PoC so sánh.', 'Khả năng do repo công bố; chưa tích hợp/benchmark; cần kiểm corpus và bảo toàn dữ liệu trước khi thay lõi.'), ('marp-team/marp-cli', 'MIT', 'Tham khảo trải nghiệm Markdown và xuất tài liệu; hữu ích cho hạng mục GA Markdown.', 'PPTX mặc định thiên về ảnh; editable PPTX còn experimental và có phụ thuộc riêng. Không dùng để hứa mọi shape chỉnh được.')]
