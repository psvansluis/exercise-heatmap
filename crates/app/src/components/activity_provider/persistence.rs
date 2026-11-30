//! Batched ingestion of activities into the UI and local storage.
//!
//! Appending one activity at a time means one signal update, one table
//! re-render, one map redraw, and one IndexedDB transaction per file —
//! visibly janky on large imports. Entries therefore accumulate in a buffer
//! whose flush applies a whole batch to the UI and writes it to storage in
//! one transaction. The buffer fills to the current commit size during fast
//! imports, and a trailing flush catches the last partial batch once
//! imports settle.

use std::rc::Rc;

use exercise_domain::ActivityEntry;
use exercise_storage::{Storage, StorageError};
use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::utils::sleep_ms;

/// How long a scheduled flush timer waits before flushing a partial batch.
/// The timer is not reset by later entries: fast imports flush at the commit
/// size first, and this bounds the wait during slow imports. Long enough to
/// batch consecutive import events, short enough that a refresh right after
/// a small import loses little.
const TRAILING_FLUSH_MS: i32 = 2000;

/// The batch size applied and written in one step, scaled by the size of
/// the stored history: `min(35, max(5, ceil(sqrt(total))))`. The floor of 5
/// keeps small imports batched, the batch grows with the square root to
/// keep the number of transactions sublinear, and the cap of 35 bounds how
/// much data one transaction holds at once. When fewer activities than the
/// commit size are queued, whatever is buffered is written as a smaller
/// final batch.
pub(crate) fn commit_size(total_activities: usize) -> usize {
    let scaled = (total_activities as f64).sqrt().ceil() as usize;
    scaled.clamp(5, 35)
}

/// Queues an entry, flushing a batch whenever the buffer reaches the
/// current commit size. Also usable before the database has opened:
/// buffered entries wait until a successful flush.
#[allow(clippy::too_many_arguments)]
pub(crate) fn queue_activity(
    buffer: RwSignal<Vec<ActivityEntry>>,
    flush_scheduled: RwSignal<bool>,
    entry: ActivityEntry,
    total_activities: usize,
    storage: RwSignal<Option<Rc<Storage>>, LocalStorage>,
    storage_error: RwSignal<Option<String>>,
    on_flush: Callback<Vec<ActivityEntry>>,
) {
    buffer.update(|buffer| buffer.push(entry));

    if buffer.with_untracked(|buffer| buffer.len() >= commit_size(total_activities)) {
        flush_buffer(buffer, storage, storage_error, on_flush);
    } else if !flush_scheduled.get_untracked() {
        flush_scheduled.set(true);
        spawn_local(async move {
            sleep_ms(TRAILING_FLUSH_MS).await;
            flush_scheduled.set(false);
            flush_buffer(buffer, storage, storage_error, on_flush);
        });
    }
}

/// Applies everything currently buffered in one step: the UI receives the
/// whole batch, and storage receives it in one transaction. If storage is
/// not ready yet, the entries return to the front of the buffer and the UI
/// is not touched — they are applied together once the database opens.
pub(crate) fn flush_buffer(
    buffer: RwSignal<Vec<ActivityEntry>>,
    storage: RwSignal<Option<Rc<Storage>>, LocalStorage>,
    storage_error: RwSignal<Option<String>>,
    on_flush: Callback<Vec<ActivityEntry>>,
) {
    let entries = buffer.get_untracked();
    if entries.is_empty() {
        return;
    }
    buffer.set(Vec::new());

    match storage.get_untracked() {
        Some(storage) => {
            on_flush.run(entries.clone());
            write_entries(storage, entries, storage_error);
        }
        None => buffer.update(|buffer| {
            let mut restored = entries;
            restored.extend(buffer.drain(..));
            *buffer = restored;
        }),
    }
}

fn write_entries(
    storage: Rc<Storage>,
    entries: Vec<ActivityEntry>,
    storage_error: RwSignal<Option<String>>,
) {
    spawn_local(async move {
        if let Err(error) = storage.put_entries(&entries).await {
            report_storage_error(
                "Some imported activities could not be saved for future sessions",
                error,
                storage_error,
            );
        }
    });
}

pub(crate) fn report_storage_error(
    context: &str,
    error: StorageError,
    storage_error: RwSignal<Option<String>>,
) {
    log::error!("{context}: {error}");
    storage_error.set(Some(format!(
        "{context}: {error}. Imported activities already shown remain available until you close the page."
    )));
}

#[cfg(test)]
mod tests {
    use super::commit_size;

    #[test]
    fn commit_size_floors_at_five_grows_with_sqrt_and_caps_at_thirty_five() {
        assert_eq!(commit_size(0), 5);
        assert_eq!(commit_size(1), 5);
        assert_eq!(commit_size(4), 5);
        assert_eq!(commit_size(25), 5);
        assert_eq!(commit_size(26), 6);
        assert_eq!(commit_size(36), 6);
        assert_eq!(commit_size(100), 10);
        assert_eq!(commit_size(400), 20);
        assert_eq!(commit_size(1000), 32);
        assert_eq!(commit_size(1225), 35);
        assert_eq!(commit_size(10000), 35);
    }
}
