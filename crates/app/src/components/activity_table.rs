use crate::{
    format::{OptionDisplayExt, format_distance, format_duration},
    selection::{IncludedMap, is_included},
    utils::event_element,
};
use exercise_domain::{Activity, ActivityEntry, ActivityId, ActivityType};
use indexmap::{IndexMap, IndexSet};
use leptos::prelude::*;
use std::cmp::Ordering;
use web_sys::{Event, HtmlInputElement};

/// Comparison between two activities on raw domain values, never on the
/// pre-formatted display strings.
type ActivityCompare = fn(&Activity, &Activity) -> Ordering;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SortDirection {
    Ascending,
    Descending,
}

impl SortDirection {
    fn apply(self, ordering: Ordering) -> Ordering {
        match self {
            Self::Ascending => ordering,
            Self::Descending => ordering.reverse(),
        }
    }
}

/// One active sort. `key` is the column's header label and identifies the
/// column, so headers can find themselves in the state and re-clicks can
/// toggle direction.
#[derive(Clone, Copy, Debug)]
struct SortState {
    key: &'static str,
    compare: ActivityCompare,
    direction: SortDirection,
}

/// Optional comparison with missing values ordered as the smallest value.
/// The comparison closure is injected because `f64` needs `total_cmp` while
/// `DateTime<Utc>` uses `Ord`.
fn cmp_option<T>(a: Option<T>, b: Option<T>, cmp: impl Fn(&T, &T) -> Ordering) -> Ordering {
    match (a, b) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Less,
        (Some(_), None) => Ordering::Greater,
        (Some(x), Some(y)) => cmp(&x, &y),
    }
}

fn compare_timestamp(x: &Activity, y: &Activity) -> Ordering {
    cmp_option(x.started_at, y.started_at, Ord::cmp)
}

fn compare_timer_duration(x: &Activity, y: &Activity) -> Ordering {
    cmp_option(
        x.timer_duration_seconds,
        y.timer_duration_seconds,
        |l, r| l.total_cmp(r),
    )
}

fn compare_distance(x: &Activity, y: &Activity) -> Ordering {
    cmp_option(x.distance_meters, y.distance_meters, |l, r| l.total_cmp(r))
}

/// Presentation data for one row, pre-formatted from the domain entry.
/// `PartialEq` lets the per-row memo skip notification when an entry update
/// does not change any displayed value.
#[derive(Clone, PartialEq)]
struct ActivityTableRow {
    name: String,
    timestamp: String,
    activity_type: String,
    distance: String,
    elapsed_duration: String,
    timer_duration: String,
    status: String,
    can_include_on_map: bool,
}

impl ActivityTableRow {
    /// Presentation row for an entry, with all domain values pre-formatted.
    fn new(entry: &ActivityEntry) -> Self {
        let can_include = entry.can_include_on_map();
        let track_status = if can_include {
            "Track available"
        } else {
            "Metadata only"
        };
        Self {
            name: entry.activity.name.as_deref().or_dash(),
            timestamp: entry.activity.started_at.format_or_dash(|t| t.to_rfc3339()),
            activity_type: display_activity_type(&entry.activity.activity_type),
            distance: entry
                .activity
                .distance_meters
                .format_or_dash(format_distance),
            elapsed_duration: entry
                .activity
                .elapsed_duration_seconds
                .format_or_dash(format_duration),
            timer_duration: entry
                .activity
                .timer_duration_seconds
                .format_or_dash(format_duration),
            status: track_status.into(),
            can_include_on_map: can_include,
        }
    }
}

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
                        each=move || activities.with(|entries| sorted_ids(entries, sort.get()))
                        key=|id: &ActivityId| id.clone()
                        children=row_children(activities, included, filtered_ids, on_toggle)
                    />
                </tbody>
            </table>
        </div>
    }
}

/// Stable sort of display entries by raw domain values; ties keep insertion
/// order. Missing values order as the smallest value of their column.
fn sort_entries(entries: &mut [&ActivityEntry], state: SortState) {
    entries.sort_by(|a, b| {
        state
            .direction
            .apply((state.compare)(&a.activity, &b.activity))
    });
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

/// A sortable table header. Reads sort state through the `sort` getter so the
/// direction glyph and `aria-sort` stay reactive, and never touches signals
/// directly: it reports clicks through `on_click`. Its label identifies the
/// column in the sort state.
#[component]
fn SortableHeader(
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

/// A single table row, rendered once per activity id by the keyed `<For>`
/// loop. Display data is read through the `row` memo and checkbox state
/// through the `included` getter, so entry updates and toggles reach the row
/// without rebuilding it. The row reports toggles through `on_toggle` and
/// never writes signals directly.
#[component]
fn ActivityRow(
    id: ActivityId,
    row: Memo<Option<ActivityTableRow>>,
    included: impl Fn() -> bool + Send + Sync + 'static,
    on_toggle: Callback<(ActivityId, bool)>,
    filtered_ids: Memo<IndexSet<ActivityId>>,
) -> impl IntoView {
    let element_id = id.0.clone();
    let toggle_id = id.clone();
    let filter_id = id.clone();
    let on_change = move |event: Event| {
        if let Some(checked) = event_checked(&event) {
            on_toggle.run((toggle_id.clone(), checked));
        }
    };
    let is_filtered = move || !filtered_ids.with(|ids| ids.contains(&filter_id));
    let aria_label = move || row.with(|r| r.as_ref().map(|r| format!("Include {} on map", r.name)));
    let disabled = move || row.with(|r| r.as_ref().is_none_or(|r| !r.can_include_on_map));
    // The value cells are one dynamic chunk, rebuilt whenever the row memo
    // changes — which, via `PartialEq`, only happens when a displayed value
    // changed. The checkbox stays static and updates through its props.
    // Cells render nothing while the memo is `None`, which only happens
    // transiently before the For loop removes a row whose entry was deleted.
    let cells = move || {
        row.get().map(|r| {
            view! {
                <td>{r.name}</td>
                <td>{r.timestamp}</td>
                <td>{r.activity_type}</td>
                <td>{r.distance}</td>
                <td>{r.elapsed_duration}</td>
                <td>{r.timer_duration}</td>
                <td class="activity-result">{r.status}</td>
            }
        })
    };

    view! {
        <tr class:filter-dimmed=is_filtered>
            <td class="activity-select-cell">
                <input
                    id=element_id
                    type="checkbox"
                    class="activity-map-checkbox"
                    prop:checked=included
                    prop:disabled=disabled
                    aria-label=aria_label
                    on:change=on_change
                />
            </td>
            {cells}
        </tr>
    }
}

/// Checkbox state after a change event, or `None` if the event target was not
/// an input element.
fn event_checked(event: &Event) -> Option<bool> {
    event_element::<HtmlInputElement>(event).map(|input| input.checked())
}

fn display_activity_type(activity_type: &ActivityType) -> String {
    match activity_type {
        ActivityType::Run => "Run".into(),
        ActivityType::Walk => "Walk".into(),
        ActivityType::Ride => "Ride".into(),
        ActivityType::Swim => "Swim".into(),
        ActivityType::Other(raw) => raw.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{TimeZone, Utc};
    use exercise_domain::{Activity, ActivitySource};

    fn entry(
        id: &str,
        started_at: Option<i64>,
        timer: Option<f64>,
        distance: Option<f64>,
    ) -> ActivityEntry {
        ActivityEntry::new(
            Activity {
                id: ActivityId(id.into()),
                source: ActivitySource::ImportedFile,
                source_id: None,
                name: None,
                activity_type: ActivityType::Run,
                started_at: started_at.map(|unix| Utc.timestamp_opt(unix, 0).unwrap()),
                elapsed_duration_seconds: None,
                timer_duration_seconds: timer,
                distance_meters: distance,
                bounds: None,
            },
            None,
        )
    }

    fn ids(entries: &[&ActivityEntry]) -> Vec<String> {
        entries.iter().map(|e| e.activity.id.0.clone()).collect()
    }

    fn sort_ids(
        entries: &mut Vec<&ActivityEntry>,
        compare: ActivityCompare,
        direction: SortDirection,
    ) -> Vec<String> {
        sort_entries(
            entries,
            SortState {
                key: "test",
                compare,
                direction,
            },
        );
        ids(entries)
    }

    #[test]
    fn missing_values_sort_as_smallest_in_both_directions() {
        let a = entry("a", None, Some(10.0), None);
        let b = entry("b", Some(0), None, Some(1.0));
        let mut entries = vec![&a, &b];

        let asc = sort_ids(&mut entries, compare_timestamp, SortDirection::Ascending);
        assert_eq!(asc, vec!["a", "b"]);

        let desc = sort_ids(&mut entries, compare_timestamp, SortDirection::Descending);
        assert_eq!(desc, vec!["b", "a"]);
    }

    #[test]
    fn sorts_by_each_column() {
        let a = entry("a", Some(100), Some(30.0), Some(5_000.0));
        let b = entry("b", Some(200), Some(10.0), Some(9_000.0));
        let c = entry("c", Some(300), Some(20.0), Some(7_000.0));
        let mut entries = vec![&a, &b, &c];

        let by_timestamp = sort_ids(&mut entries, compare_timestamp, SortDirection::Ascending);
        assert_eq!(by_timestamp, vec!["a", "b", "c"]);

        let by_timer = sort_ids(
            &mut entries,
            compare_timer_duration,
            SortDirection::Descending,
        );
        assert_eq!(by_timer, vec!["a", "c", "b"]);

        let by_distance = sort_ids(&mut entries, compare_distance, SortDirection::Ascending);
        assert_eq!(by_distance, vec!["a", "c", "b"]);
    }

    #[test]
    fn ties_keep_insertion_order_in_both_directions() {
        let a = entry("a", Some(0), Some(5.0), None);
        let b = entry("b", Some(0), Some(5.0), None);

        // Each direction sorts from the table's insertion order, so equal
        // keys keep that order instead of being reversed.
        let mut asc_entries = vec![&a, &b];
        let asc = sort_ids(
            &mut asc_entries,
            compare_timer_duration,
            SortDirection::Ascending,
        );
        assert_eq!(asc, vec!["a", "b"]);

        let mut desc_entries = vec![&a, &b];
        let desc = sort_ids(
            &mut desc_entries,
            compare_timer_duration,
            SortDirection::Descending,
        );
        assert_eq!(desc, vec!["a", "b"]);
    }
}
