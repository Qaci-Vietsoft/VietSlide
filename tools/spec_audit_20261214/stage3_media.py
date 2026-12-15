"""Fresh native media QA with synthetic slides/audio. Never opens a mic or capture picker."""
from client import *
import io, math, struct, wave
checks=[]
def expect_error(command,params=None):
    try:cmd(command,params)
    except RuntimeError:return
    raise AssertionError(command+' should fail')
def wait_video(timeout=60):
    deadline=time.monotonic()+timeout
    while time.monotonic()<deadline:
        value=cmd('app.video.status')
        if not value.get('running'):return value
        time.sleep(.1)
    raise TimeoutError('Native video job did not finish')
try:
    cmd('file.new',{'blank':True});cmd('app.backstage',{'on':False})
    state=cmd('app.narration.status');assert state['available'] and not state['recording']
    expect_error('app.narration.start');expect_error('app.screen.start');checks.append('mic/screen consent guards reject missing consent')
    cmd('view.tab',{'tab':'Record'});time.sleep(.2)
    tree=call('ui.accessTree')
    for label in ('Thu âm','Xuất MP4','Quay màn hình'):
        assert label in str(tree),'Missing control: '+label
    capture('01-media-record-controls');checks.append('localized native controls and access tree')
    devices=cmd('app.narration.devices');write('device-count.json',{'count':len(devices.get('devices',[])),'opened':False})
    stream=io.BytesIO()
    with wave.open(stream,'wb') as w:
        w.setnchannels(1);w.setsampwidth(2);w.setframerate(48000)
        w.writeframes(b''.join(struct.pack('<h',int(math.sin(i*2*math.pi*440/48000)*10000)) for i in range(48000)))
    import base64
    cmd('insert.audio',{'name':'synthetic-tone.wav','data':base64.b64encode(stream.getvalue()).decode(),'autoplay':True,'hide':True,'narration':True})
    before=cmd('file.info');target=OUT/'synthetic-slides.mp4'
    result=cmd('file.exportVideo',{'path':str(target),'width':320,'fps':10,'secondsPerSlide':3});assert result['started']
    capture('02-mp4-progress')
    result=wait_video();assert result.get('success'),result
    data=target.read_bytes();assert b'ftyp' in data and b'vide' in data and b'soun' in data
    checks.append('native MP4 contains video/audio and job completes')
    digest=hashlib.sha256(data).hexdigest();expect_error('file.exportVideo',{'path':str(target)})
    assert hashlib.sha256(target.read_bytes()).hexdigest()==digest;checks.append('existing output preserved')
    cancelled=OUT/'cancelled.mp4'
    cmd('file.exportVideo',{'path':str(cancelled),'width':320,'secondsPerSlide':10});cmd('app.video.cancel')
    result=wait_video();assert not result.get('success') and not cancelled.exists(),result
    assert cmd('file.info')==before;checks.append('cancel publishes no output and export never edits the deck')
    capture('03-media-complete')
    write('media-runtime.json',{'status':'PASS','checks':checks,'mp4':{'path':str(target),'bytes':len(data),'sha256':digest},'realMicrophoneOpened':False,'screenCaptureOpened':False,'manualRequired':['real microphone device/permissions','Windows capture picker and chosen window']})
    print('Native media runtime: PASS; no real mic/screen capture')
except Exception as error:
    write('media-runtime.json',{'status':'FAIL','checks':checks,'error':str(error),'realMicrophoneOpened':False,'screenCaptureOpened':False})
    raise
finally:
    try:cmd('app.video.cancel');wait_video(20)
    except Exception:pass
    try:call('app.quit',{'save':False})
    except Exception:pass
