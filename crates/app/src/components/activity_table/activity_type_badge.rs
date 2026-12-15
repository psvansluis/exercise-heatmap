//! The activity-type badge: a color-coded pill naming the activity type,
//! with its Iconoir icon. Tinting comes from the shared activity palette via
//! the `--type-color` custom property.

use crate::colors::type_color_hex;
use exercise_domain::ActivityType;
use leptos::prelude::*;

/// The Iconoir class for one activity type. `Other` types fall back to the
/// neutral `activity` pulse icon so unknown labels still get a mark.
fn iconoir_class(activity_type: &ActivityType) -> &'static str {
    match activity_type {
        ActivityType::Run => "iconoir-running",
        ActivityType::Walk => "iconoir-walking",
        ActivityType::Ride => "iconoir-bicycle",
        ActivityType::Swim => "iconoir-swimming",
        ActivityType::Other(_) => "iconoir-activity",
    }
}

/// The pill label for one activity type; raw labels pass through unchanged.
fn display_activity_type(activity_type: &ActivityType) -> String {
    match activity_type {
        ActivityType::Run => "Run".into(),
        ActivityType::Walk => "Walk".into(),
        ActivityType::Ride => "Ride".into(),
        ActivityType::Swim => "Swim".into(),
        ActivityType::Other(raw) => raw.clone(),
    }
}

/// The color-coded type pill for one activity, owned entirely by this
/// component so rows only supply the type.
#[component]
pub fn ActivityTypeBadge(activity_type: ActivityType) -> impl IntoView {
    let style = format!("--type-color: {};", type_color_hex(&activity_type));
    view! {
        <span class="activity-type-badge" style=style>
            <i class=format!("activity-type-icon {}", iconoir_class(&activity_type)) aria-hidden="true"></i>
            {display_activity_type(&activity_type)}
        </span>
    }
}
