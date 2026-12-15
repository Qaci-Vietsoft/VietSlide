"""Repeatable behavioral and native-UI audit; no paid API or personal files."""
from client import *
import sys, traceback, base64, zipfile, wave, struct, math
from PIL import Image, ImageDraw
from pypdf import PdfReader
sys.stdout.reconfigure(encoding='utf8')
FILTER=set(sys.argv[1:]);TRACE=[]
RESULT=json.loads((OUT/'test-results.json').read_text('utf8')) if FILTER and (OUT/'test-results.json').exists() else []
def C(name,params=None):
    try:r=cmd(name,params);TRACE.append({'command':name,'params':params or {},'result':r});return r
    except Exception as e:TRACE.append({'command':name,'params':params or {},'error':str(e)});raise
def U(name,params=None):
    r=call(name,params);TRACE.append({'method':name,'params':params or {},'result':r});return r
def check(v,message):
    if not v:raise AssertionError(message)
def new():
    U('ui.key',{'key':'Escape'})
    if call('ui.inspect').get('showing') is not None:call('show.end')
    for _ in range(12):
        st=call('ui.inspect')
        if st.get('dialogs'):call('ui.dialog.cancel',{'dialog':'top'});continue
        if st.get('documents'):cmd('file.close');continue
        break
    C('file.new');C('app.backstage',{'on':False})
def slide():return C('slide.inspect')
def clear_empty_placeholders():
    ids=[s['id'] for s in slide()['shapes'] if s['kind']=='placeholder' and not s.get('text','').strip()]
    if ids:C('edit.select',{'ids':ids});C('edit.delete')
def box(text='Bài thuyết trình tiếng Việt',x=80):
    clear_empty_placeholders()
    return C('shape.insert',{'preset':'rect','rect':[x,110,300,110],'text':text})['id']
def save(name):return U('app.save',{'path':str(OUT/'files'/name)})
def xml(name):
    with zipfile.ZipFile(OUT/'files'/name) as z:return '\n'.join(z.read(n).decode('utf8',errors='replace') for n in z.namelist() if n.endswith('.xml'))
def test(id,title,rows,spec,fn):
    if FILTER and id not in FILTER:return
    RESULT[:]=[r for r in RESULT if r['id']!=id]
    TRACE.clear();start=time.monotonic()
    try:
        new();fn();r={'id':id,'title':title,'rows':rows,'spec':spec,'status':'PASS'}
    except Exception as e:r={'id':id,'title':title,'rows':rows,'spec':spec,'status':'FAIL','error':str(e)}
    r['seconds']=round(time.monotonic()-start,2);RESULT.append(r)
    write('tests/'+id+'.json',{'test':r,'trace':TRACE[:]})
    write('test-results.json',RESULT)
    print(id,r['status'],r.get('error',''),flush=True)
def snap(name):capture(name)
(OUT/'files').mkdir(exist_ok=True)
img=Image.new('RGB',(480,270),'#EAF0FF');dr=ImageDraw.Draw(img);dr.rectangle((65,55,415,215),fill='#245EF5');dr.text((100,120),'VIETSLIDE - OWNED QA FIXTURE',fill='white');img.save(OUT/'files/fixture.png')
with wave.open(str(OUT/'files/fixture.wav'),'wb') as w:
    w.setnchannels(1);w.setsampwidth(2);w.setframerate(48000)
    w.writeframes(b''.join(struct.pack('<h',int(1500*math.sin(2*math.pi*440*i/48000))) for i in range(12000)))
def t01():
    check(C('file.info')['slides']==1,'Bài trống phải có 1 slide')
    C('file.close');C('file.new',{'template':'Bảo vệ đồ án'});check(C('file.info')['slides']>1,'Mẫu phải tạo nhiều slide');C('app.backstage',{'on':False});snap('02-template')
test('F01','Bài mới và mẫu đồ án',[4],'VS-UI-01',t01)
def t02():
    box();save('roundtrip.pptx');C('slide.notes',{'text':'Ghi chú riêng tiếng Việt'});save('roundtrip.pptx');C('file.close');C('file.open',{'path':str(OUT/'files/roundtrip.pptx')});s=slide();check(any('tiếng Việt' in x.get('text','') for x in s['shapes']),'Mất chữ Việt khi mở lại');check(s['notes']=='Ghi chú riêng tiếng Việt','Mất ghi chú khi mở lại')
test('F02','PPTX lưu và mở lại giữ chữ Việt, notes',[4,39],'VS-IO-01',t02)
def t03():
    box();save('native.deckcraft');C('file.close');C('file.open',{'path':str(OUT/'files/native.deckcraft')});check(any('tiếng Việt' in x.get('text','') for x in slide()['shapes']),'Mất chữ native')
test('F03','Native lưu và mở lại',[4],'VS-IO-01',t03)
def t04():
    box();before=slide();p=OUT/'files/broken.pptx';p.write_bytes(b'NOT A ZIP')
    try:C('file.open',{'path':str(p)})
    except RuntimeError:pass
    else:raise AssertionError('Tệp hỏng được báo mở thành công')
    check(slide()==before,'Tài liệu thay đổi sau mở tệp hỏng')
test('F04','Từ chối tệp hỏng, giữ tài liệu',[4],'VS-UI-01',t04)
def t05():
    C('slide.new',{'title':'Nội dung giữ lại','body':'Không được làm mất đoạn này'});C('slide.layout',{'layout':'titleOnly'});s=json.dumps(slide(),ensure_ascii=False);check('Không được làm mất đoạn này' in s and 'Nội dung giữ lại' in s,'Đổi layout làm mất chữ');snap('03-layout')
test('F05','Thêm slide và đổi layout giữ nội dung',[8],'VS-SLIDE-02',t05)
def t06():
    s=slide();a=s['shapes'][0];C('edit.select',{'ids':[a['id']]});C('shape.move',{'dx':45,'dy':20});C('slide.reset');check(slide()['shapes'][0]['box']==a['box'],'Reset không phục hồi placeholder')
test('F06','Reset vị trí placeholder',[8],'VS-SLIDE-04',t06)
def t07():
    C('section.add',{'name':'Phần cũ'});C('section.rename',{'index':0,'name':'Phần mới'});check('Phần mới' in json.dumps(U('document.inspect'),ensure_ascii=False),'Tên Section không đổi');snap('04-section')
test('F07','Section tạo và đổi tên',[8],'VS-SLIDE-01',t07)
def t08():
    C('slide.reuse',{'path':str(OUT/'files/roundtrip.pptx'),'slides':[0]});check(C('file.info')['slides']==2,'Reuse không thêm đúng 1 slide');check('tiếng Việt' in json.dumps(slide(),ensure_ascii=False),'Reuse mất nội dung')
test('F08','Gộp slide từ PPTX',[9],'VS-SLIDE-01',t08)
def t09():
    box();C('format.bold',{'on':True});C('format.italic',{'on':True});save('formatted.pptx');s=xml('formatted.pptx');check('Bài thuyết trình tiếng Việt' in s and 'b="1"' in s and 'i="1"' in s,'OOXML thiếu chữ/định dạng')
test('F09','Định dạng Việt và OOXML đậm/nghiêng',[10],'VS-CONTENT-02',t09)
def t10():
    i=box();C('shape.move',{'dx':30,'dy':15});C('shape.rotate',{'deg':30});s=slide()['shapes'][-1];check(s['box'][0]==110 and s['rotation']==30,'Sai hình học');C('edit.undo');check(slide()['shapes'][-1]['rotation']==0,'Undo không phục hồi góc');C('edit.redo');check(slide()['shapes'][-1]['rotation']==30,'Redo không phục hồi góc')
test('F10','Di chuyển, xoay, Undo/Redo',[10,40],'VS-CONTENT-01',t10)
def t11():
    a=box('A');b=box('B',430);C('edit.select',{'ids':[a,b]});C('arrange.group');check(slide()['shapes'][-1]['kind']=='group','Không tạo nhóm');C('arrange.ungroup');check(slide()['shapes'][-1]['kind']!='group','Không bỏ nhóm')
test('F11','Nhóm và bỏ nhóm',[40],'VS-CONTENT-03',t11)
def t12():
    clear_empty_placeholders()
    C('insert.picture',{'path':str(OUT/'files/fixture.png')});check(slide()['shapes'][-1]['kind']=='picture','Không có ảnh');snap('05-picture')
test('F12','Chèn ảnh tự tạo',[14],'VS-CONTENT-01',t12)
def t13():
    clear_empty_placeholders()
    C('insert.table',{'rows':2,'cols':2});C('text.set',{'cell':[0,0],'text':'Ô tiếng Việt'});C('table.insertRowBelow');save('table.pptx');s=xml('table.pptx');check('Ô tiếng Việt' in s and s.count('<a:tr ')>=3,'Bảng thiếu chữ hoặc hàng');snap('06-table')
test('F13','Bảng sửa ô và thêm hàng',[14],'VS-CONTENT-04',t13)
def t14():
    clear_empty_placeholders()
    C('insert.chart',{'type':'column','categories':['Q1','Q2'],'series':[{'name':'Kết quả','values':[10,30]}]});C('chart.data',{'categories':['Q1','Q2'],'series':[{'name':'Kết quả','values':[20,40]}]});save('chart.pptx');s=xml('chart.pptx');check('>40<' in s and '>20<' in s,'Chart OOXML thiếu số liệu mới');snap('07-chart')
test('F14','Biểu đồ chỉnh dữ liệu, lưu số liệu thật',[15],'VS-CONTENT-04',t14)
def t15():
    clear_empty_placeholders()
    C('insert.smartArt',{'kind':'process','items':['Chuẩn bị','Thực hiện','Kiểm tra']});s=C('smartArt.nodes');check(len(s['nodes'])==3,'Sơ đồ thiếu nút');C('smartArt.setNodes',{'index':1,'text':'Đã sửa'});check('Đã sửa' in str(C('smartArt.nodes')),'Không sửa được sơ đồ');snap('08-diagram')
test('F15','Sơ đồ chỉnh sửa được',[16],'VS-CONTENT-01',t15)
def t16():
    box();C('comment.add',{'text':'Bình luận đối tượng','id':slide()['shapes'][-1]['id']});C('comment.reply',{'index':0,'text':'Đã xem'});C('comment.resolve',{'index':0,'resolved':True});check('Đã xem' in str(C('comment.list')),'Mất reply');U('ui.set',{'tab':'Review','pane':'comments'});snap('09-comments')
test('F16','Bình luận đối tượng, trả lời và xử lý',[19,34],'VS-CONTENT-01',t16)
def t17():
    C('design.theme',{'name':'Harbor'});C('slide.new',{'title':'Trang 2'});C('design.background',{'color':'#EAF0FF','all':True});save('theme.deckcraft');C('file.close');C('file.open',{'path':str(OUT/'files/theme.deckcraft')});check(slide()['background']=='#EAF0FF','Nền không được lưu');U('ui.set',{'tab':'Design'});snap('10-design')
test('F17','Theme và nền toàn bài lưu lại',[23,41],'VS-SLIDE-03',t17)
def t18():
    C('transition.set',{'kind':'fade','duration':500});check('fade' in str(slide()['transition']),'Không lưu transition');U('ui.set',{'tab':'Transitions'});snap('11-transition')
test('F18','Fade và thời lượng',[24],'VS-FX-01',t18)
def t19():
    box();C('animation.add',{'effect':'fade','class':'entrance','start':'onClick','duration':500});check(len(slide()['animations'])==1,'Không tạo hoạt ảnh');U('ui.set',{'tab':'Animations','pane':'animation'});snap('12-animation')
test('F19','Hoạt ảnh đối tượng và Animation Pane',[25],'VS-FX-02',t19)
def t20():
    C('slide.notes',{'text':'GHI CHÚ RIÊNG - không phải chữ trên slide.'});check(slide()['notes'].startswith('GHI CHÚ'),'Ghi chú không lưu');C('view.notesPage');U('ui.set',{'tab':'View'});check(U('ui.inspect')['ui']['view']=='notesPage','Không vào Notes Page');check('GHI CHÚ RIÊNG' in str(U('ui.accessTree')),'Notes Page không cung cấp nội dung ghi chú');snap('13-notes-page')
test('F20','Notes Page hiển thị ghi chú riêng',[36,39],'VS-SHOW-03',t20)
def t21():
    for name in ('slideMaster','handoutMaster','notesMaster'):
        C('view.normal');C('view.'+name);check(U('document.inspect')['selection']['target']['kind']!='slides','Không vào master');check('Master' in U('ui.inspect')['ui']['tab'],'Không hiện tab công cụ Master');snap('14-'+name);C('view.closeMaster')
test('F21','Ba chế độ bản cái',[37],'VS-SLIDE-03',t21)
def t22():
    box();save('zoom-before.pptx');a=slide();dirty=C('file.info')['dirty'];U('ui.set',{'zoom':1.5,'ruler':True,'gridlines':True,'guides':True,'pane':None});check(slide()==a and C('file.info')['dirty']==dirty,'Zoom làm sửa dữ liệu');snap('15-grid-zoom')
test('F22','Zoom/lưới/thước không sửa dữ liệu',[38],'VS-UI-03',t22)
def t23():
    C('slide.new',{'title':'Ẩn'});C('slide.hide',{'hidden':True});C('slide.new',{'title':'Hiện cuối'});C('slide.go',{'index':0});U('show.start',{'presenter':False});time.sleep(.3);U('ui.accessTree');U('engine.key',{'key':'ArrowRight'});s=U('ui.inspect');write('show-navigation.json',s);check(s.get('showing',{}).get('slide')==2,'Điều hướng không bỏ slide ẩn');snap('16-slide-show');U('show.end')
test('F23','Khởi động, điều hướng và thoát trình chiếu',[26,41],'VS-SHOW-01',t23)
def t24():
    C('slide.notes',{'text':'Nhắc diễn giả: trình bày kết quả kiểm chứng.'});C('slide.new',{'title':'Trang tiếp theo'});C('slide.go',{'index':0});U('show.start',{'presenter':True});s=U('ui.inspect');check(s.get('showing') is not None,'Presenter không chạy');snap('17-presenter-main')
    try:
        U('ui.screenshot',{'path':str(OUT/'screenshots/17-presenter.png'),'window':'presenter'});write('screenshots/17-presenter.accessibility.json',U('ui.accessTree'))
    finally:U('show.end')
test('F24','Presenter window, notes và trang kế',[27],'VS-SHOW-03',t24)
def t25():
    box();C('slide.new',{'title':'Trang hai'});C('file.export',{'path':str(OUT/'files/slides.pdf')});pdf=PdfReader(OUT/'files/slides.pdf');check(len(pdf.pages)==2,'PDF sai số trang');write('pdf-export-text.json',[p.extract_text() for p in pdf.pages]);check('tiếng Việt' in ''.join(p.extract_text() or '' for p in pdf.pages),'PDF không trích xuất được tiếng Việt')
test('F25','Xuất PDF hai trang có lớp chữ Việt',[4],'VS-IO-04',t25)
def t26():
    for i in range(4):C('slide.new',{'title':f'Trang {i+2}'})
    C('file.export',{'path':str(OUT/'files/handout.pdf'),'layout':'handouts','perPage':3});check(len(PdfReader(OUT/'files/handout.pdf').pages)==2,'Handout sai phân trang')
    C('slide.notes',{'text':'Nội dung ghi chú cần in.'});C('file.export',{'path':str(OUT/'files/notes.pdf'),'layout':'notes'});check(len(PdfReader(OUT/'files/notes.pdf').pages)==5,'PDF notes sai số trang')
test('F26','PDF handout và notes',[7],'VS-IO-04',t26)
def t27():
    box();C('file.save',{'path':str(OUT/'files/basic.odp'),'format':'odp'});C('file.close');C('file.open',{'path':str(OUT/'files/basic.odp')});check('tiếng Việt' in json.dumps(slide(),ensure_ascii=False),'ODP cơ bản mất chữ')
test('F27','ODP cơ bản lưu và mở lại',[4],'VS-IO-01',t27)
def t28():
    C('insert.audio',{'path':str(OUT/'files/fixture.wav')});check(slide()['shapes'][-1]['kind']=='audio','Không tạo audio');save('audio.pptx');check('audio' in xml('audio.pptx'),'PPTX không lưu audio');snap('18-audio')
test('F28','Chèn và đóng gói WAV vào PPTX',[20],'VS-MEDIA-01',t28)
def t29():
    box();C('file.export',{'path':str(OUT/'files/slide.png')});im=Image.open(OUT/'files/slide.png');check(im.width>100 and im.height>100,'Ảnh xuất không hợp lệ');C('file.export',{'path':str(OUT/'files/slide.jpg')});check(Image.open(OUT/'files/slide.jpg').format=='JPEG','Không phải JPEG')
test('F29','Xuất PNG và JPEG',[4],'VS-IO-04',t29)
def t30():
    box();snapshot=C('ai.chatContext',{'scope':'slide','notes':True});a=slide();p={'version':1,'summary':'Đổi tiêu đề thử nghiệm','operations':[{'kind':'set_notes','slideId':snapshot['slides'][0]['id'],'text':'Ghi chú do kế hoạch QA'}]};C('ai.chatPreview',{'snapshot':snapshot,'plan':p});check(slide()==a,'Preview tự sửa dữ liệu');C('ai.chatApply',{'snapshot':snapshot,'plan':p});check(slide()['notes']=='Ghi chú do kế hoạch QA','Apply không sửa notes');C('edit.undo');check(slide()==a,'Một Undo không phục hồi AI')
test('F30','AI preview không sửa, apply một Undo (không gọi model)',[13,39],'ai-chat-agent',t30)
def t31():
    snapshot=C('ai.chatContext',{'scope':'slide','notes':True});C('slide.notes',{'text':'Thay đổi sau snapshot'});a=slide();p={'version':1,'summary':'Kế hoạch cũ','operations':[{'kind':'set_notes','slideId':snapshot['slides'][0]['id'],'text':'Không được áp dụng'}]}
    try:C('ai.chatApply',{'snapshot':snapshot,'plan':p})
    except RuntimeError as e:check('changed' in str(e).lower() or 'stale' in str(e).lower(),'Sai nguyên nhân từ chối: '+str(e))
    else:raise AssertionError('Kế hoạch cũ vẫn được áp dụng')
    check(slide()==a,'Từ chối kế hoạch cũ nhưng đổi tài liệu')
test('F31','AI từ chối kế hoạch lỗi thời',[13],'ai-chat-agent',t31)
def t32():
    a=slide();p=OUT/'files/existing.mp4';p.write_bytes(b'EXISTING FILE')
    try:C('file.exportVideo',{'path':str(p)})
    except RuntimeError as e:check('not available' in str(e),'Không có thông báo thiếu MP4')
    else:raise AssertionError('MP4 bất ngờ báo thành công')
    check(p.read_bytes()==b'EXISTING FILE' and slide()==a,'Lệnh chưa hỗ trợ làm hỏng dữ liệu')
test('F32','MP4 chưa hỗ trợ được từ chối an toàn',[6],'VS-UI-02',t32)
def t33():
    r=C('review.dictionary',{'lang':'vi-VN'});write('vietnamese-dictionary.json',r);check(r['available'],'Không có từ điển chính tả vi-VN trên profile QA')
test('F33','Từ điển chính tả tiếng Việt offline',[31],'feature-matrix',t33)
def t34():
    box();r=C('font.embed');write('font-embedding.json',r);save('font-embedded.pptx');check(r.get('embedded',0)>0 and 'skipped' in r,'Không nhúng font hoặc không có báo cáo quyền');check('embeddedFontLst' in xml('font-embedded.pptx'),'Package không khai báo embedded fonts')
test('F34','Nhúng font có báo cáo quyền và xuất PPTX',[5],'Embedding permitted fonts',t34)
def t35():
    box();r=C('file.recovery.save');write('recovery-save.json',r);a=C('file.recovery.list');write('recovery-list.json',a);check(bool(a),'AutoRecover không có bản phục hồi')
test('F35','AutoRecover tạo và liệt kê bản khôi phục',[7],'VS-IO-02',t35)
def t36():
    C('insert.zoom',{'slides':[0],'kind':'slide'});check('zoom' in json.dumps(slide()).lower(),'Không tạo được liên kết zoom')
test('F36','Chèn Slide Zoom',[18],'feature-matrix',t36)
def t37():
    U('ui.set',{'pane':'assistant','tab':'Home','view':'normal'});snap('19-ai-chat');U('ui.click',{'label':'Cấu hình AI'});time.sleep(.2);tree=U('ui.accessTree');check('Google Gemini' in str(tree),'Không mở cấu hình AI');snap('20-ai-settings');U('ui.click',{'label':'Hủy'})
test('U01','Pane trợ lý AI và cấu hình',[12,13],'VS-UI-02',t37)
def t38():
    a=slide();U('ui.set',{'tab':'Insert','pane':None});tree=U('ui.accessTree');check(any(n.get('role')=='Tab' for n in tree['nodes']),'Không có tab tiếp cận');snap('21-insert');check(slide()==a,'Đổi tab sửa tài liệu')
test('U02','Ribbon Insert và cây tiếp cận',[14],'VS-UI-02',t38)
def t39():
    a=slide();U('ui.set',{'dark':True,'pane':'assistant'});snap('22-dark');check(slide()==a,'Dark mode sửa dữ liệu');U('ui.set',{'dark':False})
test('U03','Giao diện tối không sửa slide',[36],'VS-UI-03',t39)
def t40():
    for width,height in ((1280,720),(1440,900),(1920,1080)):
        U('ui.resize',{'width':width,'height':height})
        for _ in range(25):
            time.sleep(.1);s=U('ui.inspect')
            if abs(s['window'][0]-width)<5:break
        check(abs(s['window'][0]-width)<5,'Sai chiều rộng viewport: '+str(s['window']));snap(f'23-window-{width}x{height}')
test('U04','Ba kích thước cửa sổ',[36],'VS-UI-03',t40)
write('test-results.json',RESULT)
print('TOTAL',len(RESULT),'PASS',sum(r['status']=='PASS' for r in RESULT))
