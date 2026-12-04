//! The sortable column headers of the activity table.

use leptos::prelude::*;

use super::sort::{ActivityCompare, SortDirection, SortState};

/// A sortable table header. Reads sort state through the `sort` getter so the
/// direction glyph and `aria-sort` stay reactive, and never touches signals
/// directly: it reports clicks through `on_click`. Its label identifies the
/// column in the sort state.
#[component]
pub(super) fn SortableHeader(
    label: &'static str,
    compare: ActivityCompare,
    sort: impl Fn() -> Option<SortState> + Send + Sync + Copy + 'static,
    on_click: Callback<(&'static str, ActivityCompare)>,
) -> impl IntoView {
    let onclick = move |_| on_click.run((label, compare));
    let direction = move || {
        sort()
            .filter(|state| state.key == label)
            .map(|state| state.direction)
    };
    let aria_sort = move || match direction() {
        Some(SortDirection::Ascending) => Some("ascending"),
        Some(SortDirection::Descending) => Some("descending"),
        None => None,
    };
    let glyph = move || match direction() {
        Some(SortDirection::Ascending) => Some("▲"),
        Some(SortDirection::Descending) => Some("▼"),
        None => None,
    };

    view! {
        <th scope="col" aria-sort=aria_sort>
            <button type="button" class="activity-sort-header" on:click=onclick>
                {label}
                <span class="activity-sort-glyph">{glyph}</span>
            </button>
        </th>
    }
}
