#![allow(dead_code)]

use std::path::PathBuf;

use model::{
    AffineTransform, ColorToken, Deck, Element, ElementKind, FontToken, ImageElement, ImageFormat,
    RectangleElement, Rgba8, Slide, StrokeStyle, StyleValue, TextElement, TextParagraph, TextRun,
    TextStyle, ThemeColorSlot,
};
use render::font::FontRegistry;

pub const FIXTURE_FONT_FAMILY: &str = "Segoe UI";
pub const FIXTURE_FONT_REGULAR_PATH: &str = r"C:\Windows\Fonts\segoeui.ttf";
pub const FIXTURE_FONT_BOLD_PATH: &str = r"C:\Windows\Fonts\segoeuib.ttf";
pub const FIXTURE_FONT_LICENSE_NOTE: &str = "Microsoft Windows 11 system font (Segoe UI); used strictly as local PoC test fixture with SHA-256 provenance.";

pub fn fixture_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
}

pub fn load_fixture_fonts() -> FontRegistry {
    let mut registry = FontRegistry::new_empty();
    registry
        .register_font_file(FIXTURE_FONT_REGULAR_PATH, FIXTURE_FONT_LICENSE_NOTE)
        .expect("register Windows Segoe UI Regular fixture font");
    registry
        .register_font_file(FIXTURE_FONT_BOLD_PATH, FIXTURE_FONT_LICENSE_NOTE)
        .expect("register Windows Segoe UI Bold fixture font");
    registry
}

pub fn load_fixture_png_bytes() -> Vec<u8> {
    std::fs::read(fixture_dir().join("sample.png")).expect("read sample.png fixture")
}

pub fn load_fixture_jpg_bytes() -> Vec<u8> {
    std::fs::read(fixture_dir().join("sample.jpg")).expect("read sample.jpg fixture")
}

/// Builds the canonical Phase 0 single-slide Vietnamese + PNG/JPEG + Rectangle fixture deck.
pub fn build_vietnamese_fixture_deck() -> Deck {
    let mut deck = Deck::new_default();
    deck.theme.heading_font = FIXTURE_FONT_FAMILY.to_string();
    deck.theme.body_font = FIXTURE_FONT_FAMILY.to_string();
    deck.theme.default_font_size_pt = 28.0;

    let png_id = deck
        .assets
        .insert_image(ImageFormat::Png, load_fixture_png_bytes());
    let jpg_id = deck
        .assets
        .insert_image(ImageFormat::Jpeg, load_fixture_jpg_bytes());

    // 1. Header Rectangle (axis-aligned translation)
    let header_rect_id = deck.alloc_element_id();
    deck.slides[0].elements.push(Element {
        placeholder: None,
        id: header_rect_id,
        local_transform: AffineTransform::translate(80.0, 60.0),
        width: 1760.0,
        height: 110.0,
        kind: ElementKind::Rectangle(RectangleElement {
            fill: Some(ColorToken::Theme(ThemeColorSlot::Accent1)),
            stroke: Some(StrokeStyle {
                color: ColorToken::Theme(ThemeColorSlot::TextPrimary),
                width: 3.0,
            }),
        }),
    });

    // 2. Rotated Accent Rectangle (~10 degrees) to verify non-trivial affine transforms
    let rotated_rect_id = deck.alloc_element_id();
    let cos10 = 10.0_f64.to_radians().cos();
    let sin10 = 10.0_f64.to_radians().sin();
    deck.slides[0].elements.push(Element {
        placeholder: None,
        id: rotated_rect_id,
        local_transform: AffineTransform([cos10, sin10, -sin10, cos10, 1520.0, 260.0]),
        width: 280.0,
        height: 150.0,
        kind: ElementKind::Rectangle(RectangleElement {
            fill: Some(ColorToken::Theme(ThemeColorSlot::Accent2)),
            stroke: Some(StrokeStyle {
                color: ColorToken::Rgba(Rgba8::rgb(15, 23, 42)),
                width: 2.0,
            }),
        }),
    });

    // 3. Vietnamese Multi-paragraph Text Element (tests inheritance, shaping, wrapping, clip)
    let text_id = deck.alloc_element_id();
    deck.slides[0].elements.push(Element { placeholder: None,
        id: text_id,
        local_transform: AffineTransform::translate(100.0, 220.0),
        width: 960.0,
        height: 460.0,
        kind: ElementKind::Text(TextElement {
            paragraphs: vec![
                TextParagraph { alignment: Default::default(),
                    runs: vec![TextRun {
                        text: "Trình chiếu Tiếng Việt: ă â đ ê ô ơ ư".to_string(),
                        style: TextStyle {
                            font_family: StyleValue::Explicit(FontToken::Heading),
                            font_size_pt: StyleValue::Explicit(44.0),
                            bold: StyleValue::Explicit(true),
                            color: StyleValue::Explicit(ColorToken::Theme(
                                ThemeColorSlot::TextPrimary,
                            )),
                        },
                    }],
                },
                TextParagraph { alignment: Default::default(),
                    runs: vec![TextRun {
                        text: "Hệ thống VietSlide bố cục chữ bằng cosmic-text trên CPU và xuất PDF vector không cần GPU với đầy đủ dấu thanh: sắc, huyền, hỏi, ngã, nặng — ệ, ử, ẫ, ự, ỡ, ợ.".to_string(),
                        style: TextStyle {
                            font_family: StyleValue::Inherit,
                            font_size_pt: StyleValue::Explicit(28.0),
                            bold: StyleValue::Inherit,
                            color: StyleValue::Inherit,
                        },
                    }],
                },
                TextParagraph { alignment: Default::default(),
                    runs: vec![TextRun {
                        text: "Dòng kiểm tra ngắt dòng và clipping trong khung chữ 960x460.".to_string(),
                        style: TextStyle {
                            font_family: StyleValue::Inherit,
                            font_size_pt: StyleValue::Explicit(24.0),
                            bold: StyleValue::Explicit(false),
                            color: StyleValue::Explicit(ColorToken::Theme(ThemeColorSlot::Accent1)),
                        },
                    }],
                },
            ],
        }),
    });

    // 4. PNG Image Element
    let png_el_id = deck.alloc_element_id();
    deck.slides[0].elements.push(Element {
        placeholder: None,
        id: png_el_id,
        local_transform: AffineTransform::translate(1140.0, 240.0),
        width: 320.0,
        height: 240.0,
        kind: ElementKind::Image(ImageElement { asset_id: png_id }),
    });

    // 5. JPEG Image Element
    let jpg_el_id = deck.alloc_element_id();
    deck.slides[0].elements.push(Element {
        placeholder: None,
        id: jpg_el_id,
        local_transform: AffineTransform::translate(1140.0, 520.0),
        width: 320.0,
        height: 240.0,
        kind: ElementKind::Image(ImageElement { asset_id: jpg_id }),
    });

    deck.validate().expect("fixture deck must be valid");
    deck
}

/// Builds a 30-slide benchmark deck with Vietnamese text, rectangles, and shared PNG/JPEG assets.
pub fn build_30_slide_benchmark_deck() -> Deck {
    let mut deck = Deck::new_default();
    deck.theme.heading_font = FIXTURE_FONT_FAMILY.to_string();
    deck.theme.body_font = FIXTURE_FONT_FAMILY.to_string();
    deck.theme.default_font_size_pt = 26.0;

    let png_id = deck
        .assets
        .insert_image(ImageFormat::Png, load_fixture_png_bytes());
    let jpg_id = deck
        .assets
        .insert_image(ImageFormat::Jpeg, load_fixture_jpg_bytes());
    let layout_id = deck.default_layout_id();

    deck.slides.clear();
    for idx in 0..30usize {
        let slide_id = deck.alloc_slide_id();
        let rect_id = deck.alloc_element_id();
        let text_id = deck.alloc_element_id();
        let img_id = deck.alloc_element_id();

        let asset_id = if idx % 2 == 0 { png_id } else { jpg_id };
        let slide_num = idx + 1;

        deck.slides.push(Slide {
            hidden: false,
            id: slide_id,
            layout_id,
            elements: vec![
                Element { placeholder: None,
                    id: rect_id,
                    local_transform: AffineTransform::translate(80.0, 60.0),
                    width: 1760.0,
                    height: 96.0,
                    kind: ElementKind::Rectangle(RectangleElement {
                        fill: Some(ColorToken::Theme(ThemeColorSlot::Accent1)),
                        stroke: Some(StrokeStyle {
                            color: ColorToken::Theme(ThemeColorSlot::TextPrimary),
                            width: 2.0,
                        }),
                    }),
                },
                Element { placeholder: None,
                    id: text_id,
                    local_transform: AffineTransform::translate(100.0, 200.0),
                    width: 1040.0,
                    height: 520.0,
                    kind: ElementKind::Text(TextElement {
                        paragraphs: vec![
                            TextParagraph { alignment: Default::default(),
                                runs: vec![TextRun {
                                    text: format!(
                                        "Slide {slide_num:02}/30 — Kiểm thử hiệu năng xuất PDF Tiếng Việt"
                                    ),
                                    style: TextStyle {
                                        font_family: StyleValue::Explicit(FontToken::Heading),
                                        font_size_pt: StyleValue::Explicit(38.0),
                                        bold: StyleValue::Explicit(true),
                                        color: StyleValue::Explicit(ColorToken::Theme(
                                            ThemeColorSlot::TextPrimary,
                                        )),
                                    },
                                }],
                            },
                            TextParagraph { alignment: Default::default(),
                                runs: vec![TextRun {
                                    text: format!(
                                        "Nội dung trang {slide_num}: Bộ bố cục CPU cosmic-text chia sẻ trực tiếp DisplayList sang krilla PDF không cần GPU. Dấu tiếng Việt: ă â đ ê ô ơ ư ệ ử ẫ ự."
                                    ),
                                    style: TextStyle::default(),
                                }],
                            },
                        ],
                    }),
                },
                Element { placeholder: None,
                    id: img_id,
                    local_transform: AffineTransform::translate(1220.0, 220.0),
                    width: 560.0,
                    height: 420.0,
                    kind: ElementKind::Image(ImageElement { asset_id }),
                },
            ],
        });
    }

    deck.validate()
        .expect("30-slide benchmark deck must be valid");
    deck
}
