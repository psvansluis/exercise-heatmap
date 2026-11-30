//! Owns where activities come from: file imports and the local database.
//!
//! The provider handles file picking and parsing, batched ingestion, and
//! IndexedDB persistence, and forwards only activity changes to the page —
//! upload status, progress, and storage errors never leave this module.

mod import_panel;
mod persistence;

use std::rc::Rc;

use exercise_domain::ActivityEntry;
use exercise_storage::{Storage, StorageError};
use leptos::prelude::*;
use leptos::task::spawn_local;

/// A change to the activity collection, sent to the page that owns it.
#[derive(Clone, Debug, PartialEq)]
pub enum ActivityUpdate {
    /// Remove every activity; the owner also resets derived state.
    Clear,
    /// Add a batch, replacing entries with the same id. Entries arrive
    /// together so downstream views update once per batch.
    Extend(Vec<ActivityEntry>),
}

#[component]
pub fn ActivityProvider(
    /// Receives every activity change: imported batches, restored batches,
    /// and clears.
    on_activity_update: Callback<ActivityUpdate>,
    /// How many activities the page currently holds. Drives batch sizing
    /// and whether clearing has anything to clear.
    activity_count: Signal<usize>,
) -> impl IntoView {
    // Persistence handle; `None` until the local database has opened.
    let storage: RwSignal<Option<Rc<Storage>>, LocalStorage> = RwSignal::new_local(None);
    let storage_error: RwSignal<Option<String>> = RwSignal::new(None);
    // Activities waiting to be applied to the page and written to storage in
    // batches; see persistence.
    let write_buffer: RwSignal<Vec<ActivityEntry>> = RwSignal::new(Vec::new());
    // Whether a trailing batch flush is already scheduled.
    let flush_scheduled: RwSignal<bool> = RwSignal::new(false);
    // Set when the user cleared data while the database was still opening.
    let clear_requested: RwSignal<bool> = RwSignal::new(false);

    #[cfg(debug_assertions)]
    let last_batch_ms: RwSignal<f64> = RwSignal::new(f64::NAN);

    // Forwards a flushed batch to the page. Receiving many entries at once
    // lets Leptos coalesce the downstream filter, table, and map updates
    // into a single pass per batch.
    let apply_batch = Callback::new(move |entries: Vec<ActivityEntry>| {
        #[cfg(debug_assertions)]
        {
            // Diagnostic timing: batch size and gap since the previous batch.
            let previous = last_batch_ms.get_untracked();
            // Nothing subscribes to this signal, so a plain set is fine.
            last_batch_ms.set(js_sys::Date::now());
            let elapsed = js_sys::Date::now() - previous;
            let gap = if elapsed.is_nan() {
                String::new()
            } else {
                format!(" ({elapsed:.0} ms since previous batch)")
            };
            log::info!("applied batch of {} activities{gap}", entries.len());
        }
        on_activity_update.run(ActivityUpdate::Extend(entries));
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
                apply_batch.run(entries);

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
                persistence::flush_buffer(write_buffer, storage, storage_error, apply_batch);
            }
            Err(error) => persistence::report_storage_error(
                "Local storage is unavailable",
                error,
                storage_error,
            ),
        }
    });

    let on_activity = Callback::new(move |entry: ActivityEntry| {
        // Not a reactive context: read the current count at append time.
        let total = activity_count.get_untracked();
        persistence::queue_activity(
            write_buffer,
            flush_scheduled,
            entry,
            total,
            storage,
            storage_error,
            apply_batch,
        );
    });

    let on_clear = Callback::new(move |_| {
        on_activity_update.run(ActivityUpdate::Clear);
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
    });

    let can_clear = Signal::derive(move || activity_count.get() > 0);

    view! {
        <import_panel::ImportPanel on_activity=on_activity on_clear=on_clear can_clear=can_clear />
        <Show when=move || storage_error.get().is_some()>
            <div class="storage-warning" role="alert">
                {move || storage_error.get().unwrap_or_default()}
            </div>
        </Show>
    }
}
