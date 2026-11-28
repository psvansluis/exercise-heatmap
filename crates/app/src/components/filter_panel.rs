use chrono::{DateTime, NaiveDate, Utc, Weekday};
use exercise_domain::{ActivityCategory, ActivityEntry, ActivityId};
use indexmap::IndexMap;

use leptos::{
    IntoView,
    attr::global::{ClassAttribute, OnAttribute},
    callback::Callback,
    component,
    reactive::{
        signal::{ReadSignal, RwSignal},
        traits::{Get, Update, With},
        wrappers::read::Signal,
    },
    view,
};

use leptos::prelude::{ElementChild, GlobalAttributes, Memo, PropAttribute};
use wasm_bindgen::JsCast;
use web_sys::{Event, HtmlOptionElement, HtmlSelectElement};

use crate::{
    components::multiselect::MultiSelect,
    filter::ActivityFilters,
    utils::{event_element, event_input_element},
};

#[component]
pub fn FilterPanel(
    activities: ReadSignal<IndexMap<ActivityId, ActivityEntry>>,
    filters: RwSignal<ActivityFilters>,
) -> impl IntoView {
    let date_range =
        Memo::new(move |_old_value| activities.with(|activities| DateRange::new(activities)));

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
                    set_filter_fn=ActivityFilters::set_min_date
                    date_range=date_range
                    filters=filters
                />
                <DateFilterInput
                    label="End date"
                    input_id="end-date"
                    initial_date_fn=DateRange::max
                    set_filter_fn=ActivityFilters::set_max_date
                    date_range=date_range
                    filters=filters
                />
                <WeekdayInput filters=filters />
                <ActivityTypeInput filters=filters />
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
    set_filter_fn: fn(&mut ActivityFilters, Option<NaiveDate>),
    date_range: Memo<DateRange>,
    filters: RwSignal<ActivityFilters>,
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

const WEEKDAYS: [Weekday; 7] = {
    use chrono::Weekday::*;
    [Mon, Tue, Wed, Thu, Fri, Sat, Sun]
};

#[component]
fn WeekdayInput(filters: RwSignal<ActivityFilters>) -> impl IntoView {
    let weekday_options = WEEKDAYS.map(|day| (day, day.to_string())).to_vec();
    let selected_weekdays = Signal::derive(move || {
        filters.with(|f| {
            f.days_of_week()
                .map_or_else(Vec::new, |days| days.iter().copied().collect())
        })
    });
    let on_toggle_weekday = Callback::new(move |(day, included): (Weekday, bool)| {
        filters.update(|f| f.set_day_of_week(day, included));
    });
    view! {
        <MultiSelect
            placeholder = "Select days of the week"
            options = weekday_options
            selected = selected_weekdays
            on_toggle = on_toggle_weekday
        />
    }
}

const ACTIVITY_TYPE_CATEGORIES: [ActivityCategory; 6] = [
    ActivityCategory::Run,
    ActivityCategory::Walk,
    ActivityCategory::Hike,
    ActivityCategory::Ride,
    ActivityCategory::Swim,
    ActivityCategory::Other,
];

fn activity_category_label(category: ActivityCategory) -> &'static str {
    match category {
        ActivityCategory::Run => "Run",
        ActivityCategory::Walk => "Walk",
        ActivityCategory::Hike => "Hike",
        ActivityCategory::Ride => "Ride",
        ActivityCategory::Swim => "Swim",
        ActivityCategory::Other => "Other",
    }
}

#[component]
fn ActivityTypeInput(filters: RwSignal<ActivityFilters>) -> impl IntoView {
    let activity_type_options = ACTIVITY_TYPE_CATEGORIES
        .map(|category| (category, activity_category_label(category).to_string()))
        .to_vec();
    let selected_activity_types = Signal::derive(move || {
        filters.with(|f| {
            f.activity_type()
                .map_or_else(Vec::new, |categories| categories.iter().copied().collect())
        })
    });
    let on_toggle_activity_type =
        Callback::new(move |(category, included): (ActivityCategory, bool)| {
            filters.update(|f| f.set_activity_type(category, included));
        });
    view! {
        <MultiSelect
            placeholder = "Select activity types"
            options = activity_type_options
            selected = selected_activity_types
            on_toggle = on_toggle_activity_type
        />
    }
}
