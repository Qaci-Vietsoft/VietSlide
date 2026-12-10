from pathlib import Path
from xml.sax.saxutils import escape
from docx import Document
from docx.shared import Inches, Pt, RGBColor
from docx.oxml import OxmlElement
from docx.oxml.ns import qn
from docx.enum.text import WD_ALIGN_PARAGRAPH
from docx.enum.table import WD_TABLE_ALIGNMENT, WD_CELL_VERTICAL_ALIGNMENT
from reportlab.platypus import SimpleDocTemplate, Paragraph, Table, TableStyle, Spacer, PageBreak
from reportlab.lib.styles import ParagraphStyle
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.lib import colors
from reportlab.lib.enums import TA_LEFT

OUT = Path('D:/VietSlide/reports')
OUT.mkdir(parents=True, exist_ok=True)
name = 'VietSlide_Bao_cao_tien_do_2026-12-08'
blocks = [
('title', 'VietSlide — Báo cáo tiến độ'),
('meta', 'Cập nhật ngày 08/12/2026. Tài liệu trình bày ngắn, bản phát triển.'),
('h', '1. Mục tiêu và hướng triển khai'),
('p', 'VietSlide là ứng dụng desktop để soạn thảo và trình chiếu slide, hướng tới trải nghiệm quen thuộc và hỗ trợ tốt nội dung tiếng Việt.'),
('p', 'Dự án đã chọn DeckCraft làm nền để tái sử dụng nguyên frontend, Ribbon và engine. Phần VietSlide hiện bổ sung gồm tên/icon riêng, tách cấu hình và recovery, khóa cập nhật tự động và tự gắn agent của upstream. Mã PoC cũ vẫn được giữ để đối chiếu.'),
('h', '2. Cấu trúc xử lý'),
('p', 'Thao tác trên Ribbon → command → Session/model → kết xuất lên màn hình hoặc lưu/xuất tệp.'),
('table', [
['Nhóm trách nhiệm', 'Vai trò'],
['Giao diện', 'Ribbon, canvas, menu và hộp thoại; dùng frontend egui của DeckCraft.'],
['Engine và model', 'Xử lý lệnh, trạng thái tài liệu và Undo/Redo; dữ liệu nằm trong Session/model.'],
['Kết xuất và tệp', 'Render nội dung; đọc/ghi PPTX, định dạng native và xuất PDF.'],
]),
('h', '3. Kết quả và giới hạn hiện tại'),
('table', [
['Hạng mục', 'Trạng thái có bằng chứng'],
['Ứng dụng', 'Đã build và mở trang Start; tên và thông tin executable là VietSlide 0.20.0.'],
['Luồng lõi qua CLI', 'Tạo 2 slide; chữ Việt đậm/nghiêng; Undo/Redo; lưu/mở lại PPTX qua native; xuất PDF 2 trang đều qua.'],
['Kiểm tra nguồn', 'fmt và Clippy desktop/UI qua; kiểm tra 59 asset, 19 crate qua; 17 test profile liên quan và 1 test định danh qua.'],
['Phần còn thiếu', 'Chưa kiểm tra đủ thao tác GUI và độ khớp Ribbon; chưa xác nhận toàn bộ tính năng, IME thực, media và nhiều màn hình.'],
]),
('break', ''),
('h', '4. OpenSpec và công việc tiếp theo'),
('p', 'OpenSpec đã có trong dự án, nhưng vẫn mô tả kiến trúc PoC cũ. Cần cập nhật theo nền DeckCraft trước khi tiếp tục dùng làm kế hoạch triển khai và nghiệm thu.'),
('table', [
['Change đang theo dõi', 'Checklist nền cũ'],
['Nền tảng editor (Phase 0)', '19/27 task hoàn tất'],
['Chức năng PowerPoint 2016', '13/85 task hoàn tất'],
]),
('note', 'Các số trên không phải tỷ lệ hoàn thành của nền DeckCraft mới. Không dùng số lượng tab hoặc nút có sẵn để kết luận chức năng đã hoàn tất.'),
('bullet', 'Đồng bộ OpenSpec: kiến trúc mới, phần kế thừa và phần VietSlide cần phát triển.'),
('bullet', 'Rà luồng GUI: tạo bài, sửa chữ/hình, Undo/Redo, lưu/mở, trình chiếu và xuất PDF.'),
('bullet', 'Lập ma trận đã kiểm chứng, làm một phần và chưa làm; ưu tiên độ ổn định trước các tính năng AI.'),
('h', '5. Kịch bản đọc ngắn'),
('p', '“Hiện tại, em đang phát triển VietSlide, một ứng dụng soạn thảo và trình chiếu slide. Sau khi thử tự xây giao diện, em đã chuyển sang dùng DeckCraft làm nền để tái sử dụng đồng bộ thanh công cụ và phần xử lý sẵn có.'),
('p', 'Phần kế thừa gồm frontend, Ribbon và engine của DeckCraft. Phần VietSlide đã bổ sung là nhận diện riêng, tách dữ liệu cấu hình và recovery, đồng thời khóa các cơ chế cập nhật và tự gắn agent của upstream.'),
('p', 'Về tiến độ, bản mới đã build và mở được. Các luồng tạo slide, chữ tiếng Việt đậm/nghiêng, Undo/Redo, lưu rồi mở lại PPTX và xuất PDF đã được kiểm tra qua CLI. Em chưa kết luận mọi nút trên giao diện hoặc toàn bộ chức năng PowerPoint đều hoạt động.'),
('p', 'Dự án đã có OpenSpec, nhưng tài liệu vẫn theo nền cũ. Bước tiếp theo là đồng bộ spec với kiến trúc mới, kiểm tra các thao tác GUI và ghi rõ chức năng nào đã được xác thực. Mục tiêu trước mắt là có một bản cơ bản ổn định để demo và review.”'),
('source', 'Đối chiếu: docs/DECKBASE_MIGRATION.md; openspec list --json ngày 08/12/2026. Nguồn kế thừa: DeckCraft, revision 27dd4570b7e34c4479d46fe5371df72c17aa83a7.'),
]

doc = Document()
sec = doc.sections[0]
sec.page_width, sec.page_height = Inches(8.5), Inches(11)
sec.top_margin = sec.bottom_margin = sec.left_margin = sec.right_margin = Inches(1)
for key in ['Normal', 'Title', 'Heading 1', 'Heading 2', 'List Bullet', 'Footer']:
    st = doc.styles[key]
    st.font.name = 'Times New Roman'
    st.font.color.rgb = RGBColor(0, 0, 0)
    st.font.size = Pt(12)
    rpr = st.element.get_or_add_rPr()
    rf = rpr.find(qn('w:rFonts'))
    if rf is None:
        rf = OxmlElement('w:rFonts'); rpr.insert(0, rf)
    for attr in ['asciiTheme','hAnsiTheme','eastAsiaTheme','cstheme']:
        rf.attrib.pop(qn('w:'+attr), None)
    for attr in ['ascii','hAnsi','eastAsia','cs']:
        rf.set(qn('w:'+attr), 'Times New Roman')
    st.paragraph_format.line_spacing = 1.1
    st.paragraph_format.space_after = Pt(6)
doc.styles['Title'].font.size = Pt(18)
doc.styles['Title'].paragraph_format.space_after = Pt(6)
for border in doc.styles['Title'].element.xpath('./w:pPr/w:pBdr/w:bottom'):
    border.set(qn('w:val'),'nil')
doc.styles['Heading 1'].font.size = Pt(15)
doc.styles['Heading 1'].paragraph_format.space_before = Pt(10)
doc.styles['Heading 1'].paragraph_format.space_after = Pt(5)
doc.styles['Heading 1'].paragraph_format.keep_with_next = True
for kind, value in blocks:
    if kind == 'break':
        doc.add_page_break(); continue
    if kind == 'table':
        table = doc.add_table(rows=0, cols=2)
        table.alignment = WD_TABLE_ALIGNMENT.CENTER
        table.autofit = False
        widths = [1.75, 4.75]
        for col, w in zip(table.columns, widths): col.width = Inches(w)
        props = table._tbl.tblPr
        borders = OxmlElement('w:tblBorders')
        for edge in ['top','left','bottom','right','insideH','insideV']:
            e = OxmlElement('w:'+edge); e.set(qn('w:val'),'single');e.set(qn('w:sz'),'4');e.set(qn('w:color'),'D9D9D9');borders.append(e)
        props.append(borders)
        margins = OxmlElement('w:tblCellMar')
        for edge in ['top','bottom','left','right']:
            e=OxmlElement('w:'+edge);e.set(qn('w:w'),'70');e.set(qn('w:type'),'dxa');margins.append(e)
        props.append(margins)
        for i, vals in enumerate(value):
            row=table.add_row(); row._tr.get_or_add_trPr().append(OxmlElement('w:cantSplit'))
            if i==0: row._tr.get_or_add_trPr().append(OxmlElement('w:tblHeader'))
            for j, text in enumerate(vals):
                cell=row.cells[j];cell.width=Inches(widths[j]);cell.vertical_alignment=WD_CELL_VERTICAL_ALIGNMENT.TOP
                p=cell.paragraphs[0];p.paragraph_format.space_after=Pt(2);p.paragraph_format.line_spacing=1.05
                run=p.add_run(text);run.font.size=Pt(11)
                if i==0:
                    run.bold=True
                    sh=OxmlElement('w:shd');sh.set(qn('w:fill'),'F0F0F0');cell._tc.get_or_add_tcPr().append(sh)
        doc.add_paragraph().paragraph_format.space_after=Pt(0)
        continue
    st={'title':'Title','h':'Heading 1','bullet':'List Bullet'}.get(kind,'Normal')
    if kind == 'p' and value.startswith('Dự án đã chọn DeckCraft'):
        p=doc.add_paragraph(style=st)
        before, after = value.split('DeckCraft', 1)
        p.add_run(before)
        hyperlink=OxmlElement('w:hyperlink')
        rid=doc.part.relate_to('https://github.com/storytold/deckcraft/tree/27dd4570b7e34c4479d46fe5371df72c17aa83a7','http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink',is_external=True)
        hyperlink.set(qn('r:id'),rid)
        r=OxmlElement('w:r');rp=OxmlElement('w:rPr');color=OxmlElement('w:color');color.set(qn('w:val'),'0563C1');rp.append(color);r.append(rp)
        t=OxmlElement('w:t');t.text='DeckCraft';r.append(t);hyperlink.append(r);p._p.append(hyperlink)
        p.add_run(after)
    else:
        p=doc.add_paragraph(value,st)
    if kind in ['meta','note','source']:
        for r in p.runs:r.font.size=Pt(10.5)
    if kind=='source':p.paragraph_format.space_before=Pt(6)
footer=sec.footer.paragraphs[0];footer.alignment=WD_ALIGN_PARAGRAPH.CENTER
footer.add_run('VietSlide — Bản phát triển    ')
f=OxmlElement('w:fldSimple');f.set(qn('w:instr'),'PAGE');footer._p.append(f)
for r in footer.runs:r.font.size=Pt(10)
doc.core_properties.title='VietSlide — Báo cáo tiến độ'
doc.core_properties.subject='Trình bày tiến độ và chuyển nền DeckCraft'
doc.core_properties.author='VietSlide'
doc.save(OUT/(name+'.docx'))

# A companion PDF from the same structured text, not a claimed DOCX render.
fonts=Path('C:/Windows/Fonts')
for key,file in [('TNR','times.ttf'),('TNR-Bold','timesbd.ttf'),('TNR-Italic','timesi.ttf')]:
    pdfmetrics.registerFont(TTFont(key,str(fonts/file)))
styles={
 'title':ParagraphStyle('title',fontName='TNR-Bold',fontSize=18,leading=21,spaceAfter=7),
 'h':ParagraphStyle('h',fontName='TNR-Bold',fontSize=15,leading=18,spaceBefore=10,spaceAfter=5,keepWithNext=True),
 'p':ParagraphStyle('p',fontName='TNR',fontSize=12,leading=13.2,spaceAfter=6),
 'small':ParagraphStyle('small',fontName='TNR',fontSize=10.5,leading=12,spaceAfter=6),
 'cell':ParagraphStyle('cell',fontName='TNR',fontSize=11,leading=12),
 'headcell':ParagraphStyle('headcell',fontName='TNR-Bold',fontSize=11,leading=12),
 'bullet':ParagraphStyle('bullet',fontName='TNR',fontSize=12,leading=13.2,leftIndent=12,firstLineIndent=-9,spaceAfter=4),
}
story=[]
for kind,value in blocks:
    if kind=='break':story.append(PageBreak());continue
    if kind=='table':
        rows=[[Paragraph(escape(text),styles['headcell' if i==0 else 'cell']) for text in vals] for i,vals in enumerate(value)]
        table=Table(rows,colWidths=[126,342],repeatRows=1,hAlign='LEFT')
        table.setStyle(TableStyle([('GRID',(0,0),(-1,-1),.5,colors.HexColor('#D9D9D9')),('BACKGROUND',(0,0),(-1,0),colors.HexColor('#F0F0F0')),('VALIGN',(0,0),(-1,-1),'TOP'),('TOPPADDING',(0,0),(-1,-1),4),('BOTTOMPADDING',(0,0),(-1,-1),4)]))
        story.extend([table,Spacer(1,5)]);continue
    key=kind if kind in styles else 'small' if kind in ['meta','note','source'] else 'p'
    text=escape(value)
    if kind=='bullet':text='– '+text
    story.append(Paragraph(text,styles[key]))
def page_num(c,d):
    c.setFont('TNR',10);c.drawCentredString(306,40,f'VietSlide — Bản phát triển    {d.page}')
SimpleDocTemplate(str(OUT/(name+'.pdf')),pagesize=(612,792),leftMargin=72,rightMargin=72,topMargin=72,bottomMargin=72,title='VietSlide — Báo cáo tiến độ',author='VietSlide').build(story,onFirstPage=page_num,onLaterPages=page_num)
print(OUT/(name+'.docx'));print(OUT/(name+'.pdf'))
