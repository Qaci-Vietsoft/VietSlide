import sys
selection=set(sys.argv[1:])
sys.argv=['extended','NO-INITIAL-CASES']
from run_tests import *
FILTER.clear()
FILTER.update(selection)
def e01():
    box();C('insert.hyperlink',{'url':'https://example.org/qa','tooltip':'Liên kết thử'});C('shape.action',{'action':'next','on':'click'});save('links.pptx');s=xml('links.pptx');check('hlinkClick' in s,'Không có liên kết/action trong OOXML');check('nextslide' in s.lower(),'Không giữ action trang kế');U('ui.set',{'tab':'Insert'});snap('24-link-action')
test('E01','Link/action lưu thành quan hệ OOXML (không mở web)',[19],'VS-CONTENT-01',e01)
def e02():
    clear_empty_placeholders()
    C('insert.wordArt',{'text':'Chữ nghệ thuật Việt','style':1});save('wordart.pptx');check('Chữ nghệ thuật Việt' in xml('wordart.pptx'),'Mất chữ trang trí');snap('25-wordart')
test('E02','Chữ nghệ thuật còn chỉnh sửa được',[14],'VS-CONTENT-02',e02)
def e03():
    box('Ký hiệu: ');C('insert.symbol',{'text':'Ω ∑ → ✓'});save('symbols.pptx');check('Ω' in xml('symbols.pptx'),'Mất ký tự Unicode')
test('E03','Chèn ký hiệu Unicode',[14],'VS-CONTENT-02',e03)
def e04():
    C('design.headerFooter',{'slideNumber':True,'footer':True,'footerText':'BÁO CÁO QA','date':True,'dateText':'14/12/2026','all':True});save('footer.pptx');s=xml('footer.pptx');check('BÁO CÁO QA' in s and '14/12/2026' in s,'Không giữ footer/date')
test('E04','Footer, ngày và số trang',[14],'VS-SLIDE-03',e04)
def e05():
    box('Tìm từ tiếng Việt');r=C('text.find',{'text':'tiếng Việt'});check(len(r)>0,'Không tìm được chữ Việt')
test('E05','Tìm văn bản tiếng Việt',[10],'VS-CONTENT-02',e05)
def e06():
    clear_empty_placeholders()
    C('chart.pasteTsv',{'tsv':'Quý\tDoanh số\nQ1\t10\nQ2\t25','type':'column'});save('tsv-chart.pptx');s=xml('tsv-chart.pptx');check('>25<' in s and '<c:chart' in s,'TSV không thành chart số liệu thật');snap('26-tsv-chart')
test('E06','Dữ liệu TSV thành chart chỉnh sửa được',[15],'feature-matrix',e06)
def e07():
    p=OUT/'files/own-report.docx'
    with zipfile.ZipFile(p,'w') as z:z.writestr('word/document.xml','<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body><w:p><w:r><w:t>Báo cáo tiếng Việt của QA</w:t></w:r></w:p></w:body></w:document>')
    r=C('ai.reportText',{'path':str(p)});check('Báo cáo tiếng Việt của QA' in r['text'],'DOCX không trích được chữ')
test('E07','Trích nội dung chính DOCX tự tạo',[13],'Report text import',e07)
def e08():
    a=slide()
    try:C('ai.generate',{'task':'notes','confirm':True,'config':{'provider':'openai','endpoint':'http://example.org/v1','model':'qa','key_env':'QA_NONEXISTENT_KEY'},'allowExternal':False})
    except RuntimeError as e:check('consent' in str(e).lower() or 'permission' in str(e).lower() or 'https' in str(e).lower(),'Sai lý do từ chối')
    else:raise AssertionError('Chấp nhận endpoint ngoài khi chưa đồng ý')
    check(slide()==a,'Từ chối API vẫn sửa dữ liệu')
test('E08','API ngoài bị chặn trước khi gửi dữ liệu',[12,13,33],'Explicit AI drafts',e08)
def e09():
    r=C('design.catalog');check(len(r['recipes'])>=8 and len(r['themes'])>=3,'Thiếu catalog')
    a=slide();params={'recipeId':'vs.title-body','themeId':'vs.clean','slotValues':{'title':'Bố cục kiểm chứng','body':'Nội dung bằng đối tượng gốc. Có thể sửa được.'}}
    C('design.previewRecipe',params);check(slide()==a,'Preview recipe sửa tài liệu');C('design.applyRecipe',params);check('Bố cục kiểm chứng' in str(slide()),'Recipe không tạo text');save('recipe.pptx');check('Bố cục kiểm chứng' in xml('recipe.pptx'),'Recipe thành ảnh hoặc mất text');snap('27-layout-recipe');C('edit.undo');check(slide()==a,'Recipe không Undo một bước')
test('E09','Kho bố cục: preview, native apply và Undo',[12],'slide-layout-catalog',e09)
def e10():
    box();context=C('ai.designContext',{'scope':'slide','notes':True});write('design-context.json',context);a=slide();sid=a['id'];p={'version':2,'summary':'Ghi chú v2 QA','operations':[{'kind':'set_notes','slideId':sid,'text':'Ghi chú thiết kế QA'}]};params={'contextId':context['contextId'],'plan':p};r=C('ai.designPreview',params);write('design-preview.json',r);check(slide()==a,'Preview v2 sửa tài liệu');write('design-preview-keys.json',list(r.keys()))
test('E10','Agent v2 có ngữ cảnh và preview cô lập',[12,13],'ai-slide-design',e10)
def e11():
    C('slide.new',{'title':'Trang 2'});C('slide.new',{'title':'Trang 3'});C('show.customShow',{'name':'Demo QA','slides':[2,0]});U('show.start',{'custom':'Demo QA','presenter':False});check(U('ui.inspect')['showing']['slide']==2,'Custom show sai trang đầu');U('engine.key',{'key':'ArrowRight'});check(U('ui.inspect')['showing']['slide']==0,'Custom show sai thứ tự');U('show.end')
test('E11','Custom Show giữ thứ tự lựa chọn',[26],'VS-SHOW-02',e11)
def e12():
    C('slide.new',{'title':'Bị ẩn'});C('slide.hide',{'hidden':True});C('slide.new',{'title':'Hiện'});C('file.export',{'path':str(OUT/'files/hidden-filter.pdf')});check(len(PdfReader(OUT/'files/hidden-filter.pdf').pages)==2,'PDF mặc định không bỏ slide ẩn')
test('E12','PDF mặc định bỏ slide ẩn',[4,41],'VS-IO-04',e12)
def e13():
    a=slide()
    try:C('font.add',{'data':base64.b64encode(b'NOT A FONT').decode()})
    except RuntimeError:pass
    else:raise AssertionError('Font hỏng được chấp nhận')
    check(slide()==a,'Font hỏng sửa tài liệu')
test('E13','Từ chối font không hợp lệ',[5],'Embedding permitted fonts',e13)
def e14():
    C('slide.notes',{'text':'Ghi chú in thử tiếng Việt'});C('file.export',{'path':str(OUT/'files/notes-text.pdf'),'layout':'notes'});s=''.join(p.extract_text() or '' for p in PdfReader(OUT/'files/notes-text.pdf').pages);check('Ghi chú in thử tiếng Việt' in s,'PDF Notes thiếu ghi chú')
test('E14','PDF Notes chứa ghi chú riêng',[7,39],'VS-IO-04',e14)
def e15():
    U('ui.set',{'pane':None,'tab':'Home','view':'normal','dark':False,'zoom':None});a=slide()
    for tab in ['Chèn','Vẽ','Thiết kế','Chuyển trang','Hoạt ảnh','Trình chiếu','Xem lại','Xem','Trang chủ']:
        n=next(n for n in U('ui.accessTree')['nodes'] if n.get('role')=='Tab' and n.get('name')==tab)
        U('ui.click',{'id':n['id']});U('ui.accessTree');check(slide()==a,'Click tab làm đổi dữ liệu');snap('28-tab-'+str(['Chèn','Vẽ','Thiết kế','Chuyển trang','Hoạt ảnh','Trình chiếu','Xem lại','Xem','Trang chủ'].index(tab)))
test('U05','Click 9 tab Ribbon qua nhãn tiếp cận',[8,10,14,22,23,24,25,26,31,36],'VS-UI-02',e15)
def e16():
    U('ui.set',{'tab':'Home','pane':None,'view':'normal','ribbonCollapsed':False});before=C('file.info')['dirty'];y0=U('ui.inspect')['canvasRect'][1];U('ui.key',{'key':'F1','ctrl':True});time.sleep(.2);s=U('ui.inspect');write('ribbon-collapse-state.json',s);check(s['ui']['ribbonCollapsed'],'Ctrl+F1 không đổi trạng thái');snap('29-collapsed');U('ui.key',{'key':'F1','ctrl':True});check(not U('ui.inspect')['ui']['ribbonCollapsed'],'Ctrl+F1 không mở lại');check(C('file.info')['dirty']==before,'Thu gọn sửa dữ liệu');check(s['canvasRect'][1]<y0-10,'Trạng thái thu gọn thay đổi nhưng thanh công cụ vẫn chiếm nguyên chiều cao')
test('U06','Phím tắt thu gọn/mở Ribbon',[8],'VS-UI-02',e16)
def e17():
    nodes=[n for n in U('ui.accessTree')['nodes'] if n.get('role')=='Tab'];tabs={n.get('name') for n in nodes}
    write('visible-tabs.json',sorted(tabs));check('Ghi hình' in tabs or 'Record' in tabs,'Tab Record/Ghi hình không nằm trong các tab có thể chọn mặc định')
    record=next(n for n in nodes if n.get('name') in ('Ghi hình','Record'));U('ui.click',{'id':record['id']});check(U('ui.inspect')['ui']['tab']=='Record','Không chọn được tab Record');snap('36-record-tab')
test('U07','Độ phủ tab Record theo spec',[28],'VS-UI-02',e17)
def e18():
    for kind in ('slideMaster','handoutMaster','notesMaster'):
        C('view.notesPage');C('view.'+kind);s=U('ui.inspect');snap('35-master-from-notes' if kind=='slideMaster' else '37-'+kind+'-from-notes')
        try:
            check(s['ui']['view']=='normal','Vào '+kind+' nhưng view chưa về Normal');check(U('document.inspect')['selection']['target']['kind']!='slides','Không chọn canvas bản cái')
        finally:C('view.closeMaster');C('view.normal')
test('U08','Đổi Notes Page sang Slide Master',[36,37],'VS-SLIDE-03',e18)
write('test-results.json',RESULT)
print('EXTENDED TOTAL',len(RESULT),'PASS',sum(r['status']=='PASS' for r in RESULT))
