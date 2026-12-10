use std::io::Cursor;

use image::{ImageBuffer, ImageFormat as ImgFmt, Rgb};
use model::{
    AffineTransform, ColorToken, Deck, Element, ElementKind, FontToken, ImageElement, ImageFormat,
    RectangleElement, Rgba8, StrokeStyle, StyleValue, TextElement, TextParagraph, TextRun,
    TextStyle, ThemeColorSlot,
};

/// Generates a deterministic valid PNG image (64x48 gradient) in memory.
pub fn deterministic_png_bytes(width: u32, height: u32, seed: u8) -> Vec<u8> {
    let img: ImageBuffer<Rgb<u8>, Vec<u8>> = ImageBuffer::from_fn(width, height, |x, y| {
        let r = ((x * 3 + seed as u32) % 256) as u8;
        let g = ((y * 5 + seed as u32 * 2) % 256) as u8;
        let b = (((x + y) * 2 + seed as u32 * 3) % 256) as u8;
        Rgb([r, g, b])
    });
    let mut buf = Cursor::new(Vec::new());
    img.write_to(&mut buf, ImgFmt::Png)
        .expect("encode deterministic png");
    buf.into_inner()
}

/// Generates a deterministic valid JPEG image (64x48 gradient) in memory.
pub fn deterministic_jpeg_bytes(width: u32, height: u32, seed: u8) -> Vec<u8> {
    let img: ImageBuffer<Rgb<u8>, Vec<u8>> = ImageBuffer::from_fn(width, height, |x, y| {
        let r = ((y * 4 + seed as u32 * 7) % 256) as u8;
        let g = ((x * 4 + seed as u32 * 5) % 256) as u8;
        let b = (128u32.wrapping_add(seed as u32 * 11) % 256) as u8;
        Rgb([r, g, b])
    });
    let mut buf = Cursor::new(Vec::new());
    img.write_to(&mut buf, ImgFmt::Jpeg)
        .expect("encode deterministic jpeg");
    buf.into_inner()
}

/// Builds the deterministic Phase 0 `basic-v1` deck fixture:
/// 16:9 Blank slide with Vietnamese NFC/NFD text, PNG image, JPEG image, and Rectangle.
pub fn build_basic_v1_deck() -> Deck {
    let mut deck = Deck::new_default();
    let png_id = deck
        .assets
        .insert_image(ImageFormat::Png, deterministic_png_bytes(160, 120, 1));
    let jpg_id = deck
        .assets
        .insert_image(ImageFormat::Jpeg, deterministic_jpeg_bytes(160, 120, 2));

    let slide_id = deck.slides[0].id;

    let title_id = deck.alloc_element_id();
    let rect_id = deck.alloc_element_id();
    let png_el_id = deck.alloc_element_id();
    let jpg_el_id = deck.alloc_element_id();

    let slide = deck.slide_mut(slide_id).unwrap();
    slide.elements.push(Element { placeholder: None,
        id: title_id,
        local_transform: AffineTransform::translate(120.0, 80.0),
        width: 1680.0,
        height: 220.0,
        kind: ElementKind::Text(TextElement {
            paragraphs: vec![
                TextParagraph { alignment: Default::default(),
                    runs: vec![TextRun {
                        text: "VietSlide Phase 0 — Tiếng Việt chuẩn NFC (ă, â, đ, ê, ô, ơ, ư)"
                            .to_string(),
                        style: TextStyle {
                            font_family: StyleValue::Explicit(FontToken::Heading),
                            font_size_pt: StyleValue::Explicit(36.0),
                            bold: StyleValue::Explicit(true),
                            color: StyleValue::Explicit(ColorToken::Theme(
                                ThemeColorSlot::TextPrimary,
                            )),
                        },
                    }],
                },
                TextParagraph { alignment: Default::default(),
                    runs: vec![TextRun {
                        text: "Đoạn thứ hai: Tie\u{0302}\u{0301}ng Vie\u{0323}\u{0302}t NFD & kiểm thử tọa độ."
                            .to_string(),
                        style: TextStyle {
                            font_family: StyleValue::Explicit(FontToken::Body),
                            font_size_pt: StyleValue::Explicit(22.0),
                            bold: StyleValue::Explicit(false),
                            color: StyleValue::Explicit(ColorToken::Rgba(Rgba8::rgb(55, 65, 81))),
                        },
                    }],
                },
            ],
        }),
    });

    slide.elements.push(Element {
        placeholder: None,
        id: rect_id,
        local_transform: AffineTransform::translate(120.0, 340.0),
        width: 520.0,
        height: 360.0,
        kind: ElementKind::Rectangle(RectangleElement {
            fill: Some(ColorToken::Theme(ThemeColorSlot::Accent1)),
            stroke: Some(StrokeStyle {
                color: ColorToken::Rgba(Rgba8::rgb(15, 23, 42)),
                width: 4.0,
            }),
        }),
    });

    slide.elements.push(Element {
        placeholder: None,
        id: png_el_id,
        local_transform: AffineTransform::translate(700.0, 340.0),
        width: 480.0,
        height: 360.0,
        kind: ElementKind::Image(ImageElement { asset_id: png_id }),
    });

    slide.elements.push(Element {
        placeholder: None,
        id: jpg_el_id,
        local_transform: AffineTransform::translate(1240.0, 340.0),
        width: 480.0,
        height: 360.0,
        kind: ElementKind::Image(ImageElement { asset_id: jpg_id }),
    });

    deck
}

/// Builds a deterministic 30-slide benchmark deck with mixed Vietnamese text, rectangles,
/// and shared/distinct PNG & JPEG images.
pub fn build_30_slide_benchmark_deck() -> Deck {
    let mut deck = Deck::new_default();
    let mut png_assets = Vec::new();
    let mut jpg_assets = Vec::new();
    for seed in 1..=5u8 {
        png_assets.push(
            deck.assets
                .insert_image(ImageFormat::Png, deterministic_png_bytes(160, 120, seed)),
        );
        jpg_assets.push(deck.assets.insert_image(
            ImageFormat::Jpeg,
            deterministic_jpeg_bytes(160, 120, seed + 10),
        ));
    }

    let layout_id = deck.default_layout_id();
    deck.slides.clear();

    for i in 0..30usize {
        let slide_id = deck.alloc_slide_id();
        let t_id = deck.alloc_element_id();
        let r_id = deck.alloc_element_id();
        let p_id = deck.alloc_element_id();
        let j_id = deck.alloc_element_id();

        let slide = model::Slide {
            hidden: false,
            id: slide_id,
            layout_id,
            elements: vec![
                Element {
                    placeholder: None,
                    id: t_id,
                    local_transform: AffineTransform::translate(100.0, 60.0),
                    width: 1720.0,
                    height: 180.0,
                    kind: ElementKind::Text(TextElement {
                        paragraphs: vec![
                            TextParagraph::from_text(format!(
                                "Slide {:02}/30 — Bài thuyết trình thử nghiệm Tiếng Việt",
                                i + 1
                            )),
                            TextParagraph::from_text(
                                "Kiểm thử hiệu năng mở đến frame đầu, nạp đầy đủ và lưu PPTX.",
                            ),
                        ],
                    }),
                },
                Element {
                    placeholder: None,
                    id: r_id,
                    local_transform: AffineTransform::translate(100.0, 280.0),
                    width: 500.0,
                    height: 320.0,
                    kind: ElementKind::Rectangle(RectangleElement {
                        fill: Some(ColorToken::Theme(if i % 2 == 0 {
                            ThemeColorSlot::Accent1
                        } else {
                            ThemeColorSlot::Accent2
                        })),
                        stroke: Some(StrokeStyle {
                            color: ColorToken::Theme(ThemeColorSlot::TextPrimary),
                            width: 2.0,
                        }),
                    }),
                },
                Element {
                    placeholder: None,
                    id: p_id,
                    local_transform: AffineTransform::translate(660.0, 280.0),
                    width: 520.0,
                    height: 390.0,
                    kind: ElementKind::Image(ImageElement {
                        asset_id: png_assets[i % png_assets.len()],
                    }),
                },
                Element {
                    placeholder: None,
                    id: j_id,
                    local_transform: AffineTransform::translate(1240.0, 280.0),
                    width: 520.0,
                    height: 390.0,
                    kind: ElementKind::Image(ImageElement {
                        asset_id: jpg_assets[i % jpg_assets.len()],
                    }),
                },
            ],
        };
        deck.slides.push(slide);
    }

    deck
}
