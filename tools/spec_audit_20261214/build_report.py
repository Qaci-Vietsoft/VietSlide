"""Build the submission PDF and traceability artifacts from actual audit evidence."""
from client import ROOT, OUT, BASELINE_OUT, write
from report_data import build_matrix,build_findings,build_flows,REPOS
import json,re,csv,hashlib,subprocess,platform,html
from pathlib import Path
from collections import Counter
from PIL import Image as PILImage
from reportlab.pdfgen import canvas
from reportlab.platypus import SimpleDocTemplate,Paragraph,Spacer,Table,TableStyle,PageBreak,Image,KeepTogether,CondPageBreak
from reportlab.lib import colors
from reportlab.lib.styles import ParagraphStyle
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.lib.pagesizes import A4,landscape
pdfmetrics.registerFont(TTFont('ArialVN','C:/Windows/Fonts/arial.ttf'))
pdfmetrics.registerFont(TTFont('ArialVN-B','C:/Windows/Fonts/arialbd.ttf'))
pdfmetrics.registerFontFamily('ArialVN',normal='ArialVN',bold='ArialVN-B',italic='ArialVN',boldItalic='ArialVN-B')
FONT='ArialVN';BLUE=colors.HexColor('#245EF5');INK=colors.HexColor('#172238');MUTED=colors.HexColor('#526179');BG=colors.HexColor('#F1F4FA')
W,H=landscape(A4);M=34;CW=W-2*M
styles={
 'title':ParagraphStyle('title',fontName=FONT+'-B',fontSize=31,leading=39,textColor=INK,spaceAfter=18),
 'h1':ParagraphStyle('h1',fontName=FONT+'-B',fontSize=19,leading=25,textColor=INK,spaceAfter=10),
 'h2':ParagraphStyle('h2',fontName=FONT+'-B',fontSize=12,leading=17,textColor=INK,spaceBefore=8,spaceAfter=6),
 'body':ParagraphStyle('body',fontName=FONT,fontSize=10,leading=15,textColor=INK,spaceAfter=6),
 'small':ParagraphStyle('small',fontName=FONT,fontSize=8.1,leading=11.5,textColor=MUTED,spaceAfter=4,wordWrap='CJK'),
 'cell':ParagraphStyle('cell',fontName=FONT,fontSize=8.2,leading=11.3,textColor=INK,wordWrap='CJK'),
 'head':ParagraphStyle('head',fontName=FONT+'-B',fontSize=8.2,leading=11.5,textColor=colors.white),
 'caption':ParagraphStyle('caption',fontName=FONT,fontSize=8.5,leading=12,textColor=MUTED,spaceAfter=5),
}
def P(s,kind='body'):return Paragraph(html.escape(str(s)).replace('\n','<br/>'),styles[kind])
story=[]
def para(s,kind='body'):story.append(P(s,kind))
def section(title):
    if story:story.append(PageBreak())
    para(title,'h1')
def table(headers,rows,widths=None):
    data=[[P(x,'head') for x in headers]]+[[P(x,'cell') for x in row] for row in rows]
    t=Table(data,colWidths=widths or [CW/len(headers)]*len(headers),repeatRows=1,hAlign='LEFT')
    t.setStyle(TableStyle([('BACKGROUND',(0,0),(-1,0),INK),('VALIGN',(0,0),(-1,-1),'TOP'),('LEFTPADDING',(0,0),(-1,-1),7),('RIGHTPADDING',(0,0),(-1,-1),7),('TOPPADDING',(0,0),(-1,-1),6),('BOTTOMPADDING',(0,0),(-1,-1),6),('ROWBACKGROUNDS',(0,1),(-1,-1),[colors.white,BG]),('LINEBELOW',(0,0),(-1,0),.6,INK),('LINEBELOW',(0,1),(-1,-1),.25,colors.HexColor('#DCE2ED'))]))
    story.append(t)
def pic(path,maxw,maxh):
    im=PILImage.open(path);scale=min(maxw/im.width,maxh/im.height)
    return Image(str(path),width=im.width*scale,height=im.height*scale)
def test_label(r):return {'PASS':'Đạt','FAIL':'Không đạt','BLOCKED':'Chưa kết luận'}[r['report_status']]
results=json.loads((OUT/'test-results.json').read_text('utf8'))
for r in results:
    r['report_status']='BLOCKED' if r['status']=='FAIL' and r['id'] in ('F24','U04') else r['status']
write('test-results.json',results)
counts=Counter({'PASS':0,'FAIL':0,'BLOCKED':0});counts.update(r['report_status'] for r in results)
env=json.loads((OUT/'environment.json').read_text('utf8'))
registry=json.loads((OUT/'commands.json').read_text('utf8'))
meta_repos=json.loads((OUT/'repositories.json').read_text('utf8'))
def suite(name):
    p=OUT/name
    if not p.exists():return 'Chưa chạy'
    matches=re.findall(r'test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;.*?finished in ([^\n]+)',p.read_text('utf8',errors='replace'))
    return ('; '.join(matches[-1][1:4])+' (đạt; lỗi; bỏ qua), '+matches[-1][4]) if matches else 'Đang chạy hoặc không hoàn tất; xem log'
engine=suite('cargo-engine-tests.log');ui=suite('cargo-ui-tests.log')
ui_log=(OUT/'cargo-ui-tests.log').read_text('utf8',errors='replace') if (OUT/'cargo-ui-tests.log').exists() else ''
ui_failed_names=re.findall(r'^test (\S+) \.\.\. FAILED\s*$',ui_log,re.M)
failure_blocks={m.group(1):m.group(2) for m in re.finditer(r'^---- (.+?) stdout ----\s*\n(.*?)(?=^---- |^failures:|\Z)',ui_log,re.M|re.S)}
ui_failures=[]
for name in ui_failed_names:
    body=failure_blocks.get(name,'');loc=re.search(r'panicked at ([^\n]+)',body)
    location=loc.group(1).rstrip(':') if loc else 'Xem cargo-ui-tests.log'
    tail=body[loc.end():].strip() if loc else body.strip()
    diagnostic=tail.split('note: run with',1)[0].split('stack backtrace:',1)[0]
    reason=(' '.join(line.strip() for line in diagnostic.splitlines()[:10]) if diagnostic else 'Chưa có phần chẩn đoán đầy đủ trong log')[:650]
    reason=re.sub(r'AIza[0-9A-Za-z_-]{30,}|sk-[A-Za-z0-9]{24,}','[REDACTED]',reason)
    ui_failures.append({'name':name,'location':location,'reason':reason})
write('source-ui-failures.json',ui_failures)
supplement=json.loads((OUT/'supplemental-checks.json').read_text('utf8'))
old_ui_names=json.loads((BASELINE_OUT/'source-ui-failures.json').read_text('utf8'))
current_ui_status={name:('PASS' if status=='ok' else 'FAIL' if status=='FAILED' else 'IGNORED') for name,status in re.findall(r'^test (\S+) \.\.\. (ok|FAILED|ignored)[^\n]*$',ui_log,re.M)}
old_ui_comparison=[{'name':r['name'],'before':'FAIL','status':current_ui_status.get(r['name'],'NOT_RUN')} for r in old_ui_names]
write('old-ui-regression-comparison.json',old_ui_comparison)
MATRIX=build_matrix(results,supplement,OUT)
FINDINGS=build_findings(results,supplement,ui_failures,old_ui_comparison)
FLOWS=build_flows(results,supplement)
old_results=json.loads((BASELINE_OUT/'test-results.json').read_text('utf8'))
old_counts=Counter(r.get('report_status',r['status']) for r in old_results)
def suite_counts(directory,name):
    text=(directory/name).read_text('utf8',errors='replace')
    matches=re.findall(r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;',text)
    if not matches:raise ValueError('No completed suite result: '+str(directory/name))
    p,f,i=map(int,matches[-1]);return {'pass':p,'fail':f,'ignored':i,'executed':p+f}
suite_comparison={n:{'before':suite_counts(BASELINE_OUT,filename),'after':suite_counts(OUT,filename)} for n,filename in [('Engine','cargo-engine-tests.log'),('UI','cargo-ui-tests.log')]}
write('before-after.json',{'sameAuditCaseIds':{r['id'] for r in old_results}=={r['id'] for r in results},'audit':{'before':dict(old_counts),'after':dict(counts)},'sourceSuites':suite_comparison,'oldUiRegression':old_ui_comparison})

# Read every in-scope normative spec, retain the original text and line references.
requirements=[];specfiles=[]
for f in sorted((ROOT/'openspec/changes').rglob('spec.md')):
    if 'archive' in f.parts or 'phase-0-editor-foundation' in f.parts:continue
    text=f.read_text('utf8');specfiles.append(str(f.relative_to(ROOT)).replace('\\','/'))
    matches=list(re.finditer(r'^### Requirement:\s*(.+)$',text,re.M))
    for j,m in enumerate(matches):
        body=text[m.end():matches[j+1].start() if j+1<len(matches) else len(text)].strip()
        title=m.group(1).strip();line=text[:m.start()].count('\n')+1
        code=re.match(r'(VS-[A-Z]+-\d+)',title)
        group=f.parent.name
        bytopic={
         'vietslide-workspace':['F01','F04','F22','U02','U04','U05','U06','U07'],
         'vietslide-slide-design':['F05','F06','F07','F17','F21','U08'],
         'vietslide-slide-content':['F09','F10','F11','F12','F13','F14','E02','E03','E05'],
         'vietslide-file-io':['F02','F03','F04','F25','F26','F27','F29','F35','E12','E14'],
         'vietslide-effects':['F18','F19'], 'vietslide-media':['F28'],
         'vietslide-presentation':['F20','F23','F24','E11'],
         'vietslide-platform':['F35','F33'],
         'assistant-and-presentation':['F30','F31','F32','F34','E07','E08','P01','P02'],
         'ai-chat-agent':['F30','F31','E08','U01'],
         'ai-slide-design':['E09','E10','D01'], 'slide-layout-catalog':['E09'],
         'ribbon-workspace':['F01','F04','U02','U04','U05','U06','U07'],
         'text-formatting':['F09','E03','E05'], 'visual-authoring':['F10','F11','F13','F14','F15'],
         'slide-design':['F05','F06','F07','F17','F21'],
         'presentation-effects':['F18','F19','F23','E11'],
         'media-production':['F28','F32'], 'review-and-print':['F16','F25','F26','F33','E14'],
         'compatibility-reporting':['F02','F27'], 'vietslide-feature-matrix':[],
        }
        related=bytopic.get(group,[])
        status='Đối chiếu một phần';note='Các ca liên quan chỉ xác minh một số scenario; chưa nghiệm thu toàn bộ yêu cầu.'
        if any(x in title for x in ['hiệu năng','Hiệu năng','VS-PLAT-04','Khả năng theo nền tảng','Nghiệm thu đầu ra']):
            status='Chưa nghiệm thu';note='Chưa có benchmark/thiết bị hoặc bộ bài nghiệm thu riêng như yêu cầu.'
        if 'VS-PLAT-02' in title:
            ok=supplement.get('A05',{}).get('status')=='PASS';status='Đã kiểm nhóm sửa liên quan' if ok else 'Chưa đạt/đủ bằng chứng';note='A05: '+supplement.get('A05',{}).get('status','NOT_RUN')+'. Đường dữ liệu có bằng chứng mới; chưa suy ra toàn bộ scenario/nền tảng.'
        if 'VS-UI-02' in title or 'Ribbon theo ngữ cảnh'==title:
            ok=all(r['status']=='PASS' for r in results if r['id'] in ('U06','U07'));status='Đã kiểm nhóm sửa liên quan' if ok else 'Chưa đạt/đủ bằng chứng';note='Xem kết quả mới U06/U07 và ảnh; không kế thừa kết luận lỗi Ribbon/Record của v1.'
        if 'Phone' in title or 'phone' in title:
            ok=all(r['status']=='PASS' for r in results if r['id'] in ('P01','P02'));status='Đã kiểm nhóm sửa liên quan' if ok else 'Chưa đạt/đủ bằng chứng';note='P01/P02 mới: kiểm xác thực và next/previous/black qua loopback. Chưa kiểm điện thoại/Wi-Fi thực hoặc mọi framing HTTP.'
        if 'Quyền gửi ảnh' in title or 'Nguồn và giấy phép' in title or 'Nội dung nguyên bản' in title:
            note='Đã xem code/manifest liên quan; chưa chứng nhận mọi asset/model hoặc toàn bộ yêu cầu nguyên văn.'
        if group=='vietslide-feature-matrix':note='40 hàng được đối chiếu ở phần 3; GA/ngoài phạm vi tách riêng, không tính là MVP hoàn thành.'
        requirements.append({'id':f'R{len(requirements)+1:03}','title':title,'file':str(f.relative_to(ROOT)).replace('\\','/'),'line':line,'body':body,'related_tests':related,'status':status,'note':note})
write('requirements.json',requirements)
write('spec-files.json',specfiles)
matrixrows=[]
for line in (ROOT/'openspec/changes/vietslide-feature-matrix/design.md').read_text('utf8').splitlines():
    cells=[c.strip() for c in line.strip().strip('|').split('|')]
    if len(cells)==6 and cells[0].isdigit():
        n=int(cells[0]);st,note,evidence=MATRIX[n]
        if n==12 and ui_failures:note+=' Bộ test GUI gallery còn ca FAILED; xem phần 4b.'
        matrixrows.append({'row':n,'tab':cells[1],'reference':cells[2],'scope':cells[3],'wave':cells[5],'status':st,'note':note,'evidence':evidence})
write('feature-matrix.json',matrixrows)
with (OUT/'test-results.csv').open('w',encoding='utf-8-sig',newline='') as f:
    w=csv.DictWriter(f,fieldnames=['id','title','rows','spec','status','report_status','seconds','error'],extrasaction='ignore');w.writeheader();w.writerows(sorted(results,key=lambda r:r['id']))

para('VIETSLIDE','small');story.append(Spacer(1,26))
para('Báo cáo kiểm chứng độc lập v2\nchức năng & giao diện','title')
para('Đối chiếu OpenSpec, kiểm thử hành vi, ảnh luồng thực tế và khảo sát repo hỗ trợ PowerPoint.','h2')
para('Ngày kiểm tra: 14/12/2026 | Phạm vi thực thi: Windows desktop | Bản phân phối hiện có + mã nguồn đang sửa')
story.append(Spacer(1,15))
table(['Phạm vi tài liệu','Kiểm thử tự động mới','Bằng chứng giao diện'],[[f'{len(specfiles)} file spec / {len(requirements)} yêu cầu\n40 hàng tính năng (4-43)',f'{len(results)} ca: {counts["PASS"]} đạt, {counts["FAIL"]} không đạt, {counts["BLOCKED"]} chưa kết luận',f'{len(list((OUT/"screenshots").glob("*.png")))} ảnh cửa sổ thật\nKèm accessibility tree / trạng thái']])
story.append(Spacer(1,14))
fixed_groups=[r for r in FINDINGS if r[0] in ('A01','A02','A03','A04','A05','A06','A12','A13')]
verified_groups=sum(r[1]=='Đã xác minh' for r in fixed_groups)
para(f'Kết luận đợt v2: {verified_groups}/{len(fixed_groups)} nhóm sửa được xác minh trong phạm vi kiểm tra.','h2')
para(f'Ca audit mới: {counts["PASS"]} đạt, {counts["FAIL"]} không đạt, {counts["BLOCKED"]} chưa kết luận. Kết luận lấy từ log/JSON/ảnh v2; dữ liệu v1 chỉ dùng cho bảng Trước → Sau. Presenter hai màn hình, viewport lớn, API/vision và các hạng mục A09-A11 vẫn cần nghiệm thu riêng; không tuyên bố toàn bộ sản phẩm đã hoàn tất.')
if ui_failures:para(f'Bộ hồi quy UI nguồn còn {len(ui_failures)} ca không đạt, được liệt kê riêng với vị trí/assertion. Không gộp các ca này vào 61 ca audit mới và chưa coi mọi ca là lỗi chức năng người dùng.','small')
para('Báo cáo chỉ ghi nhận hiện trạng; không sửa chức năng sản phẩm, không dùng khóa API, không ghi đè dữ liệu làm việc.','small')

section('1. Cách kiểm tra và độ tin cậy của bằng chứng')
para('Nguồn chuẩn: bộ đặc tả VietSlide DeckCraft, day2/day3, AI chat, Agent thiết kế, catalog bố cục, parity 2016 và feature matrix. Spec phase-0 của ứng dụng cũ và archive không gộp vào số 88. Các thay đổi còn nằm ở openspec/changes; checkbox/task hoàn tất không được coi là bằng chứng chạy thành công.')
table(['Lớp','Đã thực hiện','Không được suy ra'],[
 ['Source','Đọc spec, registry, lệnh/đường UI và giới hạn; trích yêu cầu có file:dòng.','Có hàm/nút không đồng nghĩa tính năng đã đạt.'],
 ['Runtime','Chạy dist/VietSlide.exe qua control API có xác thực, hồ sơ riêng, fixture tự tạo.','Không thay thế bộ gõ, loa, micro, máy in hoặc điện thoại thật.'],
 ['GUI','Click thực 9 tab, cấu hình AI; chụp cửa sổ các luồng đã thiết lập; mỗi ảnh kèm cây tiếp cận.','Nhiều ca thiết lập bằng command; chưa E2E mọi click, chưa pixel-diff với baseline PowerPoint/thiết kế đã chốt.'],
 ['File','Đọc XML/ZIP độc lập của PPTX, mở lại native/ODP, đọc số trang/lớp chữ PDF.','Không chứng nhận tương thích 100% PowerPoint hoặc mọi tài liệu ngoài corpus.'],
 ['Source tests',f'Engine: {engine}.\nUI: {ui}.','Test source và test EXE là hai lớp; chưa chứng minh EXE khớp từng byte source hiện tại.'],
 ],[85,345,CW-430])
para('Máy/phiên bản','h2')
para(f'EXE: {env["exe"]}\nSHA-256: {env["sha256"]}\nGit HEAD: {env["source_commit"]} (working tree có thay đổi chưa commit)\nPython: {platform.python_version()} | OS: {platform.platform()} | Thời điểm ghi nhận: {env["time"]}','small')
para('Không chạy clippy/WASM/macOS/Linux, đo p95 chuẩn spec, soak dài hoặc kiểm in/thiết bị. Ca soak_long được dự án đặt ignored sẵn; đợt audit không thêm skip/ignore. Không dùng CLI cũ ngày 09/12 để thay bằng chứng EXE hiện tại.','small')
para('F23 lượt đầu bị hủy input khi fullscreen đổi focus; đã thêm chờ khung ổn định và chạy lại ca, kết quả PASS. Cả native-tests.log và retest-show-focus.log được giữ lại. Các ca còn lại dùng kết quả chạy mới; không sửa source sản phẩm.','small')
dist_check=json.loads((OUT/'distribution-check.json').read_text('utf8'))

section('1b. So sánh Trước → Sau bằng dữ liệu hai lần chạy')
para('Cột Trước đọc từ hồ sơ v1 đã lưu; mọi nhận định hiện tại dùng hồ sơ v2 mới. Số ca thực thi không tính các ca soak dài ignored có sẵn. Không có tên test cũ thì ghi NOT_RUN, không tự coi là đã sửa.','small')
comparison_rows=[['Audit EXE (61 ID)',f'{old_counts["PASS"]} PASS / {old_counts["FAIL"]} FAIL / {old_counts["BLOCKED"]} chưa kết luận',f'{counts["PASS"]} PASS / {counts["FAIL"]} FAIL / {counts["BLOCKED"]} chưa kết luận','Cùng tập 61 ID; P02 mở rộng previous/black, U07 click Record và U08 kiểm ba Master.']]
for label in ('Engine','UI'):
    a=suite_comparison[label]['before'];b=suite_comparison[label]['after']
    comparison_rows.append([label+' unit',f'{a["pass"]} PASS / {a["fail"]} FAIL ({a["executed"]} thực thi)',f'{b["pass"]} PASS / {b["fail"]} FAIL ({b["executed"]} thực thi)',f'Ignored: {a["ignored"]} → {b["ignored"]}; giữ nguyên ca chạy dài.'])
table(['Bộ kiểm','Trước (v1)','Sau (v2)','Diễn giải'],comparison_rows,[115,190,190,CW-495])
para('Đối chiếu riêng 16 ca UI từng không đạt','h2')
table(['Tên ca','Trước','Sau'],[[r['name'],r['before'],r['status']] for r in old_ui_comparison],[CW-150,75,75])
story.append(CondPageBreak(160))
para('Xác thực bản phân phối và bộ từ điển','h2')
para(f'SHA-256 kỳ vọng và thực tế khớp: {dist_check["matched"]}.\n{dist_check["actualSha256"]}','small')
table(['File đi kèm','Dung lượng','SHA-256'],[[Path(r['path']).name,str(r['bytes'])+' byte',r['sha256']] for r in dist_check['dictionaries']],[135,85,CW-220])

section('2. Kết quả kiểm thử và các điểm cần xử lý')
table(['Bộ kiểm tra','Kết quả','Ghi chú'],[
 ['Engine unit (source)',engine,'cargo test --offline --locked -p deckcraft-engine --lib'],
 ['UI unit (source)',ui,'cargo test --offline --locked -p deckcraft-ui-egui --lib -- --test-threads=2'],
 ['Ca audit mới',f'{counts["PASS"]} đạt / {counts["FAIL"]} không đạt / {counts["BLOCKED"]} chưa kết luận','Trạng thái phân tích giữ lỗi gốc trong JSON; F24/U04 tách hạn chế capture/OS.'],
 ['Mạng/API','Không có cuộc gọi model trả phí','P01/P02 chỉ HTTP loopback của chính ứng dụng; dữ liệu tổng hợp.'],
 ],[140,230,CW-370])
para('Một ca kiểm từ chối MP4/API đạt nghĩa là cơ chế báo lỗi an toàn hoạt động, không có nghĩa MP4 hay AI thật đã hoàn thành. Không lấy tỷ lệ ca PASS làm tỷ lệ tính năng hoàn thành.','small')
findings=list(FINDINGS)
for id,severity,title,observed,reason,nextstep in findings:
    story.append(CondPageBreak(110));para(f'{id} | {severity} | {title}','h2');para(observed);para('Bằng chứng / phạm vi: '+reason,'small')
    if nextstep:para('Giới hạn / nghiệm thu tiếp: '+nextstep,'small')

section('3. Đối chiếu đầy đủ 40 hàng tính năng đã đề ra')
para('Đã kiểm lõi: chỉ phần được nêu trong bằng chứng. Một phần: có triển khai hoặc ca đạt nhưng còn yêu cầu con chưa kiểm/thiếu. GA chưa nghiệm thu và Ngoài phạm vi không tính là lỗi MVP. Hàng MVP thiếu vẫn phải xử lý dù lõi kế thừa có sẵn.','small')
table(['Hàng / Tab / Đợt','Phạm vi VietSlide trong spec','Hiện trạng','Bằng chứng & phần còn lại'],[[f'{r["row"]} | {r["tab"]}\n{r["wave"]}',r['scope'],r['status'],r['note']+'\n'+r['evidence']] for r in matrixrows],[104,220,98,CW-422])

section('4. Các ca test đã tạo và chạy')
para('Mỗi ca có tiền điều kiện bài mới/hồ sơ QA; dữ liệu kiểm thử tự tạo. File tests/<ID>.json ghi từng command/method, params, kết quả và assertion. Chỉ các ca đã thực chạy mới vào bảng dưới.','small')
table(['ID / hàng','Mục tiêu và tiêu chí kiểm','Kết quả','Bằng chứng / lỗi'],[[r['id']+'\n'+','.join(map(str,r['rows'])),r['title']+'\nSpec: '+r['spec'],test_label(r),r.get('error','Assertion hành vi đạt; xem tests/'+r['id']+'.json')+f'\n{r["seconds"]} giây'] for r in sorted(results,key=lambda r:r['id'])],[65,340,90,CW-495])
story.append(CondPageBreak(290))
para('Ca kế tiếp cần chạy thủ công hoặc môi trường riêng','h2')
table(['Nhóm','Các bước / tiêu chí cần có'],[
 ['IME/voice','Gõ dấu bằng bộ gõ Việt thật; composition/Undo; Windows+H nhập vào text/notes, kiểm không rơi ký tự.'],
 ['Media/thiết bị','Mỗi codec H.264/HEVC/VP9/AV1/Opus: mở, phát, pause, seek, volume, loop, đổi slide/dừng; nghe qua loa.'],
 ['Presenter/in','Hai màn hình: audience khác Presenter, current/next/notes/timer đúng; in handout/notes qua máy in thật.'],
 ['AI thật','Khóa mới trên máy; consent; generation có draft thật, streaming/cancel/error/stale/Undo; ba bài 5-10 slide và vision theo spec.'],
 ['Tương thích/hiệu năng','PPT cũ và corpus OOXML/ODP khó; lưu lỗi không hỏng đích; benchmark 50 slide ×20 objects, p95; nền tảng khác.'],
 ['Hạng mục ngoài đợt sửa','Version history đầy đủ, giao/khóa/cùng sửa và GA: chưa được nghiệm thu trong v2. Không ghi các mục này PASS chỉ từ AutoRecover/comment/reuse.'],
 ],[130,CW-130])
if ui_failures:
    section('4b. Các ca hồi quy UI nguồn không đạt')
    para(f'Có {len(ui_failures)} ca FAILED trong bộ UI hiện có. Tên ca, vị trí panic và dòng chẩn đoán đầu được trích trực tiếp từ log. Các kết quả này độc lập với 61 ca audit trên EXE. Cần phân loại lại với thiết kế hiện tại; không tự kết luận tất cả là lỗi sản phẩm và không đổi test để che lỗi.','small')
    table(['Tên ca hồi quy','Vị trí','Chẩn đoán đầu'],[[r['name'],r['location'],r['reason']] for r in ui_failures],[300,220,CW-520])

# One full-resolution runtime screenshot per page, deliberately paginated.
for i,(title,steps,verified,a,b) in enumerate(FLOWS,1):
    for j,name in enumerate((a,b),1):
        section(f'5.{i:02}.{j} {title}')
        para('Thao tác: '+steps)
        para('Đã kiểm / giới hạn: '+verified,'small')
        p=OUT/'screenshots'/f'{name}.png'
        if p.exists():story.extend([pic(p,CW,365),P(name+'.png | Ảnh cửa sổ thật; giữ ảnh gốc để phóng to.','caption')])
        para('Ảnh v2 chụp mới từ EXE đã kiểm hash. Ca chèn đối tượng dùng fixture đã bỏ placeholder trống; ca kiểm layout/master giữ khung theo mục đích. Không chỉnh sửa source sản phẩm.','small')

section('6. Khảo sát repo hỗ trợ PowerPoint / VietSlide')
para('Tra cứu trực tiếp GitHub và metadata API ngày 14/12/2026. Đây là danh sách để cân nhắc, chưa cài hay đưa dependency mới vào sản phẩm. License dưới đây là công bố của repo; license asset/font và dependency cần kiểm riêng. Không đọc hay sao chép source copyleft trong audit.','small')
for name,license,use,limit in REPOS:
    story.append(CondPageBreak(105));para(name+' | '+license,'h2');para(use);para('Giới hạn: '+limit,'small')
    url='https://github.com/'+name
    story.append(Paragraph(f'<link href="{url}" color="#245EF5">{url}</link>',styles['small']))
    meta=next((d for d in meta_repos if d.get('full_name','').lower()==name.lower()),{})
    para(f'Metadata truy vấn: archived={meta.get("archived","không rõ")}; pushed_at={meta.get("pushed_at","không rõ")}. Chỉ là dấu hiệu hoạt động, không phải chứng nhận chất lượng.','small')
para('Ưu tiên đề xuất: theo dõi DeckCraft/craft-libs cho lõi Rust; dùng python-pptx hoặc Open XML SDK làm công cụ QA độc lập; PptxGenJS tạo fixture đối chứng; ppt-rs và Marp chỉ PoC theo nhu cầu, không thay lõi ngay.','body')

section('7. Truy vết đủ yêu cầu OpenSpec')
para(f'Đã trích {len(requirements)} yêu cầu từ {len(specfiles)} file spec đang mở. Bảng này truy về yêu cầu, không biến mọi assertion trong unit suite thành nghiệm thu đầy đủ. Quyền ảnh/API, bảo toàn OOXML lạ, lỗi lưu hết đĩa, thiết bị và hiệu năng vẫn cần chứng cứ chuyên biệt. Nội dung nguyên bản đầy đủ nằm trong requirements.json.','small')
for group in dict.fromkeys(r['file'] for r in requirements):
    story.append(CondPageBreak(115));para(group.replace('openspec/changes/',''),'h2')
    rs=[r for r in requirements if r['file']==group]
    table(['ID / dòng','Yêu cầu và đối chiếu','Bằng chứng liên quan / kết luận'],[[r['id']+'\nDòng '+str(r['line']),r['title'],(', '.join(r['related_tests']) or 'Báo cáo: phần 3')+'\n'+r['status']+'. '+r['note']] for r in rs],[68,305,CW-373])
    story.append(Spacer(1,7))

section('8. Hướng dẫn chạy lại và bàn giao')
para('Các lệnh dưới chỉ dùng fixture tổng hợp. Không chạy bộ GUI audit trên cửa sổ chứa tài liệu thật; client.py tạo một tiến trình và profile QA riêng. Bộ test đóng các bài của chính tiến trình QA đó.','small')
for command in [
 'python -X utf8 tools/spec_audit_20261214/client.py',
 'python -X utf8 tools/spec_audit_20261214/run_tests.py',
 'python -X utf8 tools/spec_audit_20261214/extended_tests.py',
 'python -X utf8 tools/spec_audit_20261214/security_tests.py',
 'cd deckcraft-base; cargo test --offline --locked -p deckcraft-engine --lib',
 'cargo test --offline --locked -p deckcraft-ui-egui --lib -- --test-threads=2',
 'python -X utf8 tools/spec_audit_20261214/build_report.py',
 ]:para(command,'small')
table(['Thành phần','Vị trí / nội dung'],[
 ['Báo cáo nộp','output/pdf/VietSlide-Bao-cao-kiem-chung-2026-12-14-v2.pdf'],
 ['Chứng cứ','reports/spec-audit-2026-12-14-v2/: before-after.json, old-ui-regression-comparison.json, supplemental-checks.json, feature-matrix.json, requirements.json, test-results.json/.csv, tests/, screenshots/, cargo-*.log'],
 ['Mã test và tạo PDF','tools/spec_audit_20261214/: client.py, run_tests.py, extended_tests.py, security_tests.py, report_data.py, build_report.py'],
 ['Riêng tư','Không nộp private/: profile QA và token điều khiển cục bộ. Không có khóa nhà cung cấp trong PDF.'],
 ],[140,CW-140])
if (OUT/'qa-process-check.json').exists():
    process_checks=json.loads((OUT/'qa-process-check.json').read_text('utf8'))
    para('Dọn phiên QA: '+('các PID QA đã tắt.' if all(not r['alive'] for r in process_checks) else 'còn PID QA chưa thoát; xem qa-process-check.json.'),'small')
if (OUT/'qa-cleanup-note.json').exists():
    para('Ghi nhận teardown: phiên chụp bổ sung còn process sau khi API xác nhận quit; đã dừng đúng PID sau kiểm đường EXE và tham số profile. Chưa kiểm riêng thao tác đóng app thủ công, không gộp quan sát này thành kết luận lỗi sản phẩm hay thay số ca của bộ 61.','small')
para('Điều kiện chốt toàn sản phẩm: nghiệm thu riêng A07-A11 và các yêu cầu ngoài phạm vi các ca đã chạy. V2 xác nhận nhóm sửa bằng dữ liệu thực thi mới; không thay đổi release wave trong spec và không chứng nhận tương thích hoàn toàn Microsoft PowerPoint.','body')

def footer(c,doc):
    c.setStrokeColor(colors.HexColor('#DCE2ED'));c.line(M,30,W-M,30)
    c.setFont(FONT,8);c.setFillColor(MUTED);c.drawString(M,18,'VIETSLIDE | KIỂM CHỨNG ĐỘC LẬP V2 | 14/12/2026');c.drawRightString(W-M,18,str(doc.page))
    if doc.page>1:c.setFont(FONT,7.5);c.drawString(M,H-21,'Đối chiếu đặc tả • Kiểm thử • Bằng chứng thực tế')
target=ROOT/'output/pdf/VietSlide-Bao-cao-kiem-chung-2026-12-14-v2.pdf';target.parent.mkdir(parents=True,exist_ok=True)
class AuditDoc(SimpleDocTemplate):
    def afterFlowable(self,flowable):
        if isinstance(flowable,Paragraph) and flowable.style.name=='h1':
            title=flowable.getPlainText();key='section-'+str(self.seq.nextf('section'))
            self.canv.bookmarkPage(key)
            if title.startswith('5.'):
                if not getattr(self,'flow_outline',False):
                    self.canv.addOutlineEntry('5. Luồng thao tác và ảnh giao diện',key,level=0,closed=True);self.flow_outline=True
                self.canv.bookmarkPage(key+'-flow');self.canv.addOutlineEntry(title,key+'-flow',level=1,closed=False)
            else:self.canv.addOutlineEntry(title,key,level=0,closed=False)
doc=AuditDoc(str(target),pagesize=(W,H),rightMargin=M,leftMargin=M,topMargin=38,bottomMargin=40,title='VietSlide - Báo cáo kiểm chứng chức năng và giao diện',author='VietSlide - QA audit',pageCompression=1)
doc.build(story,onFirstPage=footer,onLaterPages=footer)
write('report-summary.json',{'pdf':str(target),'requirements':len(requirements),'specFiles':len(specfiles),'features':len(matrixrows),'tests':len(results),'counts':dict(counts),'screenshots':len(list((OUT/'screenshots').glob('*.png'))),'engineTests':engine,'uiTests':ui,'sourceUiFailures':len(ui_failures)})
print(str(target))
print(json.dumps({'tests':len(results),'counts':dict(counts),'requirements':len(requirements)},ensure_ascii=False))
