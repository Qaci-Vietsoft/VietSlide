//! Missing-font notices posted once per opened presentation.

use crate::SlideApp;

/// The notice for fonts a presentation uses that aren't installed, or `None` when all are.
pub fn missing_fonts_message(fonts: &[String]) -> Option<String> {
    let fmt = crate::i18n::fmt;
    let names = match fonts {
        [] => return None,
        [a] => a.clone(),
        [a, b] => fmt(tl!("{a} and {b}"), &[("a", a), ("b", b)]),
        [a, b, c] => fmt(tl!("{a}, {b} and {c}"), &[("a", a), ("b", b), ("c", c)]),
        [a, b, c, rest @ ..] => fmt(tl!("{a}, {b}, {c} and {n} more"), &[("a", a), ("b", b), ("c", c), ("n", &rest.len().to_string())]),
    };
    let message = if fonts.len() == 1 {
        tl!("{names} isn't installed on this computer. Text that uses it is shown in a similar font.")
    } else {
        tl!("{names} aren't installed on this computer. Text that uses them is shown in a similar font.")
    };
    Some(fmt(message, &[("names", &names)]))
}

/// Notify about the active presentation's missing fonts, once per opened document.
pub fn note_missing_fonts(app: &mut SlideApp) {
    let Some(d) = app.session.active() else { return };
    if !app.fonts_noted.insert(d.uid) {
        return;
    }
    if let Some(text) = missing_fonts_message(&d.missing_fonts) {
        app.notify(text);
    }
}
