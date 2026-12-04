//! Sorting logic for the activity table: pure comparisons on raw domain
//! values, independent of any UI.

use exercise_domain::{Activity, ActivityEntry};
use std::cmp::Ordering;

/// Comparison between two activities on raw domain values, never on the
/// pre-formatted display strings.
pub(super) type ActivityCompare = fn(&Activity, &Activity) -> Ordering;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SortDirection {
    Ascending,
    Descending,
}

impl SortDirection {
    pub(super) fn apply(self, ordering: Ordering) -> Ordering {
        match self {
            Self::Ascending => ordering,
            Self::Descending => ordering.reverse(),
        }
    }
}

/// One active sort. `key` is the column's header label and identifies the
/// column, so headers can find themselves in the state and re-clicks can
/// toggle direction.
#[derive(Clone, Copy, Debug)]
pub(super) struct SortState {
    pub(super) key: &'static str,
    pub(super) compare: ActivityCompare,
    pub(super) direction: SortDirection,
}

/// Optional comparison with missing values ordered as the smallest value.
/// The comparison closure is injected because `f64` needs `total_cmp` while
/// `DateTime<Utc>` uses `Ord`.
fn cmp_option<T>(a: Option<T>, b: Option<T>, cmp: impl Fn(&T, &T) -> Ordering) -> Ordering {
    match (a, b) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Less,
        (Some(_), None) => Ordering::Greater,
        (Some(x), Some(y)) => cmp(&x, &y),
    }
}

pub(super) fn compare_timestamp(x: &Activity, y: &Activity) -> Ordering {
    cmp_option(x.started_at, y.started_at, Ord::cmp)
}

pub(super) fn compare_timer_duration(x: &Activity, y: &Activity) -> Ordering {
    cmp_option(x.timer_duration_seconds, y.timer_duration_seconds, |l, r| {
        l.total_cmp(r)
    })
}

pub(super) fn compare_distance(x: &Activity, y: &Activity) -> Ordering {
    cmp_option(x.distance_meters, y.distance_meters, |l, r| l.total_cmp(r))
}

/// Stable sort of display entries by raw domain values; ties keep insertion
/// order. Missing values order as the smallest value of their column.
pub(super) fn sort_entries(entries: &mut [&ActivityEntry], state: SortState) {
    entries.sort_by(|a, b| {
        state
            .direction
            .apply((state.compare)(&a.activity, &b.activity))
    });
}

/// Click cycle on a sort header: no sort becomes ascending, the next click
/// toggles to descending, and the third returns to insertion order. A click
/// on a different column always starts ascending.
pub(super) fn next_sort_state(
    current: Option<SortState>,
    key: &'static str,
    compare: ActivityCompare,
) -> Option<SortState> {
    match current {
        Some(state) if state.key == key => match state.direction {
            SortDirection::Ascending => Some(SortState {
                key,
                compare,
                direction: SortDirection::Descending,
            }),
            SortDirection::Descending => None,
        },
        _ => Some(SortState {
            key,
            compare,
            direction: SortDirection::Ascending,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{TimeZone, Utc};
    use exercise_domain::{ActivityId, ActivitySource, ActivityType};

    fn entry(
        id: &str,
        started_at: Option<i64>,
        timer: Option<f64>,
        distance: Option<f64>,
    ) -> ActivityEntry {
        ActivityEntry::new(
            Activity {
                id: ActivityId(id.into()),
                source: ActivitySource::ImportedFile,
                source_id: None,
                name: None,
                activity_type: ActivityType::Run,
                started_at: started_at.map(|unix| Utc.timestamp_opt(unix, 0).unwrap()),
                elapsed_duration_seconds: None,
                timer_duration_seconds: timer,
                distance_meters: distance,
                bounds: None,
            },
            None,
        )
    }

    fn ids(entries: &[&ActivityEntry]) -> Vec<String> {
        entries.iter().map(|e| e.activity.id.0.clone()).collect()
    }

    fn sort_ids(
        entries: &mut Vec<&ActivityEntry>,
        compare: ActivityCompare,
        direction: SortDirection,
    ) -> Vec<String> {
        sort_entries(
            entries,
            SortState {
                key: "test",
                compare,
                direction,
            },
        );
        ids(entries)
    }

    #[test]
    fn missing_values_sort_as_smallest_in_both_directions() {
        let a = entry("a", None, Some(10.0), None);
        let b = entry("b", Some(0), None, Some(1.0));
        let mut entries = vec![&a, &b];

        let asc = sort_ids(&mut entries, compare_timestamp, SortDirection::Ascending);
        assert_eq!(asc, vec!["a", "b"]);

        let desc = sort_ids(&mut entries, compare_timestamp, SortDirection::Descending);
        assert_eq!(desc, vec!["b", "a"]);
    }

    #[test]
    fn sorts_by_each_column() {
        let a = entry("a", Some(100), Some(30.0), Some(5_000.0));
        let b = entry("b", Some(200), Some(10.0), Some(9_000.0));
        let c = entry("c", Some(300), Some(20.0), Some(7_000.0));
        let mut entries = vec![&a, &b, &c];

        let by_timestamp = sort_ids(&mut entries, compare_timestamp, SortDirection::Ascending);
        assert_eq!(by_timestamp, vec!["a", "b", "c"]);

        let by_timer = sort_ids(&mut entries, compare_timer_duration, SortDirection::Descending);
        assert_eq!(by_timer, vec!["a", "c", "b"]);

        let by_distance = sort_ids(&mut entries, compare_distance, SortDirection::Ascending);
        assert_eq!(by_distance, vec!["a", "c", "b"]);
    }

    #[test]
    fn ties_keep_insertion_order_in_both_directions() {
        let a = entry("a", Some(0), Some(5.0), None);
        let b = entry("b", Some(0), Some(5.0), None);

        // Each direction sorts from the table's insertion order, so equal
        // keys keep that order instead of being reversed.
        let mut asc_entries = vec![&a, &b];
        let asc = sort_ids(&mut asc_entries, compare_timer_duration, SortDirection::Ascending);
        assert_eq!(asc, vec!["a", "b"]);

        let mut desc_entries = vec![&a, &b];
        let desc = sort_ids(
            &mut desc_entries,
            compare_timer_duration,
            SortDirection::Descending,
        );
        assert_eq!(desc, vec!["a", "b"]);
    }

    #[test]
    fn click_cycle_runs_none_asc_desc_none_per_column() {
        let mut current: Option<SortState> = None;

        // A first click on a column sorts ascending.
        current = next_sort_state(current, "Timer time", compare_timer_duration);
        assert_eq!(
            current.map(|s| (s.key, s.direction)),
            Some(("Timer time", SortDirection::Ascending))
        );

        // The next click toggles to descending, and the third returns to
        // insertion order.
        current = next_sort_state(current, "Timer time", compare_timer_duration);
        assert_eq!(
            current.map(|s| (s.key, s.direction)),
            Some(("Timer time", SortDirection::Descending))
        );

        current = next_sort_state(current, "Timer time", compare_timer_duration);
        assert!(current.is_none());

        // A click on a different column starts ascending even if the active
        // sort was descending.
        current = next_sort_state(None, "Timer time", compare_timer_duration);
        current = next_sort_state(current, "Timer time", compare_timer_duration);
        current = next_sort_state(current, "Timestamp", compare_timestamp);
        assert_eq!(
            current.map(|s| (s.key, s.direction)),
            Some(("Timestamp", SortDirection::Ascending))
        );
    }
}
