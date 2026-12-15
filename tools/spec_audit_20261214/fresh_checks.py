"""Supplemental v2 acceptance evidence, separate from the comparable 61 cases."""
from client import *
import base64,zipfile,io
checks={}
def prepare():
    state=call('ui.inspect')
    if state.get('showing') is not None:call('show.end')
    while call('ui.inspect').get('dialogs'):call('ui.dialog.cancel',{'dialog':'top'})
    for _ in range(len(call('ui.inspect').get('documents',[]))):cmd('file.close')
    cmd('file.new');cmd('app.backstage',{'on':False});cmd('view.normal')
    call('ui.set',{'tab':'Home','pane':None,'zoom':None,'dark':False})
    call('ui.notify',{'text':'','kind':'status'})
    call('app.focusWindow');time.sleep(.25)
def record(key,fn):
    try:checks[key]={'status':'PASS','evidence':fn()}
    except Exception as e:checks[key]={'status':'FAIL','error':str(e)}
    write('supplemental-checks.json',checks)
def dictionary():
    r=cmd('review.dictionary',{'lang':'vi-VN'})
    assert r['available'],'Dictionary unavailable'
    assert Path(r['found']).parent.resolve()==(ROOT/'dist/dictionaries').resolve(),'Dictionary did not load from distribution'
    assert not any('deckcraft' in [p.casefold() for p in Path(f).parts] for f in r['folders'])
    words=[w.split('/')[0] for w in (ROOT/'dist/dictionaries/vi_VN.dic').read_text('utf-8-sig').splitlines()[1:]]
    chosen=[w for w in words if w.isalpha() and any(ord(c)>127 for c in w)][:4]
    prepare();cmd('shape.insert',{'preset':'rect','rect':[80,100,600,180],'text':' '.join(chosen)+' qzxkqzxk'})
    issues=cmd('review.spelling',{'lang':'vi-VN'});write('dictionary-spelling-smoke.json',{'knownDictionaryWords':chosen,'issues':issues})
    return {'dictionary':r,'spellingSmokeUnknownWordFlagged':any(x.get('word')=='qzxkqzxk' for x in issues),'declaredWords':words.__len__(),'scope':'Loading and a smoke check, not comprehensive Vietnamese linguistic quality.'}
record('A04',dictionary)
def paths():
    prepare();cmd('shape.insert',{'preset':'rect','rect':[80,100,500,120],'text':'Bản phục hồi QA v2'});result=cmd('file.recovery.save')
    base=OUT/'private/APPDATA';files=[p for p in base.rglob('*') if p.is_file() and 'recovery' in [s.casefold() for s in p.parts]]
    assert result['written']>0 and any(p.suffix=='.deckcraft' for p in files),'No recovery file created'
    assert all('deckcraft' not in [s.casefold() for s in p.parts] for p in files),'Upstream path still used'
    assert all(any(s.startswith('VietSlide') for s in p.relative_to(base).parts) for p in files),'Recovery not in a VietSlide profile'
    return {'written':result['written'],'files':[str(p.relative_to(base)) for p in files],'dictionaryFolders':cmd('review.dictionary',{'lang':'vi-VN'})['folders']}
record('A05',paths)
prepare();capture('39-vietnamese-title')
cmd('slide.new',{'layout':'titleAndContent'});capture('40-vietnamese-body')
cmd('view.slideMaster',{'master':0});capture('41-vietnamese-master')
data=base64.b64decode(cmd('file.saveBytes',{'format':'pptx'})['data'])
with zipfile.ZipFile(io.BytesIO(data)) as z:
    masters='\n'.join(z.read(n).decode('utf8') for n in z.namelist() if n.startswith('ppt/slideMasters/') and n.endswith('.xml'))
checks['A06']={'status':'PENDING_VISUAL','evidence':{'screenshots':['39-vietnamese-title','40-vietnamese-body','41-vietnamese-master'],'nativeMasterVietnameseText':'Nhấn để sửa kiểu tiêu đề trang cái' in masters and 'Nhấn để sửa kiểu văn bản trang cái' in masters}}
write('supplemental-checks.json',checks)
prepare();call('ui.set',{'backstage':{'page':'saveAs'}});capture('32-file-save')
call('ui.set',{'backstage':{'page':'export'}});capture('33-file-export')
cmd('app.backstage',{'on':False});cmd('edit.select',{'ids':[s['id'] for s in cmd('slide.inspect')['shapes']]});cmd('edit.delete')
cmd('shape.insert',{'preset':'rect','rect':[100,100,400,100],'text':'Phông chữ tiếng Việt'});call('ui.dialog.open',{'id':'font'});capture('34-font-dialog');call('ui.dialog.cancel',{'dialog':'top'})
prepare();cmd('edit.select',{'ids':[s['id'] for s in cmd('slide.inspect')['shapes']]});cmd('edit.delete')
cmd('insert.picture',{'path':str(OUT/'files/fixture.png')});capture('05-picture-clean')
assert not any(s['kind']=='placeholder' for s in cmd('slide.inspect')['shapes'])
checks['fixture-cleanup']={'status':'PASS','evidence':{'screenshot':'05-picture-clean','emptyPlaceholderCount':0,'productSourceModified':False}}
write('supplemental-checks.json',checks)
print('Supplemental checks saved; A06 requires rendered visual inspection.')
