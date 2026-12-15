"""Local audit transport. Uses only a disposable QA process and synthetic files."""
import json, os, socket, subprocess, time, secrets, hashlib
from pathlib import Path
ROOT=Path('D:/VietSlide')
BASELINE_OUT=ROOT/'reports/spec-audit-2026-12-14'
OUT=Path(os.environ.get('VIETSLIDE_AUDIT_RUN_DIR',str(ROOT/'reports/spec-audit-2026-12-14-v2')))
EXPECTED_SHA256=os.environ.get('VIETSLIDE_AUDIT_EXPECTED_SHA256','25E2EAC6F3EFBD801F84E0257CA425240EED32AD2162097D9908F045CDB70080').upper()
OUT.mkdir(parents=True,exist_ok=True)
SESSION=OUT/'private/session.json'
def write(name,value):
    p=OUT/name;p.parent.mkdir(parents=True,exist_ok=True)
    p.write_text(json.dumps(value,ensure_ascii=False,indent=2),encoding='utf8')
def call(method,params=None):
    s=json.loads(SESSION.read_text())
    with socket.create_connection(('127.0.0.1',s['port']),timeout=10) as c:
        c.settimeout(65)
        f=c.makefile('rb')
        c.sendall((json.dumps({'id':0,'method':'auth','params':{'token':s['token']}})+'\n').encode())
        a=json.loads(f.readline());assert a['ok'],'Authentication rejected'
        c.sendall((json.dumps({'id':1,'method':method,'params':params or {}},ensure_ascii=False)+'\n').encode())
        r=json.loads(f.readline(100_000_000))
    if not r['ok']:raise RuntimeError(str(r.get('error')))
    return r.get('result')
def cmd(name,params=None):return call('engine.execute',{'command':name,'params':params or {}})
def capture(name):
    call('app.focusWindow')
    time.sleep(.15)
    r=call('ui.screenshot',{'path':str(OUT/'screenshots'/f'{name}.png')})
    write(f'screenshots/{name}.accessibility.json',call('ui.accessTree'))
    write(f'screenshots/{name}.state.json',call('ui.inspect'))
    return r
def launch():
    if SESSION.exists():raise RuntimeError('This audit directory already has a session; preserve it and select a new run directory before relaunching.')
    exe=Path(os.environ.get('VIETSLIDE_AUDIT_EXE',str(ROOT/'dist/VietSlide.exe')))
    digest=hashlib.sha256(exe.read_bytes()).hexdigest().upper()
    if digest!=EXPECTED_SHA256:raise RuntimeError('Distribution SHA-256 mismatch; audit refused.')
    dictionaries=[]
    for name in ('vi_VN.aff','vi_VN.dic','vi_VN.LICENSE.txt'):
        f=exe.parent/'dictionaries'/name
        dictionaries.append({'path':str(f),'bytes':f.stat().st_size,'sha256':hashlib.sha256(f.read_bytes()).hexdigest()})
    write('distribution-check.json',{'expectedSha256':EXPECTED_SHA256,'actualSha256':digest,'matched':True,'dictionaries':dictionaries})
    profile=OUT/'private';profile.mkdir(parents=True,exist_ok=True)
    owner=subprocess.check_output(['whoami'],text=True).strip()
    subprocess.run(['icacls',str(profile),'/inheritance:r','/grant:r',owner+':(OI)(CI)F'],check=True,capture_output=True)
    (OUT/'screenshots').mkdir(exist_ok=True)
    env=os.environ.copy()
    for k in list(env):
        if 'API_KEY' in k.upper() or k.startswith('DECKCRAFT_CONTROL') or k in ('VIETSLIDE_AI_KEY','RUST_LOG'):env.pop(k,None)
    for k in ('APPDATA','LOCALAPPDATA','TEMP','TMP'):
        env[k]=str(profile/k);Path(env[k]).mkdir(exist_ok=True)
    cfg=Path(env['APPDATA'])/'VietSlide-DeckBase';cfg.mkdir(exist_ok=True)
    (cfg/'config.toml').write_text('schema_version = 1\n[ui]\nlanguage = "vi"\n',encoding='utf8')
    with socket.socket() as s:s.bind(('127.0.0.1',0));port=s.getsockname()[1]
    token=secrets.token_hex(32);tf=profile/'control-token';tf.write_text(token)
    subprocess.run(['icacls',str(tf),'/inheritance:r','/grant:r',owner+':F'],check=True,capture_output=True)
    log=open(profile/'process.log','w',encoding='utf8')
    p=subprocess.Popen([str(exe),'--control',str(port),'--control-token-file',str(tf)],cwd=ROOT/'deckcraft-base',env=env,stdout=log,stderr=log)
    write('private/session.json',{'port':port,'token':token,'pid':p.pid})
    for _ in range(90):
        try:
            state=call('ui.inspect');break
        except (OSError,ValueError):time.sleep(.5)
    else:raise RuntimeError('QA application did not start')
    write('environment.json',{'exe':str(exe),'sha256':hashlib.sha256(exe.read_bytes()).hexdigest(),'source_commit':subprocess.check_output(['git','rev-parse','HEAD'],cwd=ROOT,text=True).strip(),'source_dirty':True,'time':time.strftime('%Y-%m-%d %H:%M:%S %z'),'pid':p.pid,'note':'Distribution binary, current source build equivalence not certified; isolated profile, no API credentials.'})
    write('commands.json',call('engine.commands'))
    write('initial-state.json',state)
    capture('00-start')
    print('QA process started; registry and initial screenshot saved.')
if __name__=='__main__':launch()
