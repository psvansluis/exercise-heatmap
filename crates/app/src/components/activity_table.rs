use crate::{
    format::{OptionDisplayExt, format_distance, format_duration},
    selection::{IncludedMap, is_included},
    utils::event_input_element,
};
use exercise_domain::{ActivityEntry, ActivityId, ActivityType};
use indexmap::{IndexMap, IndexSet};
use leptos::prelude::*;
use web_sys::Event;

struct ActivityTableRow {
    id: ActivityId,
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
            id: entry.activity.id.clone(),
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

    view! {
        <Show when=move || !activities.with(|activities| activities.is_empty()) >
            <div class="activity-table-scroll" role="region" aria-label="Imported activity results" tabindex="0">
                <table class="activity-table">
                    <thead>
                        <tr>
                            <th scope="col" class="activity-select-col">"Map"</th>
                            <th scope="col">"Filter"</th>
                            <th scope="col">"Activity name"</th>
                            <th scope="col">"Timestamp"</th>
                            <th scope="col">"Activity type"</th>
                            <th scope="col">"Distance"</th>
                            <th scope="col">"Elapsed time"</th>
                            <th scope="col">"Timer time"</th>
                            <th scope="col">"Track"</th>
                        </tr>
                    </thead>
                    <tbody>
                        {move || {
                            activities.with(|activities| {
                                included.with(|included| {
                                    activity_rows(
                                        activities,
                                        included,
                                        filtered_ids,
                                        on_toggle,
                                    )
                                })
                            })
                        }}
                    </tbody>
                </table>
            </div>
        </Show>
    }
}

fn activity_rows(
    activities: &IndexMap<ActivityId, ActivityEntry>,
    included: &IncludedMap,
    filtered_ids: Memo<IndexSet<ActivityId>>,
    on_toggle: Callback<(ActivityId, bool)>,
) -> impl IntoView + use<> {
    activities
        .values()
        .map(|entry| {
            view! {
                <ActivityRow
                    row=ActivityTableRow::new(entry)
                    included=is_included(included, &entry.activity.id)
                    on_toggle=on_toggle
                    filtered_ids=filtered_ids
                />
            }
        })
        .collect_view()
}

/// A single table row. All values are static per render; the filter indicator
/// carries its own reactive closure so filter changes update it without
/// re-rendering the rest of the table. The checkbox is likewise rebuilt by the
/// parent whenever the `included` signal changes. The row never touches
/// signals directly: it reports toggles through `on_toggle`.
#[component]
fn ActivityRow(
    row: ActivityTableRow,
    included: bool,
    on_toggle: Callback<(ActivityId, bool)>,
    filtered_ids: Memo<IndexSet<ActivityId>>,
) -> impl IntoView {
    let id = row.id;
    let element_id = id.0.clone();
    let passes_filters_id = id.clone();
    let aria_label = format!("Include {} on map", row.name);
    let on_change = move |event: Event| {
        if let Some(checked) = event_checked(&event) {
            on_toggle.run((id.clone(), checked));
        }
    };
    let filtered_label = move || match filtered_ids.with(|ids| ids.contains(&passes_filters_id)) {
        true => "✓",
        false => "✗",
    };

    view! {
        <tr>
            <td class="activity-select-cell">
                <input
                    id=element_id
                    type="checkbox"
                    class="activity-map-checkbox"
                    prop:checked=included
                    disabled=!row.can_include_on_map
                    aria-label=aria_label
                    on:change=on_change
                />
            </td>
            <td>{filtered_label}</td>
            <td>{row.name}</td>
            <td>{row.timestamp}</td>
            <td>{row.activity_type}</td>
            <td>{row.distance}</td>
            <td>{row.elapsed_duration}</td>
            <td>{row.timer_duration}</td>
            <td class="activity-result">{row.status}</td>
        </tr>
    }
}

/// Checkbox state after a change event, or `None` if the event target was not
/// an input element.
fn event_checked(event: &Event) -> Option<bool> {
    event_input_element(event).map(|input| input.checked())
}

fn display_activity_type(activity_type: &ActivityType) -> String {
    match activity_type {
        ActivityType::Run => "Run".into(),
        ActivityType::Walk => "Walk".into(),
        ActivityType::Hike => "Hike".into(),
        ActivityType::Ride => "Ride".into(),
        ActivityType::Swim => "Swim".into(),
        ActivityType::Other(raw) => raw.clone(),
    }
}
