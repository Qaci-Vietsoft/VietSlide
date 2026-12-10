"""Read-only product audit through the existing CLI; outputs stay in reports."""
from pathlib import Path
import subprocess, json, hashlib, zipfile, wave, struct, math
from xml.etree import ElementTree as ET
from PIL import Image, ImageDraw
from pypdf import PdfReader

ROOT=Path('D:/VietSlide')
OUT=ROOT/'reports/feature-audit-2026-12-08'
OUT.mkdir(parents=True,exist_ok=True)
CLI=Path('D:/VietSlide-reference-deckcraft/target/release/deckcraft-cli.exe')
RESULT=[]
def run(name,commands,*,save=None,export=None):
    f=OUT/(name+'.commands.txt')
    f.write_text('\n'.join(c if isinstance(c,str) else c[0]+'='+json.dumps(c[1],ensure_ascii=False) for c in commands),encoding='utf8')
    args=[str(CLI),'run','--cmd-file',str(f),'--print']
    if save:args+=['--save',str(OUT/save)]
    if export:args+=['--export',str(OUT/export)]
    p=subprocess.run(args,cwd=ROOT,capture_output=True,encoding='utf8',errors='replace',timeout=120)
    (OUT/(name+'.log')).write_text(p.stdout+'\nSTDERR\n'+p.stderr,encoding='utf8')
    values=[]
    for line in p.stdout.splitlines():
        if ' → ' in line:
            cmd,value=line.split(' → ',1)
            try:values.append((cmd,json.loads(value)))
            except json.JSONDecodeError:pass
    return p,values
def value(v,key):return next(x for k,x in reversed(v) if k==key)
def case(name,commands,check,**kw):
    try:
        p,v=run(name,commands,**kw)
        assert p.returncode==0, f'exit {p.returncode}: {p.stderr[-400:]}'
        check(v)
        RESULT.append(dict(id=name,status='PASS',evidence=name+'.log'))
    except Exception as e:RESULT.append(dict(id=name,status='FAIL',error=str(e),evidence=name+'.log'))
def require(condition,message='Unexpected result'):
    assert condition,message
def inspect(v):return value(v,'slide.inspect')
def shape(v):return inspect(v)['shapes'][-1]
def xmls(file):
    with zipfile.ZipFile(OUT/file) as z:return {n:z.read(n).decode('utf8') for n in z.namelist() if n.endswith('.xml')}

img=Image.new('RGB',(320,180),'#e8f2ff');d=ImageDraw.Draw(img);d.rectangle((40,30,280,150),fill='#2563eb');img.save(OUT/'sample-picture.png')
with wave.open(str(OUT/'sample-tone.wav'),'wb') as w:
    w.setnchannels(1);w.setsampwidth(2);w.setframerate(48000)
    w.writeframes(b''.join(struct.pack('<h',int(1800*math.sin(2*math.pi*440*i/48000))) for i in range(48000)))
box=('shape.insert',dict(preset='rect',rect=[80,90,200,100],text='Bài thuyết trình tiếng Việt'))
case('A01-new',['file.info'],lambda v:require(value(v,'file.info')['slides']==1))
case('A02-template',[('file.new',{'template':'Briefing'}),'file.info'],lambda v:require(value(v,'file.info')['slides']==5))
case('A03-new-slide',[('slide.new',{'layout':'titleAndContent','title':'Trang hai','body':'Nội dung'}),'file.info','slide.inspect'],lambda v:require(value(v,'file.info')['slides']==2 and inspect(v)['title']=='Trang hai'))
case('A04-layout',[('slide.new',{'title':'Giữ chữ','body':'Giữ nội dung'}),('slide.layout',{'layout':'titleOnly'}),'slide.inspect'],lambda v:require('Giữ nội dung' in json.dumps(inspect(v),ensure_ascii=False) and 'Giữ chữ' in json.dumps(inspect(v),ensure_ascii=False)))
case('A05-reset',[('edit.select',{'ids':[258]}),('shape.move',{'dx':50}), 'slide.reset','slide.inspect'],lambda v:require(inspect(v)['shapes'][0]['box'][0]==120))
case('A06-section',[('section.add',{'name':'Phần 1'}),'file.info'],lambda v:require(value(v,'file.info')['sections']==1))
case('A07-reuse',[('slide.reuse',{'path':str(ROOT/'docs/poc/artifacts/deckbase/smoke.deckcraft'),'slides':[1]}),'file.info','slide.inspect'],lambda v:require(value(v,'file.info')['slides']==2 and 'Trang thứ hai' in json.dumps(inspect(v),ensure_ascii=False)))
case('A08-vietnamese-format',[box,('format.bold',{'on':True}),('format.italic',{'on':True}),'text.get','edit.undo','edit.redo'],lambda v:require('Bài thuyết trình tiếng Việt' in json.dumps(value(v,'text.get'),ensure_ascii=False)),save='format-vietnamese.pptx')
case('A09-picture',[('insert.picture',{'path':str(OUT/'sample-picture.png')}),'slide.inspect'],lambda v:require(shape(v)['kind']=='picture'))
case('A10-shape-transform',[box,('shape.move',{'dx':20,'dy':10}),('shape.rotate',{'deg':30}),'slide.inspect'],lambda v:require(shape(v)['box'][:2]==[100,100] and shape(v)['rotation']==30))
case('A11-group',[box,('shape.insert',{'preset':'ellipse','rect':[400,100,100,100]}),('edit.select',{'ids':[260,261]}),'arrange.group','slide.inspect','arrange.ungroup'],lambda v:require(shape(v)['kind']=='group'))
case('A12-table',[('insert.table',{'rows':2,'cols':2}),('text.set',{'cell':[0,0],'text':'Ô tiếng Việt'}),'table.insertRowBelow','slide.inspect'],lambda v:require(shape(v)['kind']=='table' and 'Ô tiếng Việt' in json.dumps(shape(v),ensure_ascii=False)),save='table.pptx')
case('A13-chart',[('insert.chart',{'type':'column','categories':['Q1'],'series':[{'name':'A','values':[10]}]}),('chart.data',{'categories':['Q1'],'series':[{'name':'A','values':[20]}]}),'slide.inspect'],lambda v:require(shape(v)['kind']=='chart'),save='chart.pptx')
case('A14-theme',[('design.theme',{'name':'Harbor'}),'file.info'],lambda v:require(value(v,'file.info')['slides']==1),save='theme.deckcraft')
case('A15-comments',[('comment.add',{'text':'Cần sửa tiêu đề'}),('comment.reply',{'index':0,'text':'Đã xem'}),('comment.resolve',{'index':0,'resolved':True}),'comment.list'],lambda v:require('Cần sửa tiêu đề' in json.dumps(value(v,'comment.list'),ensure_ascii=False) and 'Đã xem' in json.dumps(value(v,'comment.list'),ensure_ascii=False)))
case('A16-transition',[('transition.set',{'kind':'fade','duration':500}),'slide.inspect'],lambda v:require('fade' in json.dumps(inspect(v)['transition'])))
case('A17-animation',[box,('animation.add',{'effect':'fade','class':'entrance','start':'onClick','duration':500}),'slide.inspect'],lambda v:require(len(inspect(v)['animations'])==1))
case('A18-notes-hide',[('slide.notes',{'text':'Ghi chú riêng'}),('slide.hide',{'hidden':True}),'slide.inspect'],lambda v:require(inspect(v)['hidden'] and inspect(v)['notes']=='Ghi chú riêng'))
case('A19-pptx-roundtrip',[box,('slide.new',{'title':'Trang hai'} )],lambda v:None,save='roundtrip.pptx')
case('A20-pdf-handouts',[box,('slide.new',{'title':'Trang hai'}),('file.export',{'path':str(OUT/'handouts.pdf'),'layout':'handouts','perPage':2})],lambda v:require(len(PdfReader(OUT/'handouts.pdf').pages)==1))
case('A21-smartart',[('insert.smartArt',{'kind':'process','items':['Bước 1','Bước 2','Bước 3']}),'slide.inspect'],lambda v:require(len(inspect(v)['shapes'])>2),save='smartart.pptx')
case('A22-markdown',[('slide.fromOutline',{'text':'# Tiêu đề A\n- Nội dung A\n# Tiêu đề B\n- Nội dung B','markdown':True}),'file.info'],lambda v:require(value(v,'file.info')['slides']>=2))
case('A23-audio-insert',[('insert.audio',{'path':str(OUT/'sample-tone.wav')}),'slide.inspect'],lambda v:require(shape(v)['kind']=='audio'),save='audio.deckcraft')
case('A25-photo-album',[('insert.photoAlbum',{'pictures':[{'path':str(OUT/'sample-picture.png')}],'layout':'1'}),'file.info','slide.inspect'],lambda v:require(value(v,'file.info')['slides']>=2 and any(s['kind']=='picture' for s in inspect(v)['shapes'])))
case('A26-icon',[('insert.icon',{'name':'star'}),'slide.inspect'],lambda v:require(len(inspect(v)['shapes'])==3))
case('A24-vietnamese-dictionary',[('review.dictionary',{'lang':'vi-VN'})],lambda v:require(value(v,'review.dictionary')['available']),)
for name,ext in [('N01-odp-rejected','odp'),('N02-video-export-rejected','mp4')]:
    p,v=run(name,[('file.export',{'path':str(OUT/('unsupported.'+ext))})])
    RESULT.append(dict(id=name,status='EXPECTED_REJECTION' if p.returncode!=0 else 'UNEXPECTED_SUCCESS',evidence=name+'.log'))

# Independent inspection of saved packages, not just successful command return codes.
for name,check in [
 ('P01-pptx-vietnamese-bold-italic',lambda:require(any('Bài thuyết trình tiếng Việt' in t and 'b="1"' in t and 'i="1"' in t for t in xmls('format-vietnamese.pptx').values()))),
 ('P02-chart-data-20',lambda:require(any('<c:v>20</c:v>' in t or '>20</' in t for n,t in xmls('chart.pptx').items() if 'charts/chart' in n))),
]:
    try:check();RESULT.append(dict(id=name,status='PASS'))
    except Exception as e:RESULT.append(dict(id=name,status='FAIL',error=str(e)))
p=subprocess.run([str(CLI),'info',str(OUT/'roundtrip.pptx')],cwd=ROOT,capture_output=True,encoding='utf8',errors='replace')
(OUT/'roundtrip-info.json').write_text(p.stdout,encoding='utf8')
try:
    require(p.returncode==0 and len(json.loads(p.stdout)['slides'])==2)
    RESULT.append(dict(id='P03-reopen-two-slides',status='PASS'))
except Exception as e:RESULT.append(dict(id='P03-reopen-two-slides',status='FAIL',error=str(e)))
p=subprocess.run([str(CLI),'info',str(OUT/'theme.deckcraft')],cwd=ROOT,capture_output=True,encoding='utf8',errors='replace')
(OUT/'theme-info.json').write_text(p.stdout,encoding='utf8')
try:
    require(p.returncode==0 and json.loads(p.stdout)['theme']=='Harbor')
    RESULT.append(dict(id='P04-saved-theme-Harbor',status='PASS'))
except Exception as e:RESULT.append(dict(id='P04-saved-theme-Harbor',status='FAIL',error=str(e)))
meta={'cli':str(CLI),'cli_sha256':hashlib.sha256(CLI.read_bytes()).hexdigest(),'desktop_sha256':hashlib.sha256((ROOT/'dist/VietSlide.exe').read_bytes()).hexdigest(),'scope':'Engine CLI smoke; does not certify GUI, actual IME, audible playback or two-monitor presentation.','results':RESULT}
(OUT/'smoke-results.json').write_text(json.dumps(meta,ensure_ascii=False,indent=2),encoding='utf8')
print(json.dumps(RESULT,ensure_ascii=False,indent=2))
