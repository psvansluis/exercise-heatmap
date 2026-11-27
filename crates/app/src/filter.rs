use std::collections::HashSet;

use chrono::{NaiveDate, Weekday};
use exercise_domain::{Activity, ActivityEntry, ActivityId, ActivityType};
use indexmap::IndexMap;
use leptos::reactive::{signal::RwSignal, traits::Update};

#[derive(Clone, Debug, Default)]
pub struct ActivityEntryFilters {
    min_date: Option<NaiveDate>,
    max_date: Option<NaiveDate>,
    day_of_week: Option<Weekday>,
    activity_type: Option<HashSet<ActivityType>>,
    distance_meters: Option<f64>,
    elapsed_duration_seconds: Option<f64>,
    timer_duration_seconds: Option<f64>,
}

impl ActivityEntryFilters {
    pub fn set_min_date(&mut self, date: Option<NaiveDate>) {
        self.min_date = date;
    }

    pub fn set_max_date(&mut self, date: Option<NaiveDate>) {
        self.max_date = date;
    }

    pub fn applies_to(&self, activity: &Activity) -> bool {
        // When any date filter is active, undated activities are excluded.
        if self.min_date.is_some() || self.max_date.is_some() {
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
        }

        // Additional filters can be applied here (activity_type, distance, etc.)

        true
    }

    pub fn update_activities(&self, activities: &RwSignal<IndexMap<ActivityId, ActivityEntry>>) {
        activities.update(|activities| {
            for (_, entry) in activities.iter_mut() {
                if !entry.can_include_on_map() {
                    continue;
                }
                entry.include_on_map = self.applies_to(&entry.activity);
            }
        });
    }
}

#[cfg(test)]
mod tests {

    use super::*;
    use chrono::NaiveDate;

    use chrono::{TimeZone, Utc};
    use exercise_domain::{Activity, ActivitySource};

    use crate::filter::ActivityEntryFilters;

    #[test]
    fn test_date_filtering() {
        let mut filters = ActivityEntryFilters::default();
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
}
