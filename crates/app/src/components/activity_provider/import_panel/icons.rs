// One authored icon set for the import panel: 16×16, 1.5 stroke, round
// caps, currentColor, so every glyph shares weight and voice.

use leptos::prelude::*;

use super::FileKind;

pub(super) fn import_icon() -> impl IntoView {
    icon("M8 2.5 v6.5 M5 6.5 l3 3 3-3 M2.5 11 v1.5 a1 1 0 0 0 1 1 h9 a1 1 0 0 0 1-1 V11")
}

pub(super) fn trash_icon() -> impl IntoView {
    icon("M3 4.5 h10 M6 4.5 V3.5 a1 1 0 0 1 1-1 h2 a1 1 0 0 1 1 1 v1 M4.5 4.5 l.7 8.5 a1 1 0 0 0 1 .9 h3.6 a1 1 0 0 0 1-.9 l.7-8.5 M6.7 7.5 v3.5 M9.3 7.5 v3.5")
}

pub(super) fn check_icon() -> impl IntoView {
    icon("M3.5 8.5 l3 3 6-7")
}

pub(super) fn alert_icon() -> impl IntoView {
    icon("M8 2.8 l6.2 10.2 a.7.7 0 0 1-.6 1.1 H2.4 a.7.7 0 0 1-.6-1.1 Z M8 6.5 v3 M8 11.4 v.01")
}

pub(super) fn file_type_icon(kind: FileKind) -> impl IntoView {
    match kind {
        FileKind::Gpx => icon("M3 13 C 6 13 6 8 9 8 S 12 3 13 3 M3 13 h.01 M13 3 h.01"),
        FileKind::Fit => icon("M6 4.5 V2.5 h4 v2 M6 11.5 v2 h4 v-2 M4 4.5 h8 v7 H4 Z M8 6.8 v1.8 h1.6"),
        FileKind::Zip => icon("M2.5 3 h11 v3 h-11 Z M3.5 6 v6.5 a1 1 0 0 0 1 1 h7 a1 1 0 0 0 1-1 V6 M6.5 8.5 h3"),
    }
}

fn icon(path: &'static str) -> impl IntoView {
    view! {
        <svg viewBox="0 0 16 16" fill="none" stroke="currentColor"
            stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"
            aria-hidden="true">
            <path d=path />
        </svg>
    }
}
