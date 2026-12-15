// Iconoir glyphs for the import panel: every icon is an `iconoir-*` CSS
// mask (currentColor, 1em) from the runtime-loaded Iconoir package —
// see the "Iconography" section in DESIGN.md.

use leptos::prelude::*;

use super::FileKind;

pub(super) fn import_icon() -> impl IntoView {
    glyph("iconoir-import")
}

pub(super) fn trash_icon() -> impl IntoView {
    glyph("iconoir-trash")
}

pub(super) fn check_icon() -> impl IntoView {
    glyph("iconoir-check")
}

pub(super) fn alert_icon() -> impl IntoView {
    glyph("iconoir-warning-triangle")
}

pub(super) fn file_type_icon(kind: FileKind) -> impl IntoView {
    match kind {
        FileKind::Gpx => glyph("iconoir-path-arrow"),
        FileKind::Fit => glyph("iconoir-wristwatch"),
        FileKind::Zip => glyph("iconoir-archive"),
    }
}

fn glyph(class: &'static str) -> impl IntoView {
    view! { <i class=format!("import-glyph {class}") aria-hidden="true"></i> }
}
