use chrono::{DateTime, NaiveDate, Utc};
use exercise_domain::{ActivityEntry, ActivityId};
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
use web_sys::Event;

use crate::{filter::ActivityEntryFilters, utils::event_input_element};

#[component]
pub fn FilterPanel(activities: RwSignal<IndexMap<ActivityId, ActivityEntry>>) -> impl IntoView {
    let filters = RwSignal::new(ActivityEntryFilters::default());
    let date_range = Memo::new(move |_| {
        let activities = activities.get();
        DateRange::new(&activities)
    });

    view! {
        <section class="filter-panel">
            <div class="filter-heading">
                <h2>"Filters"</h2>
            </div>
            <div class="filter-controls">
                <DateFilterInput
                    label="Start date"
                    input_id="start-date"
                    initial_date_fn=DateRange::min
                    set_filter_fn=ActivityEntryFilters::set_min_date
                    date_range=date_range
                    filters=filters
                />
                <DateFilterInput
                    label="End date"
                    input_id="end-date"
                    initial_date_fn=DateRange::max
                    set_filter_fn=ActivityEntryFilters::set_max_date
                    date_range=date_range
                    filters=filters
                />

                <button
                    on:click={move |_| {filters.get().update_activities(&activities)}}
                >"apply filters"</button>
            </div>
        </section>
    }
}

/// The earliest and latest activity dates, derived once from the activities signal.
///
/// Memo values must implement `PartialEq` so Leptos can skip propagation when
/// nothing changed.
#[derive(Clone, Copy, PartialEq)]
struct DateRange {
    min: Option<DateTime<Utc>>,
    max: Option<DateTime<Utc>>,
}

impl DateRange {
    fn new(activities: &IndexMap<ActivityId, ActivityEntry>) -> Self {
        let started = || {
            activities
                .values()
                .filter_map(|entry| entry.activity.started_at)
        };
        Self {
            min: started().min(),
            max: started().max(),
        }
    }

    fn min(&self) -> Option<DateTime<Utc>> {
        self.min
    }

    fn max(&self) -> Option<DateTime<Utc>> {
        self.max
    }
}

#[component]
fn DateFilterInput(
    label: &'static str,
    input_id: &'static str,
    initial_date_fn: fn(&DateRange) -> Option<DateTime<Utc>>,
    set_filter_fn: fn(&mut ActivityEntryFilters, Option<NaiveDate>),
    date_range: Memo<DateRange>,
    filters: RwSignal<ActivityEntryFilters>,
) -> impl IntoView {
    let value = move || format_activity_date(initial_date_fn(&date_range.get()));
    let min = move || format_activity_date(date_range.get().min());
    let max = move || format_activity_date(date_range.get().max());
    let on_change = move |event: Event| {
        let date =
            event_input_element(&event).and_then(|input| input.value().parse::<NaiveDate>().ok());
        filters.update(|filters| set_filter_fn(filters, date));
    };

    view! {
        <label for=input_id>{label}</label>
        <input
            id=input_id
            type="date"
            name=input_id
            prop:value=value
            min=min
            max=max
            on:change=on_change
        />
    }
}

fn format_activity_date(date: Option<DateTime<Utc>>) -> Option<String> {
    date.map(|date| date.format("%Y-%m-%d").to_string())
}
