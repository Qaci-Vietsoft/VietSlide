"""Final structural/text checks, complementing rendered-page visual review."""
from client import ROOT,OUT,write
from pypdf import PdfReader
import json,re,hashlib
pdf=ROOT/'output/pdf/VietSlide-Bao-cao-kiem-chung-2026-12-14-v2.pdf'
r=PdfReader(pdf);text='\n'.join(page.extract_text() or '' for page in r.pages)
requirements=json.loads((OUT/'requirements.json').read_text('utf8'))
results=json.loads((OUT/'test-results.json').read_text('utf8'))
assert len({x['id'] for x in results})==len(results)
assert all(re.search(r'\b'+x['id']+r'\b',text) for x in requirements),'Requirement missing in PDF'
assert all(re.search(r'\b'+x['id']+r'\b',text) for x in results),'Test missing in PDF'
assert '\ufffd' not in text,'Replacement glyph in PDF'
assert not re.search(r'AIza[0-9A-Za-z_-]{30,}|sk-[A-Za-z0-9]{24,}',text),'Secret-looking data'
assert all(len(page.extract_text() or '')>120 for page in r.pages),'Blank/orphan page'
assert 'Đang chạy hoặc không hoàn tất' not in text,'Source suite status is still unresolved'
assert len(r.outline)>=8,'Missing report navigation'
assert all(float(p.mediabox.width)>0 and float(p.mediabox.height)>0 for p in r.pages)
links=[]
for page in r.pages:
    for a in page.get('/Annots',[]):
        d=a.get_object().get('/A',{});u=d.get('/URI')
        if u:links.append(str(u))
assert len(set(links))>=7,'Repository source links missing'
write('pdf-validation.json',{'pages':len(r.pages),'bytes':pdf.stat().st_size,'sha256':hashlib.sha256(pdf.read_bytes()).hexdigest(),'requirementsPresent':len(requirements),'testsPresent':len(results),'repoLinks':sorted(set(links)),'textExtraction':True,'replacementGlyph':False,'secretPatternDetected':False,'validPageBoxes':True,'outline':True,'renderedVisualReview':'See pdf-final-review/ and final-review contact sheets; visual clipping inspection is separate, not a measured character-bound check.'})
print('PDF VALIDATED',len(r.pages),'pages;',len(results),'tests;',len(requirements),'requirements')
