use crate::{
    components::{
        activity_provider::{ActivityProvider, ActivityUpdate},
        activity_table::ActivityTable,
        filter_panel::FilterPanel,
        maplibre_map::MapLibreMap,
    },
    filter::ActivityFilters,
    selection::{IncludedMap, is_included},
};
use exercise_domain::{ActivityEntry, ActivityId};
use indexmap::{IndexMap, IndexSet};
use leptos::{leptos_dom::logging::console_log, prelude::*};

#[component]
pub fn Home() -> impl IntoView {
    let activities = RwSignal::new(IndexMap::<ActivityId, ActivityEntry>::new());
    let (activities_read, activities_write) = activities.split();
    let filters = RwSignal::new(ActivityFilters::default());
    // Write sites are documented on `IncludedMap`.
    let included: RwSignal<IncludedMap> = RwSignal::new(IndexMap::new());

    // Applies activity changes from the provider. Batches arrive together
    // so Leptos coalesces the downstream filter, table, and map updates
    // into a single pass per batch.
    let on_activity_update = Callback::new(move |update| {
        handle_activity_update(update, activities_write, filters, included)
    });

    // The provider sizes storage batches and decides whether clearing can
    // do anything from this count.
    let activity_count = Signal::derive(move || activities_read.with(|items| items.len()));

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

    let has_activities = move || !activities_read.with(|v| v.is_empty());

    view! {
        <main class="page-shell">
            <header class="hero card-frame" class:compact=has_activities>
                <h1>"Exercise heatmap"</h1>
            </header>

            <ActivityProvider on_activity_update=on_activity_update activity_count=activity_count />

            <Show when=has_activities>
                <FilterPanel activities=activities_read filters=filters />
                <ActivityTable activities=activities_read filtered_ids=filtered_ids included=included />
                <MapWrapper active_entries=active_entries />
            </Show>

            <footer class="page-footer card-frame">
                "A personal project for making exercise history easier to explore."
            </footer>
        </main>
    }
}

#[component]
fn MapWrapper(active_entries: Signal<Vec<ActivityEntry>>) -> impl IntoView {
    // The first usable map center among the active entries, if any.
    let map_center = Memo::new(move |_| active_entries.with(|entries| first_map_center(entries)));

    view! {
        <Show
            when=move || map_center.get().is_some()
            fallback=move || {
                view! {
                    <div class="no-map-message">
                        <div class="no-map-icon" aria-hidden="true">
                            <svg viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                                <polygon points="3 6 9 3 15 6 21 3 21 18 15 21 9 18 3 21" />
                                <line x1="9" y1="3" x2="9" y2="18" />
                                <line x1="15" y1="6" x2="15" y2="21" />
                                <line x1="3" y1="3" x2="21" y2="21" stroke="var(--signal-orange)" stroke-width="2.5" />
                            </svg>
                        </div>
                        <div class="no-map-content">
                            <h2>"No activities to show on the map"</h2>
                            <p>"Check your filters or enable activities using the checkboxes in the table above."</p>
                        </div>
                    </div>
                }
            }
        >
            {move || {
                // Untracked: the map must survive changes to the entries (it
                // reacts to them through its own prop). Show only re-creates
                // this closure when `when` flips, and that is the only moment
                // the center should be re-snapshotted.
                let center = map_center
                    .get_untracked()
                    .expect("Show's `when` guarantees a center exists");
                view! { <MapLibreMap center=center active_entries=active_entries /> }
            }}
        </Show>
    }
}

/// The first usable map center among the active entries, if any.
fn first_map_center(entries: &[ActivityEntry]) -> Option<[f64; 2]> {
    entries.iter().find_map(|entry| {
        entry.track.as_ref().and_then(|track| {
            track
                .points
                .iter()
                .find(|p| p.has_valid_coordinates())
                .map(|p| [p.longitude, p.latitude])
        })
    })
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

fn handle_activity_update(
    update: ActivityUpdate,
    activities: WriteSignal<IndexMap<ActivityId, ActivityEntry>>,
    filters: RwSignal<ActivityFilters>,
    included: RwSignal<IncludedMap>,
) {
    match update {
        ActivityUpdate::Clear => {
            activities.set(IndexMap::new());
            filters.set(ActivityFilters::default());
            included.set(IndexMap::new());
        }
        ActivityUpdate::Extend(entries) => {
            console_log(format!("Extended activities with {} entries", entries.len()).as_str());
            for entry in entries {
                let activity_id = entry.activity.id.clone();
                let show_by_default = entry.is_completed();
                activities.update(|items| {
                    items.insert(activity_id.clone(), entry.clone());
                });
                included.update(|map| {
                    // Seed the default on first sight only; user choices survive re-imports.
                    map.entry(activity_id).or_insert(show_by_default);
                });
            }
        }
    }
}
