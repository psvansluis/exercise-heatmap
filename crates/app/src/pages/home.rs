use crate::{
    components::{
        activity_table::ActivityTable,
        filter_panel::FilterPanel,
        import_panel::{ActivityUpdate, ImportPanel},
        maplibre_map::MapLibreMap,
    },
    filter::ActivityFilters,
    selection::{IncludedMap, is_included},
};
use exercise_domain::{ActivityEntry, ActivityId};
use indexmap::{IndexMap, IndexSet};
use leptos::prelude::*;

#[component]
pub fn Home() -> impl IntoView {
    let activities = RwSignal::new(IndexMap::<ActivityId, ActivityEntry>::new());
    let (activities_read, _activities_write) = activities.split();
    let filters = RwSignal::new(ActivityFilters::default());
    // Write sites are documented on `IncludedMap`.
    let included: RwSignal<IncludedMap> = RwSignal::new(IndexMap::new());

    let on_activity_update = Callback::new(move |update| match update {
        ActivityUpdate::Clear => {
            activities.set(IndexMap::new());
            filters.set(ActivityFilters::default());
            included.set(IndexMap::new());
        }
        ActivityUpdate::Append(entry) => {
            let activity_id = entry.activity.id.clone();
            let show_by_default = entry.is_completed();
            activities.update(|items| {
                items.insert(activity_id.clone(), entry);
            });
            included.update(|map| {
                // Seed the default on first sight only; user choices survive re-imports.
                map.entry(activity_id).or_insert(show_by_default);
            });
        }
    });

    let filtered_ids: Memo<IndexSet<ActivityId>> = Memo::new(move |_| {
        activities
            .with(|activities| filters.with(|filters| filtered_activity_ids(activities, filters)))
    });

    // Entries whose tracks should be drawn on the map.
    let active_entries = Signal::derive(move || {
        activities.with(|activities| {
            filters.with(|filters| {
                included.with(|included| active_entries(activities, filters, included))
            })
        })
    });

    // Center on the first valid GPS coordinate across all uploaded activities
    // (regardless of `include_on_map`). Returns None when no activity has a
    // track with at least one valid point.
    let first_valid_track_center = move || {
        activities.with(|activities| {
            activities.values().find_map(|entry| {
                entry.track.as_ref().and_then(|track| {
                    track
                        .points
                        .iter()
                        .find(|p| p.has_valid_coordinates())
                        .map(|p| [p.longitude, p.latitude])
                })
            })
        })
    };

    view! {
        <main class="page-shell">
            <header class="hero">
                <p class="eyebrow">"PERSONAL ACTIVITY EXPLORER"</p>
                <h1>"Exercise heatmap"</h1>
                <p class="hero-copy">
                    "Explore your walks and runs on a map, see the routes you have taken, and discover the streets still waiting to be explored."
                </p>
            </header>

            <ImportPanel on_activity_update=on_activity_update />

            <FilterPanel activities=activities_read filters=filters />

            <ActivityTable activities=activities_read filtered_ids=filtered_ids included=included />

            <Show when=move || first_valid_track_center().is_some()>
                {move || {
                    let center = first_valid_track_center().unwrap_or([4.895, 52.37]);
                    view! { <MapLibreMap center=center active_entries=active_entries /> }
                }}
            </Show>

            <footer class="page-footer">
                "A personal project for making exercise history easier to explore."
            </footer>
        </main>
    }
}

fn filtered_activity_ids(
    activities: &IndexMap<ActivityId, ActivityEntry>,
    filters: &ActivityFilters,
) -> IndexSet<ActivityId> {
    activities
        .iter()
        .filter(|(_, entry)| filters.applies_to(&entry.activity))
        .map(|(id, _)| id.clone())
        .collect()
}

fn active_entries(
    activities: &IndexMap<ActivityId, ActivityEntry>,
    filters: &ActivityFilters,
    included: &IncludedMap,
) -> Vec<ActivityEntry> {
    activities
        .values()
        .filter(|e| {
            is_included(included, &e.activity.id)
                && e.track.is_some()
                && filters.applies_to(&e.activity)
        })
        .cloned()
        .collect::<Vec<_>>()
}
