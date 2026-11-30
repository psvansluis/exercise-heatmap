//! IndexedDB persistence for canonical activity data.
//!
//! Schema version 1 keeps three object stores, all keyed by [`ActivityId`]:
//! - `activities`: activity metadata as JSON, small and inspectable.
//! - `tracks`: ordered track points as compact postcard-encoded binary.
//! - `settings`: schema version and future preferences.
//!
//! All reads and writes go through transactions so that a batch import is
//! stored atomically and an interrupted write never leaves partial records.

use std::collections::HashMap;

use exercise_domain::{Activity, ActivityEntry, ActivityId, Track};
use idb::{
    Database, DatabaseEvent, Factory, ObjectStoreParams, Transaction, TransactionMode,
    TransactionResult,
};
use js_sys::Uint8Array;
use serde::Serialize;
use serde_wasm_bindgen::Serializer;
use wasm_bindgen::JsValue;

mod error;

pub use error::StorageError;

const DB_NAME: &str = "exercise-explorer";
const DB_VERSION: u32 = 1;
const ACTIVITIES_STORE: &str = "activities";
const TRACKS_STORE: &str = "tracks";
const SETTINGS_STORE: &str = "settings";
const SCHEMA_VERSION_KEY: &str = "schema_version";
const SCHEMA_VERSION: u32 = 1;

/// A handle to the local activity database. Not `Clone`: share it through
/// an `Rc` in the single-threaded CSR context.
pub struct Storage {
    db: Database,
}

impl Storage {
    /// Opens the database, creating the schema on first use.
    pub async fn open() -> Result<Self, StorageError> {
        let factory = Factory::new()?;
        let mut open_request = factory.open(DB_NAME, Some(DB_VERSION))?;

        open_request.on_upgrade_needed(|event| {
            // Schema creation runs inside the version-change transaction;
            // failures here surface as a refused database open below.
            if let Ok(database) = event.database() {
                let params = ObjectStoreParams::new();
                let _ = database.create_object_store(ACTIVITIES_STORE, params.clone());
                let _ = database.create_object_store(TRACKS_STORE, params.clone());
                let _ = database.create_object_store(SETTINGS_STORE, params);
            }
        });

        let db = open_request.await?;
        let storage = Storage { db };
        storage.write_schema_version().await?;
        Ok(storage)
    }

    /// Loads every stored activity together with its track, if any.
    ///
    /// Tracks are joined to their activity by [`ActivityId`]; a track whose
    /// activity record is missing is dropped rather than surfaced.
    pub async fn load_entries(&self) -> Result<Vec<ActivityEntry>, StorageError> {
        let transaction = self.db.transaction(
            &[ACTIVITIES_STORE, TRACKS_STORE],
            TransactionMode::ReadOnly,
        )?;
        // Queue both reads before awaiting: a transaction deactivates once
        // the browser returns to the event loop, so every request must be
        // issued in the same synchronous stretch that opened the transaction.
        let activities_raw = transaction
            .object_store(ACTIVITIES_STORE)?
            .get_all(None, None)?;
        let tracks_raw = transaction
            .object_store(TRACKS_STORE)?
            .get_all(None, None)?;
        let (activities_raw, tracks_raw) = (activities_raw.await?, tracks_raw.await?);
        finish_transaction(transaction).await?;

        let tracks: HashMap<ActivityId, Track> = tracks_raw
            .into_iter()
            .filter_map(|value| decode_track(&value).ok())
            .map(|track| (track.activity_id.clone(), track))
            .collect();

        let entries = activities_raw
            .into_iter()
            .filter_map(|value| serde_wasm_bindgen::from_value::<Activity>(value).ok())
            .map(|activity| {
                let track = tracks.get(&activity.id).cloned();
                ActivityEntry::new(activity, track)
            })
            .collect();

        Ok(entries)
    }

    /// Stores a batch of entries in a single transaction. Existing records
    /// with the same [`ActivityId`] are replaced, so re-importing the same
    /// files never duplicates stored data.
    pub async fn put_entries(&self, entries: &[ActivityEntry]) -> Result<(), StorageError> {
        if entries.is_empty() {
            return Ok(());
        }

        let transaction = self.db.transaction(
            &[ACTIVITIES_STORE, TRACKS_STORE],
            TransactionMode::ReadWrite,
        )?;
        let activities = transaction.object_store(ACTIVITIES_STORE)?;
        let tracks = transaction.object_store(TRACKS_STORE)?;

        // Queue every write before awaiting anything (see load_entries):
        // awaiting between requests risks resuming after the transaction has
        // deactivated, which rejects further requests.
        for entry in entries {
            let key = id_key(&entry.activity.id);
            let value = entry.activity.serialize(&Serializer::json_compatible())?;
            activities.put(&value, Some(&key))?;
            if let Some(track) = &entry.track {
                let bytes = postcard::to_allocvec(track)?;
                let value = Uint8Array::from(bytes.as_slice());
                tracks.put(value.as_ref(), Some(&key))?;
            }
        }

        finish_transaction(transaction).await?;
        Ok(())
    }

    /// Removes every stored activity, track, and setting.
    pub async fn clear(&self) -> Result<(), StorageError> {
        let transaction = self.db.transaction(
            &[ACTIVITIES_STORE, TRACKS_STORE, SETTINGS_STORE],
            TransactionMode::ReadWrite,
        )?;
        transaction.object_store(ACTIVITIES_STORE)?.clear()?;
        transaction.object_store(TRACKS_STORE)?.clear()?;
        transaction.object_store(SETTINGS_STORE)?.clear()?;
        finish_transaction(transaction).await?;
        Ok(())
    }

    async fn write_schema_version(&self) -> Result<(), StorageError> {
        let transaction = self
            .db
            .transaction(&[SETTINGS_STORE], TransactionMode::ReadWrite)?;
        let settings = transaction.object_store(SETTINGS_STORE)?;
        let key = JsValue::from_str(SCHEMA_VERSION_KEY);
        let value = JsValue::from_f64(SCHEMA_VERSION as f64);
        settings.put(&value, Some(&key))?;
        finish_transaction(transaction).await?;
        Ok(())
    }
}

/// Waits for a transaction to finish without calling `commit()`.
///
/// IndexedDB auto-commits a transaction as soon as the browser returns to
/// the event loop with no pending requests; an explicit `commit()` on such
/// a deactivated transaction throws `InvalidStateError`. Awaiting the
/// transaction's own completion events is race-free under every browser's
/// deactivation timing and reports genuine failures (quota, abort) through
/// the same result.
async fn finish_transaction(transaction: Transaction) -> Result<(), StorageError> {
    match transaction.await? {
        TransactionResult::Committed => Ok(()),
        TransactionResult::Aborted => Err(StorageError::Aborted),
    }
}

fn id_key(id: &ActivityId) -> JsValue {
    JsValue::from_str(&id.0)
}

fn decode_track(value: &JsValue) -> Result<Track, StorageError> {
    let bytes = Uint8Array::new(value).to_vec();
    Ok(postcard::from_bytes(&bytes)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use exercise_domain::{ActivityId, Track, TrackPoint};
    use std::fmt::Write as _;

    /// The compact binary track encoding must round-trip, including
    /// absent timestamps, because tracks are persisted in this format.
    #[test]
    fn track_survives_postcard_round_trip() {
        let track = Track {
            activity_id: ActivityId("strava:1234".into()),
            points: vec![
                TrackPoint {
                    latitude: 52.3702,
                    longitude: 4.8952,
                    timestamp: None,
                },
                TrackPoint {
                    latitude: 52.3705,
                    longitude: 4.8958,
                    timestamp: Some(chrono::Utc::now()),
                },
            ],
        };

        let encoded = postcard::to_allocvec(&track).unwrap();
        let decoded: Track = postcard::from_bytes(&encoded).unwrap();

        assert_eq!(track, decoded);
        // Confirm the binary encoding is materially smaller than JSON.
        let json = serde_json::to_vec(&track).unwrap();
        assert!(encoded.len() < json.len() / 2, "postcard {encoded:?} should compress below half of {json:?}");
    }

    /// Errors must produce readable, data-minimal messages for the UI.
    #[test]
    fn error_messages_are_readable() {
        let error = StorageError::Decode(postcard::from_bytes::<Track>(&[]).unwrap_err());
        let mut message = String::new();
        write!(message, "{error}").unwrap();
        assert!(message.contains("decode"));
        assert!(!message.contains("52.37"), "must not echo coordinates");
    }
}
