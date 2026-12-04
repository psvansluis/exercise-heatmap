//! One table row: presentation data derived from the domain entry, and the
//! `<tr>` component rendered by the keyed `<For>` loop in `mod.rs`.

use crate::{
    format::{OptionDisplayExt, format_distance, format_duration},
    utils::event_element,
};
use exercise_domain::{ActivityEntry, ActivityId, ActivityType};
use indexmap::IndexSet;
use leptos::prelude::*;
use std::sync::LazyLock;
use web_sys::{Event, HtmlInputElement};

use super::thumbnail::{VIEWBOX, track_thumbnail_path};
use crate::components::maplibre_map::colors::ActivityColors;

/// The map layer's per-type track palette, reused for thumbnail strokes so the
/// table and the map colour activities identically.
static TRACK_COLORS: LazyLock<ActivityColors> = LazyLock::new(ActivityColors::default_palette);

/// A drawable route thumbnail for the Track cell: the SVG path inside the
/// thumbnail view box and the stroke colour for the activity's type.
#[derive(Clone, PartialEq)]
pub(super) struct TrackThumbnail {
    path: String,
    stroke: String,
}

/// Presentation data for one row, pre-formatted from the domain entry.
/// `PartialEq` lets the per-row memo skip notification when an entry update
/// does not change any displayed value.
#[derive(Clone, PartialEq)]
pub(super) struct ActivityTableRow {
    name: String,
    timestamp: String,
    activity_type: String,
    distance: String,
    elapsed_duration: String,
    timer_duration: String,
    thumbnail: Option<TrackThumbnail>,
    can_include_on_map: bool,
}

impl ActivityTableRow {
    /// Presentation row for an entry, with all domain values pre-formatted.
    pub(super) fn new(entry: &ActivityEntry) -> Self {
        let can_include = entry.can_include_on_map();
        let thumbnail = entry.track.as_ref().and_then(|track| {
            track_thumbnail_path(track).map(|path| TrackThumbnail {
                path,
                stroke: TRACK_COLORS.hex_for(&entry.activity.activity_type),
            })
        });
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
            thumbnail,
            can_include_on_map: can_include,
        }
    }
}

/// A single table row, rendered once per activity id by the keyed `<For>`
/// loop. Display data is read through the `row` memo and checkbox state
/// through the `included` getter, so entry updates and toggles reach the row
/// without rebuilding it. The row reports toggles through `on_toggle` and
/// never writes signals directly.
#[component]
pub(super) fn ActivityRow(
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
            let track_cell = match r.thumbnail {
                Some(thumbnail) => view! {
                    <svg
                        class="track-thumb"
                        viewBox=VIEWBOX
                        role="img"
                        aria-label="Route preview"
                    >
                        <path d=thumbnail.path stroke=thumbnail.stroke />
                    </svg>
                }
                .into_any(),
                None => view! {
                    <svg
                        class="track-thumb track-thumb-empty"
                        viewBox=VIEWBOX
                        role="img"
                        aria-label="No route preview"
                    >
                        <rect x="1.5" y="1.5" width="45" height="29" rx="5" />
                    </svg>
                }
                .into_any(),
            };
            view! {
                <td>{r.name}</td>
                <td>{r.timestamp}</td>
                <td>{r.activity_type}</td>
                <td>{r.distance}</td>
                <td>{r.elapsed_duration}</td>
                <td>{r.timer_duration}</td>
                <td class="activity-track-cell">{track_cell}</td>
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
