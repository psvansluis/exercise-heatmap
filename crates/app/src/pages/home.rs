use std::rc::Rc;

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
use exercise_storage::{Storage, StorageError};
use indexmap::{IndexMap, IndexSet};
use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::persistence;

#[component]
pub fn Home() -> impl IntoView {
    let activities = RwSignal::new(IndexMap::<ActivityId, ActivityEntry>::new());
    let (activities_read, _activities_write) = activities.split();
    let filters = RwSignal::new(ActivityFilters::default());
    // Write sites are documented on `IncludedMap`.
    let included: RwSignal<IncludedMap> = RwSignal::new(IndexMap::new());

    // Persistence handle; `None` until the local database has opened.
    let storage: RwSignal<Option<Rc<Storage>>, LocalStorage> = RwSignal::new_local(None);
    let storage_error: RwSignal<Option<String>> = RwSignal::new(None);
    // Activities waiting to be applied to the UI and written to storage in
    // batches; see persistence.
    let write_buffer: RwSignal<Vec<ActivityEntry>> = RwSignal::new(Vec::new());
    // Whether a trailing batch flush is already scheduled.
    let flush_scheduled: RwSignal<bool> = RwSignal::new(false);
    // Set when the user cleared data while the database was still opening.
    let clear_requested: RwSignal<bool> = RwSignal::new(false);

    // Applies a flushed batch to the UI state. Receiving many entries at
    // once lets Leptos coalesce the downstream filter, table, and map
    // updates into a single pass per batch.
    let apply_batch = Callback::new(move |entries: Vec<ActivityEntry>| {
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
    });

    // Load previously imported activities so a refresh retains them.
    spawn_local(async move {
        let opened = async {
            let storage = Storage::open().await?;
            let entries = storage.load_entries().await?;
            Result::<_, StorageError>::Ok((storage, entries))
        }
        .await;

        match opened {
            Ok((database, entries)) => {
                for entry in entries {
                    let activity_id = entry.activity.id.clone();
                    let show_by_default = entry.is_completed();
                    activities.update(|items| {
                        items.entry(activity_id.clone()).or_insert(entry.clone());
                    });
                    included.update(|map| {
                        map.entry(activity_id).or_insert(show_by_default);
                    });
                }

                if clear_requested.get_untracked() {
                    if let Err(error) = database.clear().await {
                        persistence::report_storage_error(
                            "Stored activities could not be removed",
                            error,
                            storage_error,
                        );
                    }
                    write_buffer.set(Vec::new());
                }
                let database = Rc::new(database);
                storage.set(Some(database.clone()));
                // Apply anything that arrived while the database was opening.
                persistence::flush_buffer(
                    write_buffer,
                    storage,
                    storage_error,
                    apply_batch,
                );
            }
            Err(error) => persistence::report_storage_error(
                "Local storage is unavailable",
                error,
                storage_error,
            ),
        }
    });

    let on_activity_update = Callback::new(move |update| match update {
        ActivityUpdate::Clear => {
            activities.set(IndexMap::new());
            filters.set(ActivityFilters::default());
            included.set(IndexMap::new());
            write_buffer.set(Vec::new());
            match storage.get_untracked() {
                Some(storage) => spawn_local(async move {
                    if let Err(error) = storage.clear().await {
                        persistence::report_storage_error(
                            "Stored activities could not be removed",
                            error,
                            storage_error,
                        );
                    }
                }),
                // The database is still opening; remember the request.
                None => clear_requested.set(true),
            }
        }
        ActivityUpdate::Append(entry) => {
            // Not a reactive context: read the current count at append time.
            let total = activities_read.with_untracked(|items| items.len());
            persistence::queue_activity(
                write_buffer,
                flush_scheduled,
                entry,
                total,
                storage,
                storage_error,
                apply_batch,
            );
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

    let has_activities = move || !activities_read.with(|v| v.is_empty());
    let storage_error_message = move || storage_error.get().unwrap_or_default();

    view! {
        <main class="page-shell">
            <header class="hero card-frame" class:compact=has_activities>
                <h1>"Exercise heatmap"</h1>
            </header>

            <ImportPanel on_activity_update=on_activity_update can_clear=Signal::derive(has_activities) />

            <Show when=move || storage_error.get().is_some()>
                <div class="storage-warning" role="alert">
                    {storage_error_message}
                </div>
            </Show>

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

