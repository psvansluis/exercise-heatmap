use std::collections::HashSet;

use chrono::{DateTime, NaiveDate, Utc};
use exercise_domain::{ActivityEntry, ActivityId, ActivityType};
use indexmap::IndexMap;

use leptos::{
    IntoView,
    attr::global::{ClassAttribute, OnAttribute},
    component,
    reactive::{
        signal::RwSignal,
        traits::{Get, Update},
    },
    view,
};

use leptos::prelude::{ElementChild, GlobalAttributes, Memo, PropAttribute};

use crate::utils::event_input_element;

#[component]
pub fn FilterPanel(activities: RwSignal<IndexMap<ActivityId, ActivityEntry>>) -> impl IntoView {
    let filters = RwSignal::new(ActivityEntryFilters::new_empty());
    let date_range = Memo::new(move |_| {
        let activities = activities.get();
        (earliest_date(&activities), latest_date(&activities))
    });

    view! {
        <section class="filter-panel">
            <div class="filter-heading">
                <h2>"Filters"</h2>
            </div>
            <div class="filter-controls">
                <DateFilterInput
                    parameters=DateFilterParameters {
                        label: "Start date",
                        input_id: "start-date",
                        initial_date_fn: range_min,
                        set_filter_fn: ActivityEntryFilters::set_min_date,
                        date_range,
                        filters,
                    }
                />
                <DateFilterInput
                    parameters=DateFilterParameters {
                        label: "End date",
                        input_id: "end-date",
                        initial_date_fn: range_max,
                        set_filter_fn: ActivityEntryFilters::set_max_date,
                        date_range,
                        filters,
                    }
                />

                <button
                    on:click={move |_| {filters.get().update_activities(&activities)}}
                >"apply filters"</button>
            </div>
        </section>
    }
}

/// The `(earliest, latest)` activity dates, derived once from the activities signal.
type DateRange = (Option<DateTime<Utc>>, Option<DateTime<Utc>>);

#[derive(Clone, Copy)]
struct DateFilterParameters {
    label: &'static str,
    input_id: &'static str,
    initial_date_fn: fn(&DateRange) -> Option<DateTime<Utc>>,
    set_filter_fn: fn(&mut ActivityEntryFilters, Option<NaiveDate>),
    date_range: Memo<DateRange>,
    filters: RwSignal<ActivityEntryFilters>,
}

#[component]
fn DateFilterInput(parameters: DateFilterParameters) -> impl IntoView {
    let DateFilterParameters {
        label,
        input_id,
        initial_date_fn,
        set_filter_fn,
        date_range,
        filters,
    } = parameters;

    let value = move || format_activity_date(initial_date_fn(&date_range.get()));
    let min = move || format_activity_date(date_range.get().0);
    let max = move || format_activity_date(date_range.get().1);

    view! {
        <label for=input_id>{label}</label>
        <input
            id=input_id
            type="date"
            name=input_id
            prop:value=value
            min=min
            max=max
            on:change=move |event| {
                let date = event_input_element(&event)
                    .and_then(|input| input.value().parse::<NaiveDate>().ok());
                filters.update(|filters| set_filter_fn(filters, date));
            }
        />
    }
}

fn format_activity_date(date: Option<DateTime<Utc>>) -> Option<String> {
    date.map(|date| date.format("%Y-%m-%d").to_string())
}

fn range_min(date_range: &DateRange) -> Option<DateTime<Utc>> {
    date_range.0
}

fn range_max(date_range: &DateRange) -> Option<DateTime<Utc>> {
    date_range.1
}

fn date_by_condition(
    activities: &IndexMap<ActivityId, ActivityEntry>,
    condition: fn(&DateTime<Utc>, &DateTime<Utc>) -> bool,
) -> Option<DateTime<Utc>> {
    activities
        .values()
        .filter_map(|entry| entry.activity.started_at)
        .reduce(|a, b| if condition(&a, &b) { a } else { b })
}

fn earliest_date(activities: &IndexMap<ActivityId, ActivityEntry>) -> Option<DateTime<Utc>> {
    date_by_condition(activities, |a, b| a < b)
}

fn latest_date(activities: &IndexMap<ActivityId, ActivityEntry>) -> Option<DateTime<Utc>> {
    date_by_condition(activities, |a, b| a > b)
}

#[derive(Clone, Debug, Default)]
struct ActivityEntryFilters {
    min_date: Option<NaiveDate>,
    max_date: Option<NaiveDate>,
    activity_type: Option<HashSet<ActivityType>>,
    distance_meters: Option<f64>,
    elapsed_duration_seconds: Option<f64>,
    timer_duration_seconds: Option<f64>,
}

impl ActivityEntryFilters {
    fn new_empty() -> Self {
        Self {
            min_date: None,
            max_date: None,
            activity_type: None,
            distance_meters: None,
            elapsed_duration_seconds: None,
            timer_duration_seconds: None,
        }
    }

    fn set_min_date(&mut self, date: Option<NaiveDate>) {
        self.min_date = date;
    }

    fn set_max_date(&mut self, date: Option<NaiveDate>) {
        self.max_date = date;
    }

    fn applies_to(&self, entry: &ActivityEntry) -> bool {
        let activity = &entry.activity;

        if let Some(min_date) = self.min_date {
            if let Some(started_at) = activity.started_at {
                if started_at.date_naive() < min_date {
                    return false;
                }
            }
        }

        if let Some(max_date) = self.max_date {
            if let Some(started_at) = activity.started_at {
                if started_at.date_naive() > max_date {
                    return false;
                }
            }
        }

        // Additional filters can be applied here (activity_type, distance, etc.)

        true
    }

    fn update_activities(&self, activities: &RwSignal<IndexMap<ActivityId, ActivityEntry>>) {
        activities.update(|activities| {
            for (_, entry) in activities.iter_mut() {
                if !entry.can_include_on_map() {
                    continue;
                }
                entry.include_on_map = self.applies_to(entry);
            }
        });
    }
}
