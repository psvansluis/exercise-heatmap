//! The imported-activities table: sortable headers, keyed row rendering, and
//! the sort state owned by the root component.

mod row;
mod sort;
mod sortable_header;

use crate::selection::{IncludedMap, is_included};
use exercise_domain::{ActivityEntry, ActivityId};
use indexmap::{IndexMap, IndexSet};
use leptos::prelude::*;

use row::{ActivityRow, ActivityTableRow};
use sort::{
    ActivityCompare, SortDirection, SortState, compare_distance, compare_timer_duration,
    compare_timestamp, sort_entries,
};
use sortable_header::SortableHeader;

#[component]
pub fn ActivityTable(
    activities: ReadSignal<IndexMap<ActivityId, ActivityEntry>>,
    included: RwSignal<IncludedMap>,
    filtered_ids: Memo<IndexSet<ActivityId>>,
) -> impl IntoView {
    // One write-site for `included`, fed by row checkbox events.
    let on_toggle = Callback::new(move |(id, checked): (ActivityId, bool)| {
        included.update(|map| {
            map.insert(id, checked);
        });
    });

    // Sort state is owned here and never leaves this component; children
    // receive it as plain data and report clicks through `on_sort`.
    let sort = RwSignal::new(Option::<SortState>::default());

    // One write-site for `sort`: a first click on a column sorts ascending,
    // the next toggles, and the third clears back to insertion order.
    let on_sort = Callback::new(move |(key, compare): (&'static str, ActivityCompare)| {
        sort.update(|current| {
            *current = match *current {
                Some(state) if state.key == key => match state.direction {
                    SortDirection::Ascending => Some(SortState {
                        key,
                        compare,
                        direction: SortDirection::Descending,
                    }),
                    SortDirection::Descending => None,
                },
                _ => Some(SortState {
                    key,
                    compare,
                    direction: SortDirection::Ascending,
                }),
            };
        });
    });

    view! {
        <div class="activity-table-scroll" role="region" aria-label="Imported activity results" tabindex="0">
            <table class="activity-table">
                <thead>
                    <tr>
                        <th scope="col" class="activity-select-col">"Map"</th>
                        <th scope="col">"Activity name"</th>
                        <SortableHeader label="Timestamp" compare=compare_timestamp sort=move || sort.get() on_click=on_sort />
                        <th scope="col">"Activity type"</th>
                        <SortableHeader label="Distance" compare=compare_distance sort=move || sort.get() on_click=on_sort />
                        <th scope="col">"Elapsed time"</th>
                        <SortableHeader label="Timer time" compare=compare_timer_duration sort=move || sort.get() on_click=on_sort />
                        <th scope="col">"Track"</th>
                    </tr>
                </thead>
                <tbody>
                    <For
                        // Only order inputs are read here, so checkbox
                        // toggles never re-run the diff.
                        each=move || activities.with(|entries| sorted_ids(entries, sort.get()))
                        key=|id: &ActivityId| id.clone()
                        children=row_children(activities, included, filtered_ids, on_toggle)
                    />
                </tbody>
            </table>
        </div>
    }
}

/// Row order for the table: the activities map's insertion order, or sorted
/// by the active sort state. Ties keep insertion order, and missing values
/// order as the smallest value of their column.
fn sorted_ids(
    activities: &IndexMap<ActivityId, ActivityEntry>,
    sort: Option<SortState>,
) -> Vec<ActivityId> {
    let mut entries: Vec<&ActivityEntry> = activities.values().collect();
    if let Some(state) = sort {
        sort_entries(&mut entries, state);
    }
    entries
        .into_iter()
        .map(|entry| entry.activity.id.clone())
        .collect()
}

/// Supplies the `children` prop of the tbody `<For>` loop. For each activity
/// id, builds the row once: the memo re-derives display data when the entry
/// changes, and the checkbox reads `included` reactively. The row view is
/// type-erased because `impl Fn(A) -> impl IntoView` signatures cannot carry
/// the `Send + Clone` bounds the `<For>` children closure needs.
fn row_children(
    activities: ReadSignal<IndexMap<ActivityId, ActivityEntry>>,
    included: RwSignal<IncludedMap>,
    filtered_ids: Memo<IndexSet<ActivityId>>,
    on_toggle: Callback<(ActivityId, bool)>,
) -> impl Fn(ActivityId) -> AnyView + Send + Clone + 'static {
    move |id: ActivityId| {
        let row_id = id.clone();
        let included_id = id.clone();
        let row = Memo::new(move |_| {
            activities.with(|entries| entries.get(&row_id).map(ActivityTableRow::new))
        });
        let included_row = move || included.with(|map| is_included(map, &included_id));
        view! {
            <ActivityRow
                id=id
                row=row
                included=included_row
                on_toggle=on_toggle
                filtered_ids=filtered_ids
            />
        }
        .into_any()
    }
}
