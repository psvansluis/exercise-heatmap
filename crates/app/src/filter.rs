use std::collections::HashSet;
use std::hash::Hash;

use chrono::Datelike;
use chrono::{NaiveDate, Weekday};
use exercise_domain::{Activity, ActivityCategory, Bounds};

#[derive(Clone, Debug, Default)]
pub struct ActivityFilters {
    min_date: Option<NaiveDate>,
    max_date: Option<NaiveDate>,
    days_of_week: Option<HashSet<Weekday>>,
    activity_type: Option<HashSet<ActivityCategory>>,
    distance_meters: Bounds<f64>,
    timer_duration_seconds: Bounds<f64>,
}

impl ActivityFilters {
    pub fn set_min_date(&mut self, date: Option<NaiveDate>) {
        self.min_date = date;
    }

    pub fn set_max_date(&mut self, date: Option<NaiveDate>) {
        self.max_date = date;
    }

    pub fn days_of_week(&self) -> Option<&HashSet<Weekday>> {
        self.days_of_week.as_ref()
    }

    pub fn set_day_of_week(&mut self, day: Weekday, included: bool) {
        toggle_set_member(&mut self.days_of_week, day, included);
    }

    pub fn activity_type(&self) -> Option<&HashSet<ActivityCategory>> {
        self.activity_type.as_ref()
    }

    pub fn set_activity_type(&mut self, category: ActivityCategory, included: bool) {
        toggle_set_member(&mut self.activity_type, category, included);
    }

    pub fn distance_meters(&self) -> Bounds<f64> {
        self.distance_meters
    }

    pub fn set_distance_meters(&mut self, bounds: Bounds<f64>) {
        self.distance_meters = bounds;
    }

    pub fn timer_duration_seconds(&self) -> Bounds<f64> {
        self.timer_duration_seconds
    }

    pub fn set_timer_duration_seconds(&mut self, bounds: Bounds<f64>) {
        self.timer_duration_seconds = bounds;
    }

    pub fn applies_to(&self, activity: &Activity) -> bool {
        // When any date filter is active, undated activities are excluded.
        if self.min_date.is_some() || self.max_date.is_some() || self.days_of_week.is_some() {
            let Some(started_at) = activity.started_at else {
                return false;
            };
            let date = started_at.date_naive();

            if let Some(min_date) = self.min_date {
                if date < min_date {
                    return false;
                }
            }

            if let Some(max_date) = self.max_date {
                if date > max_date {
                    return false;
                }
            }

            if let Some(days_of_week) = &self.days_of_week {
                if !days_of_week.contains(&date.weekday()) {
                    return false;
                }
            }
        }

        if let Some(categories) = &self.activity_type {
            if !categories.contains(&activity.activity_type.category()) {
                return false;
            }
        }

        // Range filters exclude activities lacking the filtered property,
        // mirroring how date filters exclude undated activities.
        if self.distance_meters.is_active() {
            let Some(distance) = activity.distance_meters else {
                return false;
            };
            if !self.distance_meters.contains(&distance) {
                return false;
            }
        }

        if self.timer_duration_seconds.is_active() {
            let Some(duration) = activity.timer_duration_seconds else {
                return false;
            };
            if !self.timer_duration_seconds.contains(&duration) {
                return false;
            }
        }

        true
    }
}

/// Inserts or removes `value` from `set`, collapsing an emptied set back to
/// `None` so that "no members" stays an inactive filter.
fn toggle_set_member<T: Eq + Hash>(set: &mut Option<HashSet<T>>, value: T, included: bool) {
    let members = set.get_or_insert_with(HashSet::new);
    match included {
        true => members.insert(value),
        false => members.remove(&value),
    };
    if members.is_empty() {
        *set = None;
    }
}

#[cfg(test)]
mod tests {

    use super::*;
    use chrono::NaiveDate;

    use chrono::{DateTime, TimeZone, Utc};
    use exercise_domain::{Activity, ActivityId, ActivitySource, ActivityType};

    use crate::filter::ActivityFilters;

    #[test]
    fn test_date_filtering() {
        let mut filters = ActivityFilters::default();
        filters.set_min_date(NaiveDate::from_ymd_opt(2023, 1, 1));
        filters.set_max_date(NaiveDate::from_ymd_opt(2023, 12, 31));

        let [
            activity_within_range,
            activity_outside_range,
            undated_activity,
        ] = [
            Utc.with_ymd_and_hms(2023, 6, 15, 0, 0, 0).single(),
            Utc.with_ymd_and_hms(2022, 6, 15, 0, 0, 0).single(),
            None,
        ]
        .map(|started_at| Activity {
            id: ActivityId("test-1".into()),
            source: ActivitySource::ImportedFile,
            source_id: None,
            name: None,
            activity_type: ActivityType::Run,
            started_at,
            elapsed_duration_seconds: None,
            timer_duration_seconds: None,
            distance_meters: None,
            bounds: None,
        });

        assert!(filters.applies_to(&activity_within_range));
        assert!(!filters.applies_to(&activity_outside_range));
        assert!(!filters.applies_to(&undated_activity));
    }

    fn activity_with(activity_type: ActivityType, started_at: Option<DateTime<Utc>>) -> Activity {
        Activity {
            id: ActivityId("test".into()),
            source: ActivitySource::ImportedFile,
            source_id: None,
            name: None,
            activity_type,
            started_at,
            elapsed_duration_seconds: None,
            timer_duration_seconds: None,
            distance_meters: None,
            bounds: None,
        }
    }

    #[test]
    fn test_activity_type_filtering() {
        let mut filters = ActivityFilters::default();
        filters.set_activity_type(ActivityCategory::Run, true);

        let [
            run_activity,
            ride_activity,
            yoga_activity,
            undated_run_activity,
        ] = [
            activity_with(
                ActivityType::Run,
                Utc.with_ymd_and_hms(2023, 6, 15, 0, 0, 0).single(),
            ),
            activity_with(
                ActivityType::Ride,
                Utc.with_ymd_and_hms(2023, 6, 15, 0, 0, 0).single(),
            ),
            activity_with(ActivityType::Other("Yoga".into()), None),
            activity_with(ActivityType::Run, None),
        ];

        assert!(filters.applies_to(&run_activity));
        assert!(!filters.applies_to(&ride_activity));
        // Other(_) values are their own category and are excluded unless Other is selected.
        assert!(!filters.applies_to(&yoga_activity));
        // The type filter does not exclude undated activities; only date filters do.
        assert!(filters.applies_to(&undated_run_activity));

        // Selecting Other admits every Other(_) value, regardless of its label.
        filters.set_activity_type(ActivityCategory::Other, true);
        assert!(filters.applies_to(&yoga_activity));

        // Toggling the last selected category off resets the filter to inactive.
        filters.set_activity_type(ActivityCategory::Run, false);
        filters.set_activity_type(ActivityCategory::Other, false);
        assert!(filters.applies_to(&ride_activity));
    }

    #[test]
    fn test_range_filtering() {
        let mut filters = ActivityFilters::default();
        filters.set_distance_meters(Bounds {
            min: Some(5_000.0),
            max: Some(10_000.0),
        });

        let mut short_run = activity_with(ActivityType::Run, None);
        short_run.distance_meters = Some(3_000.0);
        let mut long_run = activity_with(ActivityType::Run, None);
        long_run.distance_meters = Some(15_000.0);
        let mut in_range_run = activity_with(ActivityType::Run, None);
        in_range_run.distance_meters = Some(7_000.0);
        let no_distance_run = activity_with(ActivityType::Run, None);

        assert!(filters.applies_to(&in_range_run));
        assert!(!filters.applies_to(&short_run));
        assert!(!filters.applies_to(&long_run));
        // Activities without the filtered property are excluded once active.
        assert!(!filters.applies_to(&no_distance_run));

        // One-sided bounds stay open on the missing end.
        filters.set_distance_meters(Bounds {
            min: Some(5_000.0),
            max: None,
        });
        assert!(filters.applies_to(&long_run));

        // Inactive filter passes everything, including property-less activities.
        filters.set_distance_meters(Bounds::default());
        assert!(filters.applies_to(&no_distance_run));
    }
}
