//! Shared app entry points for native desktop and WASM PoC harness.

#[cfg(feature = "screen")]
pub mod app;
pub mod canvas;

pub use engine;
pub use model;
pub use pptx;
pub use render;

/// Runs a minimal headless core smoke check shared by both native and WASM targets.
pub fn core_smoke_schema_version() -> u32 {
    let mut session = engine::EditorSession::new_blank();
    let slide_id = session.active_slide();
    let _ = session.execute(engine::Command::InsertElement {
        slide_id,
        local_transform: model::AffineTransform::translate(80.0, 80.0),
        width: 640.0,
        height: 120.0,
        kind: model::ElementKind::Text(model::TextElement::from_plain_text("Xin chào VietSlide")),
    });
    let _dl = render::layout::DisplayList::default();
    session.deck().schema_version
}

#[cfg(test)]
mod tests {
    use super::canvas::{CanvasController, DragKind, LogicalPoint};
    use engine::{Command, CommandOutcome, EditorSession};
    use model::{
        AffineTransform, ColorToken, ElementKind, ImageElement, ImageFormat, RectangleElement,
        TextElement, ThemeColorSlot,
    };

    #[test]
    fn task_2_4_canvas_select_drag_resize_commit_and_escape_cancel() {
        let mut session = EditorSession::new_blank();
        let slide_id = session.active_slide();

        // Insert Text, PNG Image, and Rectangle
        let text_id = match session
            .execute(Command::InsertElement {
                slide_id,
                local_transform: AffineTransform::translate(50.0, 50.0),
                width: 300.0,
                height: 80.0,
                kind: ElementKind::Text(TextElement::from_plain_text("Tiêu đề")),
            })
            .unwrap()
        {
            CommandOutcome::ElementInserted(id) => id,
            _ => unreachable!(),
        };

        let asset_id = session
            .deck_mut_assets()
            .insert_image(ImageFormat::Png, vec![0x89, b'P', b'N', b'G']);
        let img_id = match session
            .execute(Command::InsertElement {
                slide_id,
                local_transform: AffineTransform::translate(400.0, 100.0),
                width: 240.0,
                height: 180.0,
                kind: ElementKind::Image(ImageElement { asset_id }),
            })
            .unwrap()
        {
            CommandOutcome::ElementInserted(id) => id,
            _ => unreachable!(),
        };

        let rect_id = match session
            .execute(Command::InsertElement {
                slide_id,
                local_transform: AffineTransform::translate(100.0, 300.0),
                width: 200.0,
                height: 120.0,
                kind: ElementKind::Rectangle(RectangleElement {
                    fill: Some(ColorToken::Theme(ThemeColorSlot::Accent1)),
                    stroke: None,
                }),
            })
            .unwrap()
        {
            CommandOutcome::ElementInserted(id) => id,
            _ => unreachable!(),
        };

        let mut canvas = CanvasController::new();

        // 1) Drag rectangle then press Escape -> cancels with zero revision/Undo change
        let rev_before_esc = session.revision();
        let undo_before_esc = session.undo_len();
        assert_eq!(
            canvas
                .pointer_down(&mut session, LogicalPoint::new(150.0, 350.0))
                .unwrap(),
            Some(rect_id)
        );
        assert_eq!(canvas.active_drag_kind(), Some(DragKind::Move));
        canvas
            .pointer_move(&mut session, LogicalPoint::new(250.0, 420.0))
            .unwrap();
        assert!(canvas.key_escape(&mut session));
        assert!(!canvas.is_dragging());
        assert_eq!(session.revision(), rev_before_esc);
        assert_eq!(session.undo_len(), undo_before_esc);
        let rect_el = session
            .deck()
            .slide(slide_id)
            .unwrap()
            .elements
            .iter()
            .find(|e| e.id == rect_id)
            .unwrap();
        assert_eq!(
            rect_el.local_transform,
            AffineTransform::translate(100.0, 300.0)
        );

        // 2) Drag image and release PointerUp -> commits as 1 Undo step
        let rev_before_drag = session.revision();
        let undo_before_drag = session.undo_len();
        assert_eq!(
            canvas
                .pointer_down(&mut session, LogicalPoint::new(450.0, 150.0))
                .unwrap(),
            Some(img_id)
        );
        canvas
            .pointer_move(&mut session, LogicalPoint::new(500.0, 210.0))
            .unwrap();
        assert!(canvas.pointer_up(&mut session).unwrap());
        assert_eq!(session.revision(), rev_before_drag + 1);
        assert_eq!(session.undo_len(), undo_before_drag + 1);

        let img_el = session
            .deck()
            .slide(slide_id)
            .unwrap()
            .elements
            .iter()
            .find(|e| e.id == img_id)
            .unwrap();
        assert_eq!(
            img_el.local_transform,
            AffineTransform::translate(450.0, 160.0)
        );

        // 3) Resize selected image via bottom-right handle and commit
        assert_eq!(
            canvas
                .pointer_down(
                    &mut session,
                    LogicalPoint::new(450.0 + 240.0, 160.0 + 180.0)
                )
                .unwrap(),
            Some(img_id)
        );
        assert_eq!(canvas.active_drag_kind(), Some(DragKind::ResizeBottomRight));
        canvas
            .pointer_move(
                &mut session,
                LogicalPoint::new(450.0 + 300.0, 160.0 + 220.0),
            )
            .unwrap();
        assert!(canvas.pointer_up(&mut session).unwrap());
        let img_resized = session
            .deck()
            .slide(slide_id)
            .unwrap()
            .elements
            .iter()
            .find(|e| e.id == img_id)
            .unwrap();
        assert_eq!(img_resized.width, 300.0);
        assert_eq!(img_resized.height, 220.0);

        // 4) Select text box cleanly
        assert_eq!(
            canvas
                .pointer_down(&mut session, LogicalPoint::new(80.0, 80.0))
                .unwrap(),
            Some(text_id)
        );
        canvas.key_escape(&mut session);
    }
}

#[cfg(feature = "screen")]
mod chrome;
#[cfg(feature = "screen")]
mod shell_io;

#[cfg(feature = "screen")]
mod editing;

#[cfg(feature = "screen")]
mod rendering;

#[cfg(feature = "screen")]
mod ribbon_tools;

#[cfg(all(test, feature = "screen"))]
mod layout_tests;

#[cfg(test)]
mod section_tests;
