use std::fmt;

/// Failure modes of the local persistence layer.
#[derive(Debug)]
pub enum StorageError {
    /// The browser refused or failed an IndexedDB operation (quota,
    /// private mode, blocked database, transaction abort, ...).
    Idb(idb::Error),
    /// A record could not be serialized for storage.
    Serialize(serde_wasm_bindgen::Error),
    /// A stored track could not be decoded.
    Decode(postcard::Error),
    /// The transaction was aborted before its changes were kept.
    Aborted,
}

impl fmt::Display for StorageError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StorageError::Idb(error) => write!(formatter, "local database error: {error}"),
            StorageError::Serialize(error) => {
                write!(formatter, "could not encode activity for storage: {error}")
            }
            StorageError::Decode(error) => {
                write!(formatter, "could not decode stored track: {error}")
            }
            StorageError::Aborted => write!(formatter, "the storage operation was aborted"),
        }
    }
}

impl std::error::Error for StorageError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            StorageError::Idb(error) => Some(error),
            StorageError::Serialize(error) => Some(error),
            StorageError::Decode(error) => Some(error),
            StorageError::Aborted => None,
        }
    }
}

impl From<idb::Error> for StorageError {
    fn from(error: idb::Error) -> Self {
        StorageError::Idb(error)
    }
}

impl From<serde_wasm_bindgen::Error> for StorageError {
    fn from(error: serde_wasm_bindgen::Error) -> Self {
        StorageError::Serialize(error)
    }
}

impl From<postcard::Error> for StorageError {
    fn from(error: postcard::Error) -> Self {
        StorageError::Decode(error)
    }
}
