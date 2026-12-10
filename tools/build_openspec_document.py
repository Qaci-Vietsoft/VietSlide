"""Export the authoritative OpenSpec change; PDF is a companion, not a DOCX render."""
from pathlib import Path
import re, json, zipfile, hashlib
from xml.sax.saxutils import escape
from docx import Document
from docx.shared import Inches, Pt, RGBColor
from docx.oxml import OxmlElement
from docx.oxml.ns import qn
from docx.enum.text import WD_ALIGN_PARAGRAPH
from reportlab.platypus import SimpleDocTemplate, Paragraph, PageBreak
from reportlab.lib.styles import ParagraphStyle
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont
from pypdf import PdfReader
import pypdfium2 as pdfium

ROOT = Path('D:/VietSlide')
CHANGE = ROOT/'openspec/changes/vietslide-deckcraft-product-spec'
OUT = ROOT/'reports'
QA = OUT/'.qa/spec'
QA.mkdir(parents=True, exist_ok=True)
NAME = 'VietSlide_Dac_ta_OpenSpec_2026-12-08'
caps = [
 ('vietslide-platform', 'Nền tảng VietSlide'),
 ('vietslide-workspace', 'Workspace và Ribbon'),
 ('vietslide-slide-design', 'Tính năng 1: Slide, layout và theme'),
 ('vietslide-slide-content', 'Tính năng 2: Nội dung trên slide'),
 ('vietslide-presentation', 'Tính năng 3: Trình chiếu và Presenter'),
 ('vietslide-effects', 'Tính năng 4: Chuyển cảnh và hoạt ảnh'),
 ('vietslide-media', 'Tính năng 5: Video và âm thanh'),
 ('vietslide-file-io', 'Mở, lưu và xuất file'),
]
sources = [('proposal.md', 'Proposal'), ('design.md', 'Design')]
sources += [(f'specs/{cap}/spec.md', title) for cap,title in caps]
sources += [('tasks.md', 'Tasks')]
blocks = [
 ('title', 'VietSlide — Đặc tả OpenSpec'),
 ('p', 'Bản đề xuất ngày 08/12/2026. Nền DeckCraft, ưu tiên nghiệm thu Windows desktop.'),
 ('p', 'VietSlide kế thừa giao diện và engine DeckCraft để phát triển ứng dụng soạn thảo, trình chiếu tiếng Việt. Đặc tả này xác định hành vi cần đạt, cách triển khai và công việc kiểm chứng cho năm nhóm chức năng ban đầu.'),
 ('h1', 'Cách đọc bộ đặc tả'),
 ('bullet', 'Proposal: lý do, phạm vi và các capability.'),
 ('bullet', 'Design: quyết định kỹ thuật, bằng chứng hiện có và rủi ro.'),
 ('bullet', 'Specs: yêu cầu SHALL/MUST và scenario WHEN/THEN để nghiệm thu.'),
 ('bullet', 'Tasks: công việc triển khai có bước xác minh, chưa tự đánh dấu hoàn tất.'),
 ('p', 'SHALL/MUST biểu thị yêu cầu bắt buộc. WHEN mô tả tình huống; THEN mô tả kết quả phải quan sát được. ID VS-* nối yêu cầu với task và bằng chứng.'),
 ('p', 'Đây là đặc tả đích, không phải xác nhận mọi tính năng đã hoạt động. Nguồn chính là thư mục openspec/changes/vietslide-deckcraft-product-spec; bản Word/PDF được xuất từ cùng các artifact Markdown.'),
 ('p', 'Khung phương pháp: OpenSpec — https://openspec.dev/'),
 ('h1', 'Nội dung'),
]
for i,(_,title) in enumerate(sources,1): blocks.append(('bullet', f'{i}. {title}'))

for i,(rel,title) in enumerate(sources,1):
    if rel in ['proposal.md','design.md','tasks.md'] or rel==f'specs/{caps[0][0]}/spec.md':
        blocks.append(('break',''))
    blocks += [('h1', f'{i}. {title}'), ('small', f'Nguồn: {rel}')]
    lines=(CHANGE/rel).read_text(encoding='utf-8').splitlines()
    for line in lines:
        line=line.strip()
        if not line or line.startswith('# '): continue
        if line.startswith('#### '): kind,text='h4',line[5:]
        elif line.startswith('### '): kind,text='h3',line[4:]
        elif line.startswith('## '): kind,text='h2',line[3:]
        elif line.startswith('- [ ] '): kind,text='task','Chưa hoàn tất: '+line[6:]
        elif line.startswith('- '): kind,text='bullet',line[2:]
        else: kind,text='p',line
        blocks.append((kind,text))

def plain(s): return s.replace('**','').replace('`','')
def inline(s):
    s=escape(s).replace('`','')
    return re.sub(r'\*\*(.*?)\*\*',r'<b>\1</b>',s)

doc=Document()
sec=doc.sections[0]
sec.page_width=Inches(8.5);sec.page_height=Inches(11)
sec.top_margin=sec.bottom_margin=sec.left_margin=sec.right_margin=Inches(1)
for name in ['Normal','Title','Heading 1','Heading 2','Heading 3','Heading 4','List Bullet','Footer']:
    st=doc.styles[name]; st.font.name='Times New Roman';st.font.size=Pt(12);st.font.color.rgb=RGBColor(0,0,0)
    rf=st.element.get_or_add_rPr().find(qn('w:rFonts'))
    if rf is None: rf=OxmlElement('w:rFonts');st.element.get_or_add_rPr().insert(0,rf)
    for k in list(rf.attrib):
        if 'Theme' in k or 'theme' in k: del rf.attrib[k]
    for attr in ['ascii','hAnsi','eastAsia','cs']: rf.set(qn('w:'+attr),'Times New Roman')
    st.paragraph_format.line_spacing=1.1;st.paragraph_format.space_after=Pt(6)
for name,size in [('Title',18),('Heading 1',15),('Heading 2',14),('Heading 3',12),('Heading 4',12)]:
    st=doc.styles[name];st.font.size=Pt(size);st.font.bold=True;st.paragraph_format.keep_with_next=True
    st.paragraph_format.space_before=Pt(10 if name!='Title' else 0)
for b in doc.styles['Title'].element.xpath('./w:pPr/w:pBdr/w:bottom'): b.set(qn('w:val'),'nil')
for kind,text in blocks:
    if kind=='break': doc.add_page_break();continue
    style={'title':'Title','h1':'Heading 1','h2':'Heading 2','h3':'Heading 3','h4':'Heading 4','bullet':'List Bullet'}.get(kind,'Normal')
    p=doc.add_paragraph(style=style)
    if text.startswith('Khung phương pháp:'):
        p.add_run('Khung phương pháp: ')
        h=OxmlElement('w:hyperlink');h.set(qn('r:id'),doc.part.relate_to('https://openspec.dev/','http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink',is_external=True))
        r=OxmlElement('w:r');t=OxmlElement('w:t');t.text='OpenSpec';r.append(t);h.append(r);p._p.append(h)
        continue
    for part in re.split(r'(\*\*.*?\*\*)',text.replace('`','')):
        run=p.add_run(part[2:-2] if part.startswith('**') and part.endswith('**') else part)
        if part.startswith('**') and part.endswith('**'):run.bold=True
        if kind=='small':run.font.size=Pt(10.5)
    if kind=='task':p.paragraph_format.left_indent=Inches(.15)
    if text.startswith('**WHEN**') or kind=='small':p.paragraph_format.keep_with_next=True
footer=sec.footer.paragraphs[0];footer.alignment=WD_ALIGN_PARAGRAPH.CENTER
footer.add_run('VietSlide — Đặc tả đề xuất    ')
field=OxmlElement('w:fldSimple');field.set(qn('w:instr'),'PAGE');footer._p.append(field)
for r in footer.runs:r.font.size=Pt(10)
doc.core_properties.title='VietSlide — Đặc tả OpenSpec'
doc.core_properties.author='VietSlide'
doc.core_properties.subject='Proposal, design, requirements, scenarios và implementation tasks'
docx=OUT/(NAME+'.docx');doc.save(docx)

for key,file in [('TNR','times.ttf'),('TNR-Bold','timesbd.ttf'),('TNR-Italic','timesi.ttf'),('TNR-BoldItalic','timesbi.ttf')]:
    pdfmetrics.registerFont(TTFont(key,'C:/Windows/Fonts/'+file))
pdfmetrics.registerFontFamily('TNR',normal='TNR',bold='TNR-Bold',italic='TNR-Italic',boldItalic='TNR-BoldItalic')
styles={}
for kind,size,leading in [('title',18,21),('h1',15,18),('h2',14,16),('h3',12,14),('h4',12,14),('p',12,13.2),('bullet',12,13.2),('task',12,13.2),('small',10.5,12)]:
    heading=kind.startswith('h') or kind=='title'
    styles[kind]=ParagraphStyle(kind,fontName='TNR-Bold' if heading else 'TNR',fontSize=size,leading=leading,
       spaceAfter=6,spaceBefore=10 if heading else 0,keepWithNext=heading,
       leftIndent=12 if kind in ['bullet','task'] else 0)
story=[]
for kind,text in blocks:
    if kind=='break':story.append(PageBreak());continue
    para=Paragraph(inline(text),styles[kind],bulletText='–' if kind=='bullet' else None)
    if text.startswith('**WHEN**') or kind=='small':para.keepWithNext=True
    story.append(para)
def footer_pdf(c,d):
    c.setFont('TNR',10);c.drawCentredString(306,40,f'VietSlide — Đặc tả đề xuất    {d.page}')
pdf=OUT/(NAME+'.pdf')
SimpleDocTemplate(str(pdf),pagesize=(612,792),leftMargin=72,rightMargin=72,topMargin=72,bottomMargin=72,title='VietSlide — Đặc tả OpenSpec',author='VietSlide').build(story,onFirstPage=footer_pdf,onLaterPages=footer_pdf)

# Exact sources for handoff, without product source or private files.
with zipfile.ZipFile(OUT/(NAME+'_source.zip'),'w',zipfile.ZIP_DEFLATED) as z:
    for p in sorted(CHANGE.rglob('*')):
        if p.is_file(): z.write(p,p.relative_to(ROOT).as_posix())
    z.writestr('README.txt','VietSlide OpenSpec proposal, 2026-12-08.\nSource: openspec/changes/vietslide-deckcraft-product-spec/\nValidate in an initialized project: openspec validate vietslide-deckcraft-product-spec --strict --no-interactive\nPlanning only; tasks are not implementation completion claims.\n')

reader=PdfReader(pdf);pdf_text='\n'.join(p.extract_text() or '' for p in reader.pages)
doc_text='\n'.join(p.text for p in Document(docx).paragraphs)
spec_text='\n'.join((CHANGE/rel).read_text(encoding='utf8') for rel,_ in sources)
ids=re.findall(r'^### Requirement: (VS-[\w-]+)',spec_text,re.M)
tasks=re.findall(r'^- \[ \] (\d+\.\d+)',spec_text,re.M)
assert len(ids)==len(set(ids))
for rid in ids: assert rid in doc_text and rid in pdf_text, rid
assert 'https://openspec.dev/' in zipfile.ZipFile(docx).read('word/_rels/document.xml.rels').decode()
assert len(list(CHANGE.glob('specs/*/spec.md')))==8
assert not re.search(r'^- \[[xX]\]',(CHANGE/'tasks.md').read_text(encoding='utf8'),re.M)
qa={'requirements':len(ids),'scenarios':len(re.findall(r'^#### Scenario:',spec_text,re.M)), 'tasks':len(tasks),'pdf_pages':len(reader.pages),'source_sha256':{rel:hashlib.sha256((CHANGE/rel).read_bytes()).hexdigest() for rel,_ in sources},'docx_native_render':'not verified: bundled LibreOffice unavailable; companion PDF is independently authored from identical blocks'}
(QA/'checks.json').write_text(json.dumps(qa,ensure_ascii=False,indent=2),encoding='utf8')
document=pdfium.PdfDocument(str(pdf))
for i in range(len(document)):
    document[i].render(scale=1.5).to_pil().save(QA/f'page-{i+1:02}.png')
print(json.dumps(qa,ensure_ascii=False))
