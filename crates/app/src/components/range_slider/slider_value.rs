use chrono::{Datelike, NaiveDate};

use exercise_domain::Bounds;

/// A value that can be positioned on the slider's f64 axis.
///
/// Implementors guarantee `into_slider` is order-preserving: the slider
/// performs ALL ordering in slider space, never in `Self` space.
pub trait SliderValue: Copy + PartialEq + Send + Sync + 'static {
    fn into_slider(self) -> f64;
    fn from_slider(value: f64) -> Self;
}

impl SliderValue for f64 {
    fn into_slider(self) -> f64 {
        self
    }
    fn from_slider(value: f64) -> Self {
        value
    }
}

impl SliderValue for NaiveDate {
    fn into_slider(self) -> f64 {
        self.num_days_from_ce() as f64
    }

    fn from_slider(value: f64) -> Self {
        NaiveDate::from_num_days_from_ce_opt(value.round() as i32)
            .expect("slider values always lie within the observed date span")
    }
}

/// Converts a whole selection from value space to slider space.
pub(crate) fn into_slider<T: SliderValue>(bounds: Bounds<T>) -> Bounds<f64> {
    Bounds {
        min: bounds.min.map(SliderValue::into_slider),
        max: bounds.max.map(SliderValue::into_slider),
    }
}
