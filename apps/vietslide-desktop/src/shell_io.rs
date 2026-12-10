use crate::app::VietSlideApp;
use engine::{Command, EditorSession, PresentationSession};
use model::{
    AffineTransform, ColorToken, ElementKind, ImageElement, ImageFormat, RectangleElement,
    TextElement, ThemeColorSlot,
};
use std::path::PathBuf;

#[derive(Clone)]
pub(super) enum Pending {
    New,
    Open(Option<PathBuf>),
    Quit,
}

pub(super) fn blank_session() -> EditorSession {
    let mut deck = model::Deck::new_default();
    #[cfg(target_os = "windows")]
    {
        deck.theme.heading_font = "Segoe UI".into();
        deck.theme.body_font = "Segoe UI".into();
    }
    EditorSession::from_deck(deck).unwrap_or_else(|_| EditorSession::new_blank())
}

fn recent_file() -> Option<PathBuf> {
    #[cfg(test)]
    return Some(
        std::env::temp_dir()
            .join(format!("vietslide-recent-tests-{}", std::process::id()))
            .join("recent.json"),
    );
    #[cfg(not(test))]
    std::env::var_os("LOCALAPPDATA").map(|p| PathBuf::from(p).join("VietSlide").join("recent.json"))
}
pub(super) fn load_recent() -> Vec<PathBuf> {
    recent_file()
        .and_then(|p| std::fs::read(p).ok())
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}
impl VietSlideApp {
    pub(super) fn run_command(&mut self, cmd: Command) {
        self.canvas.key_escape(&mut self.session);
        if let Err(e) = self.session.execute(cmd) {
            self.message = Some(e.to_string());
        }
    }
    pub(super) fn remember(&mut self, path: PathBuf) {
        self.recent.retain(|p| p != &path);
        self.recent.insert(0, path);
        self.recent.truncate(12);
        if let Some(file) = recent_file() {
            let result = (|| -> Result<(), Box<dyn std::error::Error>> {
                if let Some(parent) = file.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                std::fs::write(file, serde_json::to_vec(&self.recent)?)?;
                Ok(())
            })();
            if let Err(e) = result {
                self.message = Some(format!("Không lưu được danh sách gần đây: {e}"));
            }
        }
    }
    pub(super) fn request(&mut self, pending: Pending) {
        if self.session.is_dirty() && self.has_document {
            self.pending = Some(pending);
        } else {
            self.proceed(pending);
        }
    }
    fn proceed(&mut self, pending: Pending) {
        match pending {
            Pending::New => {
                self.finish_text();
                self.canvas = crate::canvas::CanvasController::new();
                self.render_cache.borrow_mut().slides.clear();
                self.render_cache.borrow_mut().revision = None;
                self.session = blank_session();
                self.presentation = PresentationSession::new(&self.session);
                self.original = None;
                self.path = None;
                self.edit_text = None;
                self.text_bridge = None;
                self.textures.clear();
                self.home = false;
                self.has_document = true;
            }
            Pending::Open(path) => self.open_document(path),
            Pending::Quit => {}
        }
    }
    pub(super) fn load_textures(&mut self, ctx: &egui::Context) {
        for id in self.session.deck().assets.ids() {
            if self.textures.contains_key(&id) {
                continue;
            }
            if let Some(asset) = self.session.deck().assets.get(id)
                && let Ok(img) = pptx::image::load_from_memory(&asset.bytes)
            {
                let rgba = img.to_rgba8();
                let color = egui::ColorImage::from_rgba_unmultiplied(
                    [rgba.width() as usize, rgba.height() as usize],
                    rgba.as_raw(),
                );
                self.textures.insert(
                    id,
                    ctx.load_texture(
                        format!("asset-{}", id.0),
                        color,
                        egui::TextureOptions::LINEAR,
                    ),
                );
            }
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    fn open_document(&mut self, path: Option<PathBuf>) {
        let Some(path) = path.or_else(|| {
            rfd::FileDialog::new()
                .add_filter("PowerPoint", &["pptx"])
                .pick_file()
        }) else {
            return;
        };
        self.open_path(path);
    }
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn open_path(&mut self, path: PathBuf) {
        let result = (|| -> Result<_, Box<dyn std::error::Error>> {
            let doc =
                pptx::open_pptx_bytes(&std::fs::read(&path)?, pptx::PackageLimits::default())?;
            let session = EditorSession::from_deck(doc.deck.clone())?;
            Ok((doc, session))
        })();
        match result {
            Ok((doc, session)) => {
                self.finish_text();
                self.canvas = crate::canvas::CanvasController::new();
                self.render_cache.borrow_mut().slides.clear();
                self.render_cache.borrow_mut().revision = None;
                self.session = session;
                self.original = Some(doc);
                self.path = Some(path.clone());
                self.presentation = PresentationSession::new(&self.session);
                self.text_bridge = None;
                self.edit_text = None;
                self.textures.clear();
                self.home = false;
                self.has_document = true;
                self.remember(path);
            }
            Err(e) => self.message = Some(format!("Không mở được bài: {e}")),
        }
    }
    #[cfg(target_arch = "wasm32")]
    fn open_document(&mut self, _: Option<PathBuf>) {
        self.message = Some("Mở file trong trình duyệt chưa được tích hợp.".into());
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn save_document(&mut self, save_as: bool) -> bool {
        let path = if save_as { None } else { self.path.clone() };
        let Some(path) = path.or_else(|| {
            rfd::FileDialog::new()
                .add_filter("PowerPoint", &["pptx"])
                .set_file_name("Bài thuyết trình.pptx")
                .save_file()
        }) else {
            return false;
        };
        self.save_to_path(path)
    }
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn save_to_path(&mut self, path: PathBuf) -> bool {
        let result = (|| -> Result<(), Box<dyn std::error::Error>> {
            let mut doc = match &self.original {
                Some(d) => d.clone(),
                None => pptx::PptxDocument::from_new_deck(self.session.deck().clone())?,
            };
            doc.deck = self.session.deck().clone();
            let bytes = doc.save_to_bytes(pptx::SaveMode::PreserveInPlace)?.bytes;
            pptx::SaveCoordinator::new().save_atomic(&path, &bytes)?;
            self.session.mark_saved(self.session.revision());
            self.original = Some(doc);
            Ok(())
        })();
        match result {
            Ok(()) => {
                self.path = Some(path.clone());
                self.remember(path);
                true
            }
            Err(e) => {
                self.message = Some(format!("Không lưu được bài: {e}"));
                false
            }
        }
    }
    #[cfg(target_arch = "wasm32")]
    pub(super) fn save_document(&mut self, _: bool) -> bool {
        self.message = Some("Lưu file web chưa được tích hợp.".into());
        false
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn insert_image(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Hình ảnh", &["png", "jpg", "jpeg"])
            .pick_file()
        else {
            return;
        };
        self.insert_image_path(path);
    }
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn insert_image_path(&mut self, path: PathBuf) {
        let result = (|| -> Result<_, Box<dyn std::error::Error>> {
            let bytes = std::fs::read(path)?;
            if bytes.len() > 32 * 1024 * 1024 {
                return Err("Ảnh vượt giới hạn 32 MB".into());
            }
            let format = pptx::image::guess_format(&bytes)?;
            let format = match format {
                pptx::image::ImageFormat::Png => ImageFormat::Png,
                pptx::image::ImageFormat::Jpeg => ImageFormat::Jpeg,
                _ => return Err("Chỉ hỗ trợ PNG/JPEG".into()),
            };
            let image = pptx::image::ImageReader::new(std::io::Cursor::new(&bytes))
                .with_guessed_format()?
                .into_dimensions()?;
            if u64::from(image.0) * u64::from(image.1) > 40_000_000 {
                return Err("Ảnh vượt giới hạn 40 megapixel".into());
            }
            Ok((bytes, format, image))
        })();
        match result {
            Ok((bytes, format, (w, h))) => {
                let id = self.session.deck_mut_assets().insert_image(format, bytes);
                let width = 700.0_f64.min(f64::from(w));
                let height = width * f64::from(h) / f64::from(w);
                self.run_command(Command::InsertElement {
                    slide_id: self.session.active_slide(),
                    local_transform: AffineTransform::translate(250.0, 180.0),
                    width,
                    height,
                    kind: ElementKind::Image(ImageElement { asset_id: id }),
                });
            }
            Err(e) => self.message = Some(e.to_string()),
        }
    }
    #[cfg(target_arch = "wasm32")]
    pub(super) fn insert_image(&mut self) {
        self.message = Some("Chọn ảnh web chưa được tích hợp.".into());
    }
    pub(super) fn insert_text(&mut self) {
        self.run_command(Command::InsertElement {
            slide_id: self.session.active_slide(),
            local_transform: AffineTransform::translate(250.0, 180.0),
            width: 1000.0,
            height: 150.0,
            kind: ElementKind::Text(TextElement::from_plain_text("Nhập nội dung tại đây")),
        });
        self.begin_text();
    }
    pub(super) fn insert_shape(&mut self) {
        self.run_command(Command::InsertElement {
            slide_id: self.session.active_slide(),
            local_transform: AffineTransform::translate(320.0, 350.0),
            width: 460.0,
            height: 260.0,
            kind: ElementKind::Rectangle(RectangleElement {
                fill: Some(ColorToken::Theme(ThemeColorSlot::Accent1)),
                stroke: None,
            }),
        });
    }
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn export_pdf(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("PDF", &["pdf"])
            .set_file_name("Bài thuyết trình.pdf")
            .save_file()
        else {
            return;
        };
        self.export_pdf_to_path(path);
    }
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn export_pdf_to_path(&mut self, path: PathBuf) {
        let result = (|| -> Result<(), Box<dyn std::error::Error>> {
            let mut fonts = crate::rendering::document_fonts();
            // Do not silently substitute other document font families.
            let bytes = render::pdf::export_deck_to_pdf_bytes(self.session.deck(), &mut fonts)?;
            pptx::SaveCoordinator::new().save_atomic(&path, &bytes)?;
            Ok(())
        })();
        self.message = Some(match result {
            Ok(()) => "Đã xuất PDF.".into(),
            Err(e) => format!("Không xuất được PDF: {e}"),
        });
    }
    #[cfg(target_arch = "wasm32")]
    pub(super) fn export_pdf(&mut self) {
        self.message = Some("Xuất file web chưa được tích hợp.".into());
    }
    pub(super) fn dialogs(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.viewport().close_requested())
            && self.has_document
            && self.session.is_dirty()
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.pending = Some(Pending::Quit);
        }
        if let Some(message) = self.message.clone() {
            egui::Window::new("Thông báo")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.set_max_width(460.0);
                    ui.label(message);
                    if ui.button("Đóng").clicked() {
                        self.message = None;
                    }
                });
        }
        if let Some(pending) = self.pending.clone() {
            egui::Window::new("Lưu thay đổi?")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.label("Bài thuyết trình có thay đổi chưa lưu.");
                    ui.horizontal(|ui| {
                        if ui.button("Lưu").clicked() && self.save_document(false) {
                            self.pending = None;
                            if matches!(pending, Pending::Quit) {
                                self.has_document = false;
                                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                            } else {
                                self.proceed(pending.clone());
                            }
                        }
                        if ui.button("Không lưu").clicked() {
                            self.pending = None;
                            if matches!(pending, Pending::Quit) {
                                self.has_document = false;
                                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                            } else {
                                self.proceed(pending);
                            }
                        }
                        if ui.button("Hủy").clicked() {
                            self.pending = None;
                        }
                    });
                });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn returning_home_does_not_bypass_unsaved_document_guard() {
        let mut app = VietSlideApp::default();
        app.proceed(Pending::New);
        app.insert_text();
        let deck = app.session.deck().clone();
        let revision = app.session.revision();
        app.home = true;
        app.request(Pending::New);
        assert!(app.pending.is_some());
        assert_eq!(app.session.deck(), &deck);
        assert_eq!(app.session.revision(), revision);
        assert!(app.session.is_dirty());
    }
    #[test]
    fn failed_ui_command_reports_error_without_mutating_document() {
        let mut app = VietSlideApp::default();
        app.proceed(Pending::New);
        let deck = app.session.deck().clone();
        app.run_command(Command::DeleteSlide {
            slide_id: app.session.active_slide(),
        });
        assert!(app.message.is_some());
        assert_eq!(app.session.deck(), &deck);
    }
    #[test]
    fn new_document_retains_blank_contract_and_resets_document_resources() {
        let mut app = VietSlideApp::default();
        app.proceed(Pending::New);
        app.insert_shape();
        app.path = Some(PathBuf::from("old.pptx"));
        app.proceed(Pending::New);
        assert_eq!(app.session.deck().slides.len(), 1);
        assert!(app.session.deck().slides[0].elements.is_empty());
        assert!(app.path.is_none());
        assert!(app.original.is_none());
        assert!(app.has_document);
        assert!(!app.home);
    }
    #[test]
    fn basic_editor_roundtrip_real_image_reorder_delete_undo_and_pdf() {
        let mut app = VietSlideApp::default();
        app.proceed(Pending::New);
        app.insert_text();
        let text_id = app.session.selection().unwrap();
        app.run_command(Command::UpdateTextElement {
            slide_id: app.session.active_slide(),
            element_id: text_id,
            text: TextElement::from_plain_text("Bài thuyết trình tiếng Việt\nNội dung cơ bản"),
        });
        app.finish_text();
        app.insert_shape();
        let image = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../crates/render/tests/fixtures/sample.png");
        app.insert_image_path(image);
        app.run_command(Command::UpdateElementGeometry {
            slide_id: app.session.active_slide(),
            element_id: app.session.selection().unwrap(),
            local_transform: AffineTransform::translate(1350.0, 180.0),
            width: 300.0,
            height: 225.0,
        });
        app.duplicate_selected();
        app.delete_selected();
        app.session.undo();
        app.session.redo();
        assert_eq!(app.session.deck().slides[0].elements.len(), 3);
        let first = app.session.active_slide();
        app.add_slide();
        let second = app.session.active_slide();
        app.insert_text();
        app.finish_text();
        app.move_slide(second, -1);
        let expected = app.session.deck().slides.clone();
        let directory =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/poc/artifacts/basic-editor");
        std::fs::create_dir_all(&directory).unwrap();
        let path = directory.join("basic-editor.pptx");
        assert!(app.save_to_path(path.clone()), "{:?}", app.message);
        assert!(!app.session.is_dirty());
        let mut reopened = VietSlideApp::default();
        reopened.open_path(path.clone());
        assert!(reopened.has_document, "{:?}", reopened.message);
        // The importer intentionally assigns fresh IDs; compare contents and geometry.
        assert_eq!(reopened.session.deck().slides.len(), 2);
        for (a, b) in expected.iter().zip(&reopened.session.deck().slides) {
            assert_eq!(a.elements.len(), b.elements.len());
            for (a, b) in a.elements.iter().zip(&b.elements) {
                assert_eq!(a.width, b.width);
                assert_eq!(a.height, b.height);
                assert_eq!(a.local_transform, b.local_transform);
                match (&a.kind, &b.kind) {
                    (ElementKind::Text(a), ElementKind::Text(b)) => assert_eq!(a, b),
                    (ElementKind::Rectangle(a), ElementKind::Rectangle(b)) => assert_eq!(a, b),
                    (ElementKind::Image(a), ElementKind::Image(b)) => assert_eq!(
                        app.session.deck().assets.get(a.asset_id).unwrap().bytes,
                        reopened
                            .session
                            .deck()
                            .assets
                            .get(b.asset_id)
                            .unwrap()
                            .bytes
                    ),
                    _ => panic!("element type changed"),
                }
            }
        }
        assert_ne!(first, second);
        reopened.insert_shape();
        assert!(reopened.save_to_path(path));
        assert!(!reopened.session.is_dirty());
        reopened.export_pdf_to_path(directory.join("basic-editor.pdf"));
        assert_eq!(reopened.message.as_deref(), Some("Đã xuất PDF."));
        assert!(
            std::fs::read(directory.join("basic-editor.pdf"))
                .unwrap()
                .starts_with(b"%PDF-")
        );
    }
}
