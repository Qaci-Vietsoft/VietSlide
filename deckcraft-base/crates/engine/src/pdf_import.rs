//! Opening a PDF: each page becomes a slide that shows the page as a picture.
//!
//! The pages are drawn by the PDF engine built into Windows (`Windows.Data.Pdf`). Other systems
//! have none VietSlide can call, so there opening one is an error that says so.
use crate::{EngineError, Result};
use deckcraft_model::Presentation;

/// Pages read from one file; the rest is reported as left out.
#[cfg(windows)]
const MAX_PAGES: u32 = 300;
/// Width or height in pixels of a drawn page, whichever is longer.
#[cfg(windows)]
const PAGE_PIXELS: f64 = 2000.0;
/// Bytes of page pictures kept from one file, so a long scan can't use up the memory.
#[cfg(windows)]
const MAX_PICTURE_BYTES: usize = 256 << 20;

pub fn sniff(bytes: &[u8]) -> bool {
    bytes.get(..1024.min(bytes.len())).is_some_and(|head| head.windows(5).any(|w| w == b"%PDF-"))
}

/// The slides for a PDF, and what the user should know about them.
#[cfg(windows)]
pub fn import(name: &str, bytes: &[u8]) -> Result<(Presentation, Vec<String>)> {
    // WinRT waits for the document; a thread of its own can't stall the window's message loop state.
    let pages = std::thread::scope(|scope| scope.spawn(|| draw_pages(bytes, MAX_PICTURE_BYTES)).join())
        .map_err(|_| EngineError::Other(format!("{name}: the PDF couldn't be read")))?;
    let (pages, total) = pages.map_err(|e| EngineError::Other(format!("{name}: the PDF couldn't be read ({})", e.message())))?;
    let opened = pages.len();
    let doc = to_slides(pages).ok_or_else(|| EngineError::Other(format!("{name}: the PDF has no pages")))?;
    let mut notes = vec!["Each PDF page was opened as a picture, so its text can't be edited".to_string()];
    if opened < total as usize {
        notes.insert(0, format!("The PDF is too large; only its first pages were opened: {opened}/{total}"));
    }
    Ok((doc, notes))
}

#[cfg(not(windows))]
pub fn import(name: &str, _bytes: &[u8]) -> Result<(Presentation, Vec<String>)> {
    Err(EngineError::Other(format!("{name}: opening PDF files works on Windows only")))
}

/// A page's size in points and its PNG picture.
#[cfg(windows)]
type Page = (f64, f64, Vec<u8>);

/// The first pages, up to `MAX_PAGES` and the one that takes the pictures past `max_bytes`, and how
/// many the file has.
#[cfg(windows)]
fn draw_pages(bytes: &[u8], max_bytes: usize) -> windows::core::Result<(Vec<Page>, u32)> {
    use windows::Data::Pdf::{PdfDocument, PdfPageRenderOptions};
    use windows::Storage::Streams::{DataReader, DataWriter, InMemoryRandomAccessStream};
    let stream = InMemoryRandomAccessStream::new()?;
    let writer = DataWriter::CreateDataWriter(&stream)?;
    writer.WriteBytes(bytes)?;
    writer.StoreAsync()?.join()?;
    writer.DetachStream()?;
    stream.Seek(0)?;
    let pdf = PdfDocument::LoadFromStreamAsync(&stream)?.join()?;
    let total = pdf.PageCount()?;
    let mut pages = Vec::new();
    let mut kept: usize = 0;
    for index in 0..total.min(MAX_PAGES) {
        let page = pdf.GetPage(index)?;
        // The size is in 1/96 inch.
        let size = page.Size()?;
        let (w, h) = (f64::from(size.Width).max(1.0), f64::from(size.Height).max(1.0));
        let options = PdfPageRenderOptions::new()?;
        options.SetDestinationWidth((w * PAGE_PIXELS / w.max(h)).round().max(1.0) as u32)?;
        options.SetDestinationHeight((h * PAGE_PIXELS / w.max(h)).round().max(1.0) as u32)?;
        let out = InMemoryRandomAccessStream::new()?;
        page.RenderWithOptionsToStreamAsync(&out, &options)?.join()?;
        let length = u32::try_from(out.Size()?).unwrap_or(0);
        // The first page always opens, for the slide size; after it, a page that would pass the limit is left out
        // before its bytes are read into memory.
        if !pages.is_empty() && kept.saturating_add(length as usize) > max_bytes {
            break;
        }
        let reader = DataReader::CreateDataReader(&out.GetInputStreamAt(0)?)?;
        reader.LoadAsync(length)?.join()?;
        let mut png = vec![0; length as usize];
        reader.ReadBytes(&mut png)?;
        kept += png.len();
        pages.push((w * 0.75, h * 0.75, png));
    }
    Ok((pages, total))
}

/// The first page sets the slide size; a page of another shape is centred on its slide.
#[cfg(windows)]
fn to_slides(pages: Vec<Page>) -> Option<Presentation> {
    use deckcraft_geom::{Size, Xfrm};
    use deckcraft_model::style::PictureFill;
    use deckcraft_model::{LayoutType, Shape, ShapeId, ShapeKind, defaults};
    let (w, h) = pages.first().map(|(w, h, _)| (*w, *h))?;
    // Slides may be 1 to 56 inches a side; a page outside that keeps its proportions.
    let fit = (4032.0 / w.max(h)).min(1.0).max(72.0 / w.min(h));
    let size = Size::new((w * fit).min(4032.0), (h * fit).min(4032.0));
    let mut doc = defaults::blank_presentation(size, Default::default(), false);
    let layout = defaults::layout_of_kind(&doc, LayoutType::Blank)?;
    for (index, (w, h, png)) in pages.into_iter().enumerate() {
        let name = format!("PDF page {}", index + 1);
        let media = doc.add_media(&format!("{name}.png"), "image/png", png)?;
        let mut slide = defaults::new_slide(&mut doc, layout)?;
        let scale = (size.width / w).min(size.height / h);
        let (w, h) = (w * scale, h * scale);
        slide.shapes = vec![Shape {
            id: ShapeId(doc.alloc_id()?),
            name: name.clone(),
            descr: name,
            xfrm: Some(Xfrm::new((size.width - w) / 2.0, (size.height - h) / 2.0, w, h)),
            kind: ShapeKind::Picture { fill: PictureFill { media, ..Default::default() } },
            ..Default::default()
        }];
        doc.slides.push(std::sync::Arc::new(slide));
    }
    Some(doc)
}

#[cfg(all(test, windows))]
mod tests {
    use serde_json::json;

    use crate::Session;

    #[test]
    fn a_pdf_opens_as_one_picture_slide_per_page() {
        let mut s = Session::new();
        s.execute("file.new", &json!({"template": "Briefing"})).unwrap();
        let (slides, size) = (s.active().unwrap().doc.slides.len(), s.active().unwrap().doc.slide_size);
        let pdf = crate::cmd::file::save_bytes(&s.active().unwrap().doc, "pdf").unwrap();
        let loaded = crate::cmd::file::loaded_file("deck.pdf", &pdf).unwrap();
        assert!(!loaded.native, "Save must not write slides over the PDF");
        assert!(loaded.damaged.warnings.iter().any(|w| w.contains("can't be edited")));
        assert_eq!(loaded.doc.slides.len(), slides);
        assert!((loaded.doc.slide_size.width / loaded.doc.slide_size.height - size.width / size.height).abs() < 0.01);
        // The page's colours are there: Briefing opens on a dark slide.
        let image = deckcraft_render::render_slide(&loaded.doc, 0, &deckcraft_render::RenderOpts { scale: 0.1, ..Default::default() });
        assert!(image.pixel(3, 3)[..3].iter().all(|c| *c < 120), "{:?}", image.pixel(3, 3));
        // Pictures past the byte limit stop the reading; the page count still tells what is missing.
        let (all, total) = super::draw_pages(&pdf, usize::MAX).unwrap();
        assert_eq!((all.len(), total as usize), (slides, slides));
        assert!(slides > 1);
        let (some, total) = super::draw_pages(&pdf, 1).unwrap();
        assert_eq!((some.len(), total as usize), (1, slides));
        // A page that would take the total past the limit is left out, even when the total is exactly the limit.
        let first = all[0].2.len();
        let (exact, _) = super::draw_pages(&pdf, first).unwrap();
        assert_eq!(exact.len(), 1, "a second page of {} bytes goes past {first}", all[1].2.len());
        assert!(crate::cmd::file::loaded_file("broken.pdf", b"%PDF-1.7 broken").is_err());
    }
}
