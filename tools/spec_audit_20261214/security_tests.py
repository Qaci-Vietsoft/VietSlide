import sys
sys.argv=['security','NO-INITIAL-CASES']
from run_tests import *
import urllib.parse,http.client
FILTER.clear()
def phone():
    return urllib.parse.urlsplit(cmd('app.phoneControl',{'on':True,'address':'127.0.0.1','port':0})['url'])
def req(u,path,method='GET',body=None):
    c=http.client.HTTPConnection(u.hostname,u.port,timeout=5)
    try:
        c.request(method,path,body=body);r=c.getresponse();b=r.read();return r.status,b
    finally:c.close()
def p01():
    u=phone()
    try:
        status,body=req(u,'/wrong-token');check(status==403,'Không từ chối token sai');status,body=req(u,u.path);check(status==200 and b'<html' in body,'Không trả được trang remote');write('phone-token-test.json',{'wrongToken':403,'pairedPage':200,'bind':'127.0.0.1','realPhoneTested':False})
    finally:cmd('app.phoneControl',{'on':False})
test('P01','Phone HTTP: token sai bị chặn, trang ghép đôi hợp lệ',[30],'Phone control in LAN',p01)
def p02():
    u=phone()
    try:
        status,_=req(u,u.path+'/next','POST',b'');check(status==409,'Cho điều khiển khi chưa trình chiếu');C('slide.new',{'title':'Trang hai'});C('slide.go',{'index':0});U('show.start',{'presenter':False});time.sleep(.3);status,_=req(u,u.path+'/next','POST',b'');check(status==303,'Không nhận lệnh remote')
        for _ in range(40):
            time.sleep(.1);state=U('ui.inspect')
            if state['showing']['slide']==1:break
        check(state['showing']['slide']==1,'Remote nhận HTTP 303 nhưng không chuyển trang trong 4 giây')
        for action,field,expected in [('previous','slide',0),('black','blank','black'),('black','blank',None),('next','slide',1)]:
            status,_=req(u,u.path+'/'+action,'POST',b'');check(status==303,'Không nhận '+action)
            for _ in range(40):
                time.sleep(.1);state=U('ui.inspect')
                if state['showing'][field]==expected:break
            check(state['showing'][field]==expected,'Remote '+action+' không cập nhật '+field)
        write('phone-navigation.json',{'next':True,'previous':True,'blackOnOff':True,'transport':'loopback HTTP','realPhoneTested':False});snap('38-remote-after-next');U('show.end')
    finally:cmd('app.phoneControl',{'on':False})
test('P02','Phone HTTP: chuyển trang qua localhost có xác thực',[30],'Phone control in LAN',p02)
def d01():
    box();a=slide();context=C('ai.designContext',{'scope':'slide','notes':True});p={'version':2,'summary':'Bản nháp kiểm chứng','operations':[{'kind':'set_notes','slideId':a['id'],'text':'Ghi chú từ bản nháp v2'}]};r=C('ai.designPreview',{'contextId':context['contextId'],'plan':p});q=C('ai.designCheck',{'draftId':r['draftId']});write('design-local-qa.json',q);render=cmd('ai.designRender',{'draftId':r['draftId'],'slideId':a['id'],'width':640});write('design-render-metadata.json',{k:v for k,v in render.items() if k not in ('base64','data')});check(slide()==a,'Render/QA sửa tài liệu');C('ai.designApply',{'draftId':r['draftId']});check(slide()['notes']=='Ghi chú từ bản nháp v2','V2 không áp dụng');C('edit.undo');check(slide()==a,'V2 không Undo nguyên tử')
test('D01','Agent v2: local render/QA, apply và Undo, không gọi model',[12,13],'ai-slide-design',d01)
write('test-results.json',RESULT)
print('TOTAL',len(RESULT),'PASS',sum(r['status']=='PASS' for r in RESULT))
