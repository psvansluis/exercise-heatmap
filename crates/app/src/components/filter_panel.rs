use chrono::{NaiveDate, Weekday};
use exercise_domain::{Activity, ActivityCategory, ActivityEntry, ActivityId, Bounds};
use indexmap::IndexMap;

use leptos::{
    IntoView,
    attr::global::{ClassAttribute, OnAttribute},
    callback::Callback,
    component,
    html::Input,
    prelude::{ElementChild, Memo, PropAttribute},
    reactive::{
        signal::{ReadSignal, RwSignal},
        traits::{GetUntracked, Update, With},
        wrappers::read::Signal,
    },
    tachys::{html::node_ref::NodeRefAttribute, reactive_graph::node_ref::NodeRef},
    view,
};
use web_sys::{Event, HtmlInputElement};

use crate::{
    components::{
        multiselect::MultiSelect,
        range_slider::{RangeSlider, SliderEnd},
    },
    filter::ActivityFilters,
    format::{format_date, format_distance, format_duration},
    utils::event_element,
};

#[component]
pub fn FilterPanel(
    activities: ReadSignal<IndexMap<ActivityId, ActivityEntry>>,
    filters: RwSignal<ActivityFilters>,
) -> impl IntoView {
    let date_bounds = Memo::new(move |_| {
        activities.with(|activities| {
            observed_bounds(activities, |activity| {
                activity.started_at.map(|d| d.date_naive())
            })
        })
    });
    let distance_bounds = Memo::new(move |_| {
        activities
            .with(|activities| observed_bounds(activities, |activity| activity.distance_meters))
    });
    let timer_bounds = Memo::new(move |_| {
        activities.with(|activities| {
            observed_bounds(activities, |activity| activity.timer_duration_seconds)
        })
    });

    view! {
        <section class="filter-panel">
            <div class="filter-heading">
                <h2>"Filters"</h2>
            </div>
            <div class="filter-controls">
                <DateRangeFilter label="Date" bounds=date_bounds filters=filters />
                <WeekdayInput filters=filters />
                <ActivityTypeInput filters=filters />
                <NumericRangeFilter
                    label="Distance"
                    bounds=distance_bounds
                    filters=filters
                    get_filter=ActivityFilters::distance_meters
                    set_filter=ActivityFilters::set_distance_meters
                    format=format_distance
                />
                <NumericRangeFilter
                    label="Timer duration"
                    bounds=timer_bounds
                    filters=filters
                    get_filter=ActivityFilters::timer_duration_seconds
                    set_filter=ActivityFilters::set_timer_duration_seconds
                    format=format_duration
                />
            </div>
        </section>
    }
}

#[component]
fn DateRangeFilter(
    label: &'static str,
    bounds: Memo<Bounds<NaiveDate>>,
    filters: RwSignal<ActivityFilters>,
) -> impl IntoView {
    let selected = Signal::derive(move || filters.with(ActivityFilters::date));
    let on_change = Callback::new(move |value: Bounds<NaiveDate>| {
        filters.update(|f| {
            f.set_date(value);
        });
    });

    let min_input_ref = NodeRef::<Input>::new();
    let max_input_ref = NodeRef::<Input>::new();

    let on_thumb_activate = Callback::new(move |end: SliderEnd| {
        let input = match end {
            SliderEnd::Min => min_input_ref.get_untracked(),
            SliderEnd::Max => max_input_ref.get_untracked(),
        };
        if let Some(input) = input {
            let _ = input.show_picker();
        }
    });

    let date_change = |end: SliderEnd| {
        move |event: Event| {
            let Some(date) = event_element::<HtmlInputElement>(&event)
                .and_then(|input| input.value().parse::<NaiveDate>().ok())
            else {
                return;
            };
            filters.update(|f| {
                let mut bounds = f.date();
                match end {
                    SliderEnd::Min => bounds.min = Some(date),
                    SliderEnd::Max => bounds.max = Some(date),
                }
                f.set_date(bounds);
            });
        }
    };

    let ymd = |date: NaiveDate| date.format("%Y-%m-%d").to_string();

    // The anchors mirror the filter state, so each dialog opens preset to its
    // end's current value.
    let min_value = move || filters.with(|f| f.date().min).map(ymd);
    let max_value = move || filters.with(|f| f.date().max).map(ymd);

    // The dialogs may only navigate the observed span, and each end may not
    // cross the filter's other end.
    let min_anchor_min = move || bounds.with(|b| b.min).map(ymd);
    let min_anchor_max = move || {
        match (filters.with(|f| f.date().max), bounds.with(|b| b.max)) {
            (Some(filter), Some(observed)) => Some(filter.min(observed)),
            (filter, observed) => filter.or(observed),
        }
        .map(ymd)
    };
    let max_anchor_min = move || {
        match (filters.with(|f| f.date().min), bounds.with(|b| b.min)) {
            (Some(filter), Some(observed)) => Some(filter.max(observed)),
            (filter, observed) => filter.or(observed),
        }
        .map(ymd)
    };
    let max_anchor_max = move || bounds.with(|b| b.max).map(ymd);

    view! {
        <div class="date-range-filter">
            <RangeSlider
                label
                bounds
                selected
                on_change
                format=format_date
                on_thumb_activate
            />
            <input
                type="date"
                class="date-picker-anchor"
                node_ref=min_input_ref
                prop:value=min_value
                min=min_anchor_min
                max=min_anchor_max
                on:change=date_change(SliderEnd::Min)
            />
            <input
                type="date"
                class="date-picker-anchor"
                node_ref=max_input_ref
                prop:value=max_value
                min=max_anchor_min
                max=max_anchor_max
                on:change=date_change(SliderEnd::Max)
            />
        </div>
    }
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

#[component]
fn NumericRangeFilter(
    label: &'static str,
    bounds: Memo<Bounds<f64>>,
    filters: RwSignal<ActivityFilters>,
    get_filter: fn(&ActivityFilters) -> Bounds<f64>,
    set_filter: fn(&mut ActivityFilters, Bounds<f64>),
    format: fn(f64) -> String,
) -> impl IntoView {
    let selected = Signal::derive(move || filters.with(get_filter));
    let on_change = Callback::new(move |value: Bounds<f64>| {
        filters.update(|filters| set_filter(filters, value));
    });
    view! {
        <RangeSlider label bounds=bounds selected=selected on_change=on_change format=format />
    }
}

/// The smallest and largest values of some optional numeric property across
/// all activities; both ends None when no activity has the property.
fn observed_bounds<T: PartialOrd + Clone>(
    activities: &IndexMap<ActivityId, ActivityEntry>,
    value: impl Fn(&Activity) -> Option<T>,
) -> Bounds<T> {
    activities
        .values()
        .filter_map(|entry| value(&entry.activity))
        .collect()
}
