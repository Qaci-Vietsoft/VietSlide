use model::{
    AffineTransform, ColorToken, ElementId, ElementKind, LayoutId, SlideId, StrokeStyle,
    TextElement,
};
use serde::{Deserialize, Serialize};

/// Transactional editing commands executed against an [`crate::EditorSession`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Command {
    AddSection {
        slide_id: SlideId,
        name: String,
    },
    RenameSection {
        section_id: model::SectionId,
        name: String,
    },
    RemoveSection {
        section_id: model::SectionId,
    },
    SetSlideHidden {
        slide_id: SlideId,
        hidden: bool,
    },
    ApplyLayout {
        slide_id: SlideId,
        kind: model::LayoutKind,
    },
    ResetLayout {
        slide_id: SlideId,
    },
    PasteElement {
        slide_id: SlideId,
        payload: crate::clipboard::ClipboardElement,
        offset: f64,
    },
    ReplaceAllText {
        find: String,
        replace: String,
    },
    AddSlide {
        layout_id: Option<LayoutId>,
        insert_at: Option<usize>,
    },
    DuplicateSlide {
        slide_id: SlideId,
    },
    DeleteSlide {
        slide_id: SlideId,
    },
    MoveSlide {
        slide_id: SlideId,
        to_index: usize,
    },
    MoveElement {
        slide_id: SlideId,
        element_id: ElementId,
        to_index: usize,
    },
    DuplicateElement {
        slide_id: SlideId,
        element_id: ElementId,
    },
    DeleteSlides {
        slide_ids: Vec<SlideId>,
    },
    InsertElement {
        slide_id: SlideId,
        local_transform: AffineTransform,
        width: f64,
        height: f64,
        kind: ElementKind,
    },
    UpdateElementGeometry {
        slide_id: SlideId,
        element_id: ElementId,
        local_transform: AffineTransform,
        width: f64,
        height: f64,
    },
    UpdateTextElement {
        slide_id: SlideId,
        element_id: ElementId,
        text: TextElement,
    },
    UpdateRectangleStyle {
        slide_id: SlideId,
        element_id: ElementId,
        fill: Option<ColorToken>,
        stroke: Option<StrokeStyle>,
    },
    DeleteElement {
        slide_id: SlideId,
        element_id: ElementId,
    },
}

/// Outcome returned when a command succeeds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommandOutcome {
    TextReplaced(usize),
    SlideUpdated(SlideId),
    SlideMoved(SlideId),
    SlideAdded(SlideId),
    SlideDuplicated(SlideId),
    SlidesDeleted(Vec<SlideId>),
    ElementInserted(ElementId),
    ElementUpdated(ElementId),
    ElementDeleted(ElementId),
}
