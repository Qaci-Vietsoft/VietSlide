use super::{SlideApp, Ui, json, run};
// PLAN: assumed chrono = { workspace = true } in normal dependencies (shell-w11)
use chrono::DateTime;
use craft::review::ui::CommentEdit;
#[cfg(test)]
use craft::review::ui::comments::CommentsForm;
#[cfg(test)]
use craft::review::ui::{CommentsHeader, CommentsPanel};
use craft::review::{CommentAnchor, CommentMessage, CommentThread, ThreadId};
#[cfg(test)]
use craft::ui::primitives::SubmitKey;
use deckcraft_model::{Comment, Presentation};

/// Shows slide comments with the presentation's reply-only editing commands.
pub(super) fn comments(app: &mut SlideApp, ui: &mut Ui) {
    let t = crate::theme::Tokens::get(ui);
    crate::theme::studio(ui, &t);
    let Some(st) = app.session.active() else { return };
    let uid = st.uid;
    let id = egui::Id::unique(("studio-comments", uid));
    let mut filter = ui.data_mut(|data| data.get_temp::<u8>(id)).unwrap_or(0);
    let threads = threads(&st.doc);
    let focus_id = id.with("focus");
    let previous = ui.data_mut(|data| data.get_temp::<Option<(usize, usize)>>(focus_id)).flatten();
    let reveal = app.ui.comment_focus != previous;
    if reveal {
        if filter != 0
            && let Some((slide, index)) = app.ui.comment_focus
            && let Some(comment) = app.session.active().and_then(|st| st.doc.slides.get(slide)).and_then(|page| page.comments.get(index))
        {
            filter = if comment.resolved { 2 } else { 1 };
        }
        ui.data_mut(|data| data.insert_temp(focus_id, app.ui.comment_focus));
    }
    ui.horizontal_wrapped(|ui| {
        ui.selectable_value(&mut filter, 0, tl!("All"));
        ui.selectable_value(&mut filter, 1, format!("{} ({})", tl!("Unresolved"), threads.iter().filter(|t| !t.resolved).count()));
        ui.selectable_value(&mut filter, 2, format!("{} ({})", tl!("Resolved"), threads.iter().filter(|t| t.resolved).count()));
    });
    ui.data_mut(|data| data.insert_temp(id, filter));
    ui.separator();
    let bottom = ui.clip_rect().bottom().min(ui.ctx().content_rect().bottom());
    let height = (bottom - ui.next_widget_position().y - 62.0).max(60.0);
    let mut edits = Vec::new();
    let mut delete = None;
    egui::ScrollArea::vertical().id_salt("studio-comment-list").max_height(height).auto_shrink([false, false]).show(ui, |ui| {
        let mut shown_any = false;
        for thread in threads.iter().filter(|thread| filter == 0 || thread.resolved == (filter == 2)) {
            shown_any = true;
            let resolved = thread.resolved;
            let card = crate::theme::studio_card(&t).show(ui, |ui| {
                ui.set_width(ui.available_width());
                if let Some(message) = thread.messages.first() {
                    ui.horizontal_wrapped(|ui| {
                        if ui.button(egui::RichText::new(crate::i18n::display_author(&message.author)).strong().color(t.accent)).clicked() {
                            edits.push(CommentEdit::Select(vec![thread.id]));
                        }
                        if ui.small_button(if resolved { tl!("Reopen") } else { tl!("Resolve") }).clicked()
                            && let Some((slide, index)) = location(app, thread.id)
                        {
                            focus_comment(app, slide, index);
                            run(app, "comment.resolve", json!({"index":index,"resolved":!resolved}));
                        }
                    });
                    let slide = location(app, thread.id).map_or(0, |(slide, _)| slide);
                    ui.label(egui::RichText::new(crate::i18n::fmt(tl!("Slide {n}"), &[("n", &(slide + 1).to_string())])).small().color(t.text_dim));
                    for (index, message) in thread.messages.iter().enumerate() {
                        ui.add(egui::Label::new(&message.text).wrap());
                        if index > 0 {
                            ui.label(egui::RichText::new(crate::i18n::display_author(&message.author)).small().color(t.text_dim));
                        }
                    }
                }
                let draft_id = id.with((thread.id.0, thread.messages.first().map(|message| (&message.text, message.created))));
                let mut draft = ui.data_mut(|data| data.get_temp::<String>(draft_id)).unwrap_or_default();
                let reply_label = ui.label(tl!("Add a reply"));
                let reply = ui.add(egui::TextEdit::singleline(&mut draft).desired_width(f32::INFINITY)).labelled_by(reply_label.id);
                let submit = reply.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
                ui.horizontal(|ui| {
                    if (ui.add_enabled(!draft.trim().is_empty(), egui::Button::new(tl!("Post"))).clicked() || submit && !draft.trim().is_empty())
                        && let Some((slide, index)) = location(app, thread.id)
                    {
                        focus_comment(app, slide, index);
                        run(app, "comment.reply", json!({"index":index,"text":draft}));
                        draft.clear();
                    }
                    if ui.small_button(tl!("Delete")).clicked() {
                        delete = Some(thread.id);
                    }
                });
                ui.data_mut(|data| data.insert_temp(draft_id, draft));
            });
            if reveal && location(app, thread.id) == app.ui.comment_focus {
                card.response.scroll_to_me(Some(egui::Align::Center));
            }
            ui.add_space(8.0);
        }
        if !shown_any {
            ui.add_space(36.0);
            ui.vertical_centered(|ui| {
                let (icon_rect, _) = ui.allocate_exact_size(egui::vec2(36.0, 36.0), egui::Sense::hover());
                ui.painter().rect_filled(icon_rect, egui::CornerRadius::same(10), t.accent.gamma_multiply(0.10));
                crate::studio::icon(ui, crate::icons::Icon::CommentsBubble, icon_rect.shrink(9.0), t.accent);
                ui.add_space(10.0);
                ui.label(egui::RichText::new(tl!("No comments yet")).strong().color(t.text));
                ui.add_space(4.0);
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(tl!("Click \"+ New comment\" below to add feedback on this slide.")).small().color(t.text_dim),
                    )
                    .wrap(),
                );
            });
        }
    });
    ui.separator();
    if crate::theme::primary(ui, tl!("+ New Comment"), &t).clicked() {
        app.open_dialog("comment", json!({}));
    }
    for edit in edits {
        apply(app, edit);
    }
    if let Some(thread) = delete {
        delete_thread(app, thread);
    }
}

fn thread_id(slide: usize, index: usize) -> Option<ThreadId> {
    // Checked components keep distinct comments distinct on both native and wasm targets.
    let slide = u64::from(u32::try_from(slide).ok()?);
    let index = u64::from(u32::try_from(index).ok()?);
    Some(ThreadId((slide << 32) | index))
}

fn location(app: &SlideApp, thread: ThreadId) -> Option<(usize, usize)> {
    let slide = usize::try_from(thread.0 >> 32).ok()?;
    let index = usize::try_from(thread.0 & u64::from(u32::MAX)).ok()?;
    app.session.active()?.doc.slides.get(slide)?.comments.get(index)?;
    Some((slide, index))
}

/// Focuses the slide's comment and reveals its card once, including a folded group.
// PLAN: plan error: panels-w5 must expose panels::comments for ribbon-w9 and shell-w4 to call focus_comment.
pub(crate) fn focus_comment(app: &mut SlideApp, slide: usize, index: usize) {
    let Some(thread) = thread_id(slide, index) else { return };
    let _ = app.run("slide.go", json!({"index": slide}));
    let shape = app.session.active().and_then(|d| {
        let page = d.doc.slides.get(slide)?;
        page.comments.get(index)?.shape.filter(|id| page.shape(*id).is_some())
    });
    if let Some(id) = shape {
        let _ = app.run("edit.select", json!({"ids": [id.0]}));
    }
    app.ui.comment_focus = Some((slide, index));
    app.comments_pane.reveal(thread);
}

fn message(comment: &Comment, deletable: bool) -> CommentMessage {
    CommentMessage {
        author: comment.author.clone(),
        created: DateTime::parse_from_rfc3339(&comment.date).map(|date| date.timestamp()).unwrap_or(0),
        modified: None,
        text: comment.text.clone(),
        reactions: Vec::new(),
        read: true,
        deletable,
    }
}

fn threads(doc: &Presentation) -> Vec<CommentThread> {
    doc.slides
        .iter()
        .enumerate()
        .flat_map(|(slide, page)| {
            page.comments.iter().enumerate().filter_map(move |(index, comment)| {
                Some(CommentThread {
                    id: thread_id(slide, index)?,
                    anchor: CommentAnchor::Slide { slide, at: Some([comment.x, comment.y]) },
                    kind: None,
                    color: None,
                    messages: std::iter::once(message(comment, true)).chain(comment.replies.iter().map(|reply| message(reply, false))).collect(),
                    statuses: Vec::new(),
                    reply_statuses: Vec::new(),
                    marked: false,
                    locked: false,
                    resolved: comment.resolved,
                })
            })
        })
        .collect()
}

fn apply(app: &mut SlideApp, edit: CommentEdit) {
    match edit {
        CommentEdit::Select(selected) => {
            if let Some((slide, index)) = selected.first().and_then(|thread| location(app, *thread)) {
                focus_comment(app, slide, index);
            } else {
                app.ui.comment_focus = None;
            }
        }
        CommentEdit::Reply { thread, text, .. } => {
            if let Some((slide, index)) = location(app, thread) {
                focus_comment(app, slide, index);
                run(app, "comment.reply", json!({"index": index, "text": text}));
            }
        }
        CommentEdit::Resolve { thread, resolved, .. } => {
            if let Some((slide, index)) = location(app, thread) {
                focus_comment(app, slide, index);
                run(app, "comment.resolve", json!({"index": index, "resolved": resolved}));
            }
        }
        CommentEdit::Delete { thread, index: 0, .. } => delete_thread(app, thread),
        // Replies exposes no add, inline edit, reply deletion, status, clipboard or reaction actions.
        CommentEdit::Add { .. }
        | CommentEdit::Edit { .. }
        | CommentEdit::Delete { .. }
        | CommentEdit::SetStatus { .. }
        | CommentEdit::Mark { .. }
        | CommentEdit::CopyText { .. }
        | CommentEdit::React { .. }
        | CommentEdit::CopyLink { .. }
        | CommentEdit::MarkUnread { .. } => {}
        _ => {}
    }
}

fn delete_thread(app: &mut SlideApp, thread: ThreadId) {
    let Some((slide, index)) = location(app, thread) else { return };
    if app.run("slide.go", json!({"index": slide})).is_err() || app.run("comment.delete", json!({"index": index})).is_err() {
        return;
    }
    match app.ui.comment_focus {
        Some((fs, fi)) if fs == slide && fi == index => app.ui.comment_focus = None,
        Some((fs, fi)) if fs == slide && fi > index => app.ui.comment_focus = Some((fs, fi - 1)),
        _ => {}
    }
    if let Some(thread) = app.ui.comment_focus.and_then(|(slide, index)| thread_id(slide, index)) {
        app.comments_pane.reveal(thread);
    } else {
        app.comments_pane.selected = Default::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use craft::review::ui::{CommentsPanelState, CommentsWords};
    use craft::ui::contract::Role;
    use craft::ui::runtime::env::Env;
    use craft::ui::testing::Fixture;
    use deckcraft_engine::Session;
    use std::cell::RefCell;
    use std::rc::Rc;
    use std::sync::Arc;

    #[test]
    fn vietslide_comment_dialog_keeps_the_object_selected_when_it_opened() {
        use egui_kittest::kittest::Queryable;
        let mut session = Session::with_new();
        let first = session.execute("insert.textBox", &json!({"text": "A"})).unwrap()["id"].clone();
        let second = session.execute("insert.textBox", &json!({"text": "B"})).unwrap()["id"].clone();
        session.execute("edit.select", &json!({"ids": [first]})).unwrap();
        let mut h = crate::test_harness::harness(session, crate::Services::default());
        h.state_mut().open_dialog("comment", json!({}));
        h.run_steps(3);
        h.get_by_role_and_label(egui::accesskit::Role::MultilineTextInput, "Comment").click();
        h.run_steps(1);
        h.event(egui::Event::Text("Review A".into()));
        h.run_steps(2);
        h.state_mut().run("edit.select", json!({"ids": [second]})).unwrap();
        h.get_by_role_and_label(egui::accesskit::Role::Button, "Post").click();
        h.run_steps(3);
        let comments = &h.state().session.active().unwrap().doc.slides[0].comments;
        assert_eq!(comments.len(), 1);
        assert_eq!(comments[0].shape.unwrap().0, first.as_u64().unwrap() as u32);
    }

    #[test]
    fn vietslide_selecting_an_object_comment_selects_its_target_without_editing_document() {
        let mut session = Session::with_new();
        let id = session.execute("insert.textBox", &json!({"text": "Comment target"})).unwrap()["id"].clone();
        session.execute("comment.add", &json!({"text": "Check this object", "id": id})).unwrap();
        session.execute("edit.select", &json!({"ids": []})).unwrap();
        let before = session.active().unwrap().doc.clone();
        let mut harness = crate::test_harness::harness(session, crate::Services::default());
        focus_comment(harness.state_mut(), 0, 0);
        let active = harness.state().session.active().unwrap();
        assert_eq!(active.selection.shapes, vec![deckcraft_model::ShapeId(id.as_u64().unwrap() as u32)]);
        assert_eq!(active.doc, before);
    }

    #[derive(Clone, Copy, Debug)]
    enum Action {
        Select,
        Reply,
        Resolve,
        Reopen,
        Delete,
    }

    fn panel_edits(doc: &Presentation, target: (usize, usize), action: Action, reply: &str) -> Vec<CommentEdit> {
        let id = thread_id(target.0, target.1).unwrap();
        let thread = threads(doc).into_iter().find(|thread| thread.id == id).unwrap();
        let mut state = CommentsPanelState::default();
        if !matches!(action, Action::Select) {
            state.reveal(id);
        }
        let edits = Rc::new(RefCell::new(Vec::new()));
        let reported = edits.clone();
        let labels = Rc::new(RefCell::new(None));
        let words = labels.clone();
        let mut fixture = Fixture::new(move |ui| {
            *words.borrow_mut() = Some(Env::of(ui).words::<CommentsWords>());
            let out = CommentsPanel::new("Comments", std::slice::from_ref(&thread), &mut state)
                .header(CommentsHeader::Hosted)
                .form(CommentsForm::Replies)
                .reply_submit(SubmitKey::Enter)
                .show(ui);
            reported.borrow_mut().extend(out.edits);
            if ui.ctx().current_pass_index() == 0 {
                ui.ctx().request_discard("the trial reruns the pass");
            }
        });
        fixture.settle();
        let words = labels.borrow().as_ref().unwrap().clone();
        match action {
            Action::Select => {
                let card = fixture
                    .by_role(Role::TREE_ITEM)
                    .into_iter()
                    .find(|row| fixture.tree().name_of(row.node).is_some_and(|name| name.contains(&doc.slides[target.0].comments[target.1].text)))
                    .unwrap();
                fixture.click(&card).settle();
            }
            Action::Reply => {
                let field = fixture.by_label(words.reply.as_str()).unwrap();
                fixture.click(&field).type_text(reply).key(egui::Key::Enter, egui::Modifiers::NONE).settle();
            }
            Action::Resolve | Action::Reopen | Action::Delete => {
                let label = if matches!(action, Action::Resolve) {
                    &words.resolve
                } else if matches!(action, Action::Reopen) {
                    &words.reopen
                } else {
                    &words.delete
                };
                let button = fixture.by_label(label.as_str()).unwrap();
                fixture.click(&button).settle();
            }
        }
        edits
            .borrow_mut()
            .drain(..)
            .filter(|edit| {
                matches!(
                    (action, edit),
                    (Action::Select, CommentEdit::Select(_))
                        | (Action::Reply, CommentEdit::Reply { .. })
                        | (Action::Resolve | Action::Reopen, CommentEdit::Resolve { .. })
                        | (Action::Delete, CommentEdit::Delete { .. })
                )
            })
            .collect()
    }

    /// Production's pane offered Reply, Resolve or Reopen, and delete on every card: each control of a card that is
    /// on another slide and not selected runs its engine command on that card's comment alone.
    #[test]
    fn every_card_in_the_pane_replies_resolves_reopens_and_deletes() {
        use egui::accesskit::Role as Access;
        use egui_kittest::kittest::Queryable;
        let words = CommentsWords::default();
        for action in [Action::Reply, Action::Resolve, Action::Reopen, Action::Delete] {
            let mut session = Session::with_new();
            session.execute("slide.new", &json!({"layout": "blank"})).unwrap();
            for (slide, text) in [(0, "On the first slide"), (1, "On the second slide")] {
                session.execute("slide.go", &json!({"index": slide})).unwrap();
                session.execute("comment.add", &json!({"text": text})).unwrap();
            }
            if matches!(action, Action::Reopen) {
                session.execute("comment.resolve", &json!({"index": 0, "resolved": true})).unwrap();
            }
            session.execute("slide.go", &json!({"index": 0})).unwrap();
            let builder = egui_kittest::Harness::builder().with_size(egui::vec2(1440.0, 900.0));
            let mut h = crate::test_harness::harness_with(session, crate::Services::default(), builder, |_| {});
            h.state_mut().run("view.pane", json!({"pane": "comments"})).unwrap();
            h.run_steps(3);
            let before = h.state().session.active().unwrap().doc.clone();
            // The second card's controls are the last of their kind in the pane.
            let (role, label) = match action {
                Action::Reply => (Access::TextInput, &words.reply),
                Action::Resolve => (Access::Button, &words.resolve),
                Action::Reopen => (Access::Button, &words.reopen),
                Action::Delete | Action::Select => (Access::Button, &words.delete),
            };
            h.query_all_by_role_and_label(role, label.as_str()).last().expect("the second card's control").click();
            h.run_steps(3);
            if matches!(action, Action::Reply) {
                h.query_all_by_role_and_label(role, label.as_str()).last().expect("the second card's reply box").type_text("Done");
                h.run_steps(2);
                h.key_press(egui::Key::Enter);
                h.run_steps(3);
            }
            let doc = &h.state().session.active().unwrap().doc;
            assert_eq!(doc.slides[0].comments, before.slides[0].comments, "{action:?} leaves the first slide's comment alone");
            let (was, now) = (&before.slides[1].comments, &doc.slides[1].comments);
            match action {
                Action::Reply => assert!(now[0].replies.iter().any(|reply| reply.text == "Done"), "the reply is on the second card's comment"),
                Action::Resolve | Action::Reopen => assert_ne!(now[0].resolved, was[0].resolved, "{action:?} flips the second comment"),
                Action::Delete | Action::Select => assert!(now.len() < was.len(), "the second comment is deleted"),
            }
        }
    }

    #[test]
    fn comment_edits_send_their_commands_and_keep_the_focus() {
        let cases = [
            (Action::Select, (1, 1), (0, 2)),
            (Action::Reply, (1, 1), (0, 2)),
            (Action::Resolve, (1, 1), (0, 2)),
            (Action::Reopen, (1, 1), (0, 2)),
            (Action::Delete, (0, 0), (0, 2)),
            (Action::Delete, (0, 2), (0, 2)),
            (Action::Delete, (1, 0), (0, 2)),
        ];
        for (action, target, focus) in cases {
            let mut session = Session::with_new();
            session.execute("slide.new", &json!({"layout": "blank"})).unwrap();
            for (slide, count) in [(0, 3), (1, 2)] {
                session.execute("slide.go", &json!({"index": slide})).unwrap();
                for index in 0..count {
                    session.execute("comment.add", &json!({"text": format!("Note {slide}/{index}")})).unwrap();
                }
            }
            if matches!(action, Action::Reopen) {
                session.execute("slide.go", &json!({"index": target.0})).unwrap();
                session.execute("comment.resolve", &json!({"index": target.1, "resolved": true})).unwrap();
            }
            session.execute("slide.go", &json!({"index": focus.0})).unwrap();
            let mut harness = crate::test_harness::harness(session, crate::Services::default());
            focus_comment(harness.state_mut(), focus.0, focus.1);
            let before = harness.state().session.active().unwrap().doc.clone();
            let reply = "A reply on the other slide";
            for edit in panel_edits(&before, target, action, reply) {
                apply(harness.state_mut(), edit);
            }
            let app = harness.state();
            let st = app.session.active().unwrap();
            let original = &before.slides[target.0].comments[target.1];
            match action {
                Action::Select => assert!(Arc::ptr_eq(&before, &st.doc)),
                Action::Reply => {
                    let edited = &st.doc.slides[target.0].comments[target.1];
                    assert_eq!(edited.replies.len(), original.replies.len() + 1, "a reply is applied once across both passes");
                    assert_eq!(edited.replies.last().unwrap().text, reply);
                }
                Action::Resolve | Action::Reopen => assert_ne!(st.doc.slides[target.0].comments[target.1].resolved, original.resolved),
                Action::Delete => assert!(st.doc.slides[target.0].comments.len() < before.slides[target.0].comments.len()),
            }
            for (slide, page) in before.slides.iter().enumerate() {
                let mut expected = page.comments.clone();
                if slide == target.0 {
                    match action {
                        Action::Delete => {
                            expected.remove(target.1);
                        }
                        Action::Reply => {
                            expected[target.1].replies = st.doc.slides[slide].comments[target.1].replies.clone();
                        }
                        Action::Resolve | Action::Reopen => expected[target.1].resolved = !expected[target.1].resolved,
                        Action::Select => {}
                    }
                }
                assert_eq!(st.doc.slides[slide].comments, expected, "{action:?} edits only its target");
            }
            let wanted = if matches!(action, Action::Delete) { focus } else { target };
            let text = &before.slides[wanted.0].comments[wanted.1].text;
            let expected = st.doc.slides[wanted.0].comments.iter().position(|comment| &comment.text == text).map(|index| (wanted.0, index));
            assert_eq!(app.ui.comment_focus, expected, "{action:?} preserves comment identity through index shifts");
            assert_eq!(st.selection.slide, target.0, "the command acts on the card's slide");
            assert_eq!(app.comments_pane.selected.lead, expected.and_then(|(slide, index)| thread_id(slide, index)));
        }
    }
}
