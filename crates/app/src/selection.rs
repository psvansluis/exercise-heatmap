//! Which activities are included on the map.

use exercise_domain::ActivityId;
use indexmap::IndexMap;

/// Checkbox state per activity.
///
/// Write sites: the import callback seeds the default (completed activities
/// are included, planned courses are not); activity table checkboxes record
/// user toggles.
pub(crate) type IncludedMap = IndexMap<ActivityId, bool>;

/// Whether an activity is included on the map.
///
/// Missing entries read as `false` so that a sync bug between `activities`
/// and the included map shows up as an empty map rather than silently
/// drawing everything.
pub(crate) fn is_included(included: &IncludedMap, id: &ActivityId) -> bool {
    included.get(id).copied().unwrap_or(false)
}
