use engine::{EditorSession, EngineError};
use model::{AffineTransform, Element, ElementId, SlideId};

/// Minimum intrinsic width/height enforced during interactive resize (logical slide units).
pub const MIN_ELEMENT_SIZE: f64 = 16.0;
/// Hit radius for the bottom-right resize handle in logical slide units.
pub const RESIZE_HANDLE_RADIUS: f64 = 14.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LogicalPoint {
    pub x: f64,
    pub y: f64,
}

impl LogicalPoint {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LogicalRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl LogicalRect {
    pub fn contains(&self, pt: LogicalPoint) -> bool {
        pt.x >= self.x
            && pt.x <= self.x + self.width
            && pt.y >= self.y
            && pt.y <= self.y + self.height
    }

    pub fn bottom_right(&self) -> LogicalPoint {
        LogicalPoint::new(self.x + self.width, self.y + self.height)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DragKind {
    Move,
    ResizeBottomRight,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct ActiveDrag {
    slide_id: SlideId,
    element_id: ElementId,
    kind: DragKind,
    start_pointer: LogicalPoint,
    origin_transform: AffineTransform,
    origin_width: f64,
    origin_height: f64,
}

/// Interactive canvas state machine for selecting, dragging, and resizing elements.
///
/// Works identically in headless tests, Native egui desktop, and WASM harnesses.
#[derive(Debug, Default, Clone)]
pub struct CanvasController {
    active_drag: Option<ActiveDrag>,
}

impl CanvasController {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_dragging(&self) -> bool {
        self.active_drag.is_some()
    }

    pub fn active_drag_kind(&self) -> Option<DragKind> {
        self.active_drag.map(|d| d.kind)
    }

    /// Returns the visual bounding rect of `element`, reflecting any live pending preview.
    pub fn effective_rect(session: &EditorSession, slide_id: SlideId, el: &Element) -> LogicalRect {
        if let Some(pending) = session.pending_edit()
            && pending.slide_id == slide_id
            && pending.element_id == el.id
        {
            return LogicalRect {
                x: pending.preview_transform.tx(),
                y: pending.preview_transform.ty(),
                width: pending.preview_width,
                height: pending.preview_height,
            };
        }
        LogicalRect {
            x: el.local_transform.tx(),
            y: el.local_transform.ty(),
            width: el.width,
            height: el.height,
        }
    }

    /// Hit-tests the active slide at `pt`, returning `(ElementId, DragKind)` if hit.
    pub fn hit_test(session: &EditorSession, pt: LogicalPoint) -> Option<(ElementId, DragKind)> {
        let slide_id = session.active_slide();
        let slide = session.deck().slide(slide_id)?;

        // Check resize handle of currently selected element first.
        if let Some(sel_id) = session.selection()
            && let Some(el) = slide.elements.iter().find(|e| e.id == sel_id)
        {
            let rect = Self::effective_rect(session, slide_id, el);
            let br = rect.bottom_right();
            if (pt.x - br.x).abs() <= RESIZE_HANDLE_RADIUS
                && (pt.y - br.y).abs() <= RESIZE_HANDLE_RADIUS
            {
                return Some((sel_id, DragKind::ResizeBottomRight));
            }
        }

        // Topmost-first hit test across all elements.
        for el in slide.elements.iter().rev() {
            let rect = Self::effective_rect(session, slide_id, el);
            if rect.contains(pt) {
                return Some((el.id, DragKind::Move));
            }
        }

        None
    }

    /// Handles pointer press on the slide canvas.
    pub fn pointer_down(
        &mut self,
        session: &mut EditorSession,
        pt: LogicalPoint,
    ) -> Result<Option<ElementId>, EngineError> {
        let slide_id = session.active_slide();
        if let Some((el_id, kind)) = Self::hit_test(session, pt) {
            let el = session
                .deck()
                .slide(slide_id)
                .and_then(|s| s.elements.iter().find(|e| e.id == el_id))
                .cloned()
                .ok_or(EngineError::ElementNotFound(el_id, slide_id))?;

            session.begin_geometry_edit(slide_id, el_id)?;
            self.active_drag = Some(ActiveDrag {
                slide_id,
                element_id: el_id,
                kind,
                start_pointer: pt,
                origin_transform: el.local_transform,
                origin_width: el.width,
                origin_height: el.height,
            });
            Ok(Some(el_id))
        } else {
            self.active_drag = None;
            session.cancel_geometry_edit();
            session.select_element(slide_id, None)?;
            Ok(None)
        }
    }

    /// Handles pointer drag updates (preview only; never commits until PointerUp).
    pub fn pointer_move(
        &mut self,
        session: &mut EditorSession,
        pt: LogicalPoint,
    ) -> Result<bool, EngineError> {
        let Some(drag) = self.active_drag else {
            return Ok(false);
        };
        let dx = pt.x - drag.start_pointer.x;
        let dy = pt.y - drag.start_pointer.y;

        let (next_transform, next_w, next_h) = match drag.kind {
            DragKind::Move => (
                drag.origin_transform.translated_by(dx, dy),
                drag.origin_width,
                drag.origin_height,
            ),
            DragKind::ResizeBottomRight => (
                drag.origin_transform,
                (drag.origin_width + dx).max(MIN_ELEMENT_SIZE),
                (drag.origin_height + dy).max(MIN_ELEMENT_SIZE),
            ),
        };

        session.update_geometry_preview(next_transform, next_w, next_h)?;
        Ok(true)
    }

    /// Commits an active drag/resize on PointerUp as a single atomic Undo step.
    pub fn pointer_up(&mut self, session: &mut EditorSession) -> Result<bool, EngineError> {
        if self.active_drag.take().is_none() {
            return Ok(false);
        }
        session.commit_geometry_edit()
    }

    /// Cancels an active drag/resize on Escape without changing revision or history.
    pub fn key_escape(&mut self, session: &mut EditorSession) -> bool {
        self.active_drag = None;
        session.cancel_geometry_edit()
    }
}
