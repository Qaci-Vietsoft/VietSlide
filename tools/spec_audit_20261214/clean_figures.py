"""Capture fitted object examples in an additional isolated QA profile; no product changes."""
from client import *
import shutil
MAIN=ROOT/'reports/spec-audit-2026-12-14-v2'
assert OUT==MAIN/'figure-capture','Use the dedicated figure-capture run directory'
launch()
receipts=[]
def c(name,params=None):
    r=cmd(name,params);receipts.append({'command':name,'params':params or {},'result':r});return r
def blank():
    for _ in range(len(call('ui.inspect')['documents'])):c('file.close')
    c('file.new');c('app.backstage',{'on':False});c('view.normal')
    call('ui.set',{'zoom':None,'pane':None,'tab':'Insert','dark':False})
    call('ui.notify',{'text':'','kind':'status'})
    shapes=c('slide.inspect')['shapes'];assert all(not s.get('text','').strip() for s in shapes)
    c('edit.select',{'ids':[s['id'] for s in shapes]});c('edit.delete')
    call('app.focusWindow');time.sleep(.25)
def photo(name):
    capture(name)
    for suffix in ('.png','.accessibility.json','.state.json'):
        shutil.copyfile(OUT/'screenshots'/(name+suffix),MAIN/'screenshots'/(name+suffix))
try:
    blank();c('insert.wordArt',{'text':'Chữ nghệ thuật Việt','style':1});photo('25-wordart-fit')
    blank();c('chart.pasteTsv',{'tsv':'Quý\tDoanh số\nQ1\t10\nQ2\t25','type':'column'});photo('26-tsv-chart-fit')
    blank();s=c('shape.insert',{'preset':'rect','rect':[80,110,300,110],'text':'Bài thuyết trình tiếng Việt'});c('insert.hyperlink',{'url':'https://example.org/qa'});c('shape.action',{'action':'next'});photo('24-link-action-fit')
    blank();c('insert.audio',{'path':str(MAIN/'files/fixture.wav')});photo('18-audio-fit')
    write('figure-receipts.json',receipts)
finally:
    call('app.quit',{'save':False});write('qa-shutdown.json',{'quitAcknowledged':True,'save':False})
print('Four fitted runtime figures captured; extra QA instance closed.')
