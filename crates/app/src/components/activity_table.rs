use crate::{
    format::{OptionDisplayExt, format_distance, format_duration},
    utils::event_input_element,
};
use exercise_domain::{Activity, ActivityEntry, ActivityId, ActivityType};
use indexmap::{IndexMap, IndexSet};
use leptos::{leptos_dom::logging::console_warn, prelude::*};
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

impl From<&ActivityEntry> for ActivityTableRow {
    fn from(entry: &ActivityEntry) -> Self {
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

impl From<ActivityEntry> for ActivityTableRow {
    fn from(entry: ActivityEntry) -> Self {
        Self::from(&entry)
    }
}

impl From<&Activity> for ActivityTableRow {
    fn from(activity: &Activity) -> Self {
        Self::from(&ActivityEntry::new(activity.clone(), None))
    }
}

impl From<Activity> for ActivityTableRow {
    fn from(activity: Activity) -> Self {
        Self::from(&activity)
    }
}

#[component]
pub fn ActivityTable(
    activities: ReadSignal<IndexMap<ActivityId, ActivityEntry>>,
    excluded_ids: RwSignal<IndexSet<ActivityId>>,
    filtered_ids: Memo<IndexSet<ActivityId>>,
) -> impl IntoView {
    view! {
        <Show when=move || !activities.with(|activities| activities.is_empty()) >
            <div class="activity-table-scroll" role="region" aria-label="Imported activity results" tabindex="0">
                <table class="activity-table">
                    <thead>
                        <tr>
                            <th scope="col" class="activity-select-col">"Map"</th>
                            <th scope="col">"Passes filters"</th>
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
                            activities.with(|map| {
                                map.values()
                                    .map(ActivityTableRow::from)
                                    .map(|row| {
                                        view! {
                                            <ActivityRow
                                                row=row
                                                excluded_ids=excluded_ids
                                                filtered_ids=filtered_ids
                                            />
                                        }
                                    })
                                    .collect_view()
                            })
                        }}
                    </tbody>
                </table>
            </div>
        </Show>
    }
}

/// A single table row. All values are static per render; the checkbox and the
/// filter indicator carry their own reactive closures so they update without
/// re-rendering the rest of the table.
#[component]
fn ActivityRow(
    row: ActivityTableRow,
    excluded_ids: RwSignal<IndexSet<ActivityId>>,
    filtered_ids: Memo<IndexSet<ActivityId>>,
) -> impl IntoView {
    let id = row.id;
    let passes_filters_id = id.clone();
    let aria_label = format!("Include {} on map", row.name);

    view! {
        <tr>
            <td class="activity-select-cell">
                <input
                    id=id.0.clone()
                    type="checkbox"
                    class="activity-map-checkbox"
                    prop:checked=move || !excluded_ids.with(|ids| ids.contains(&id))
                    disabled=!row.can_include_on_map
                    aria-label=aria_label
                    on:change=move |event| toggle_activity(event, &excluded_ids)
                />
            </td>
            <td>{move || {
                if filtered_ids.with(|ids| ids.contains(&passes_filters_id)) {
                    "✓"
                } else {
                    ""
                }
            }}</td>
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

fn toggle_activity(event: Event, excluded_ids: &RwSignal<IndexSet<ActivityId>>) {
    let Some(input) = event_input_element(&event) else {
        console_warn("No input element found for event");
        return;
    };

    let id = ActivityId(input.id());
    let activity_checked = input.checked();
    excluded_ids.update(|ids| {
        if activity_checked {
            ids.shift_remove(&id);
        } else {
            ids.insert(id);
        }
    });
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
