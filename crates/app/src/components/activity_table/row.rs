//! One table row: presentation data derived from the domain entry, and the
//! `<tr>` component rendered by the keyed `<For>` loop in `mod.rs`.

use crate::{
    format::{OptionDisplayExt, format_distance, format_duration, format_timestamp},
    utils::event_element,
};
use chrono::Local;
use exercise_domain::{ActivityEntry, ActivityId, ActivityType, Coordinate, Track};
use indexmap::IndexSet;
use leptos::prelude::*;
use web_sys::{Event, HtmlInputElement};

use super::activity_type_badge::ActivityTypeBadge;
use super::thumbnail::TrackThumbnail;

/// Presentation data for one row, pre-formatted from the domain entry.
/// `PartialEq` lets the per-row memo skip notification when an entry update
/// does not change any displayed value.
#[derive(Clone, PartialEq)]
pub(super) struct ActivityTableRow {
    name: String,
    timestamp: String,
    activity_type: ActivityType,
    distance: String,
    timer: String,
    elapsed: Option<String>,
    can_include_on_map: bool,
}

impl ActivityTableRow {
    /// Presentation row for an entry, with all domain values pre-formatted.
    pub(super) fn new(entry: &ActivityEntry) -> Self {
        let can_include = entry.can_include_on_map();
        let elapsed = entry.activity.elapsed_duration_seconds;
        let timer = entry.activity.timer_duration_seconds;
        // The moving (timer) time is the primary measure; elapsed follows in
        // brackets. Either value alone still reads on its own.
        let (timer, elapsed) = match (elapsed, timer) {
            (Some(e), Some(t)) => (
                format_duration(t),
                Some(format!("({})", format_duration(e))),
            ),
            (None, Some(t)) => (format_duration(t), None),
            (Some(e), None) => (String::new(), Some(format!("({})", format_duration(e)))),
            (None, None) => (crate::format::EMPTY_DASH.to_string(), None),
        };
        Self {
            name: entry.activity.name.as_deref().or_dash(),
            timestamp: entry
                .activity
                .started_at
                .format_or_dash(|t| format_timestamp(t.with_timezone(&Local))),
            activity_type: entry.activity.activity_type.clone(),
            distance: entry
                .activity
                .distance_meters
                .format_or_dash(format_distance),
            timer,
            elapsed,
            can_include_on_map: can_include,
        }
    }
}

/// A single table row, rendered once per activity id by the keyed `<For>`
/// loop. The row owns its presentation: display data is derived from the
/// `entry` memo into `ActivityTableRow`, and the track cell into the
/// `TrackThumbnail` component, so the caller supplies only the entry. Toggles
/// are reported through `on_toggle`; the row never writes signals directly.
#[component]
pub(super) fn ActivityRow(
    id: ActivityId,
    entry: Memo<Option<ActivityEntry>>,
    included: impl Fn() -> bool + Send + Sync + 'static,
    on_toggle: Callback<(ActivityId, bool)>,
    set_map_center: WriteSignal<Option<Coordinate>>,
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
    // The map coordinate this row's thumbnail centers on, if the track has
    // any valid point. One derivation drives both the button's disabled
    // state and its click handler; the thumbnail itself stays purely
    // presentational.
    let map_center = Memo::new(move |_| {
        entry.with(|e| {
            e.as_ref()
                .and_then(|e| e.track.as_ref().and_then(Track::center))
        })
    });
    // Pre-formatted display data; via `PartialEq`, the memo only notifies when
    // a displayed value actually changed.
    let row = Memo::new(move |_| entry.with(|e| e.as_ref().map(ActivityTableRow::new)));
    let aria_label = move || row.with(|r| r.as_ref().map(|r| format!("Include {} on map", r.name)));
    let disabled = move || row.with(|r| r.as_ref().is_none_or(|r| !r.can_include_on_map));
    let on_click_track = move |_| {
        if let Some(center) = map_center.get_untracked() {
            set_map_center.set(Some(center));
        }
    };
    // The value cells are one dynamic chunk, rebuilt whenever the row memo
    // changes — which, via `PartialEq`, only happens when a displayed value
    // changed. The checkbox and the track cell stay outside it: the checkbox
    // updates through its props, and the track cell is driven by the entry
    // memo, so a track-only change re-renders just that cell.
    // Cells render nothing while the memo is `None`, which only happens
    // transiently before the For loop removes a row whose entry was deleted.
    let cells = move || {
        row.get().map(|r| {
            view! {
                <td class="activity-name-cell">
                    <span class="activity-name">{r.name}</span>
                    <ActivityTypeBadge activity_type=r.activity_type.clone() />
                </td>
                <td>{r.timestamp}</td>
                <td>{r.distance}</td>
                <td class="activity-duration-cell">
                    {r.timer}
                    {r.elapsed.map(|elapsed| {
                        view! { <span class="activity-elapsed">{elapsed}</span> }
                    })}
                </td>
            }
        })
    };
    // The Track cell derives its thumbnail from the entry itself; renders
    // nothing only in the transient `None` state described above.
    let track_cell = move || {
        let centerable = map_center.get().is_some();
        entry.get().map(move |entry| {
            view! {
                <td class="activity-track-cell">
                    <button on:click=on_click_track prop:disabled=!centerable aria-label="Center the map on this activity">
                        <TrackThumbnail entry />
                    </button>
                </td>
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
            {track_cell}
        </tr>
    }
}

/// Checkbox state after a change event, or `None` if the event target was not
/// an input element.
fn event_checked(event: &Event) -> Option<bool> {
    event_element::<HtmlInputElement>(event).map(|input| input.checked())
}
