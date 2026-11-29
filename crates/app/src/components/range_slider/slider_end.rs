use exercise_domain::Bounds;

/// Which end of a dual-thumb slider a gesture or value refers to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SliderEnd {
    Min,
    Max,
}

impl SliderEnd {
    /// This end's value of a bounds pair.
    pub fn pick<T: Clone>(self, bounds: Bounds<T>) -> Option<T> {
        match self {
            SliderEnd::Min => bounds.min,
            SliderEnd::Max => bounds.max,
        }
    }

    /// Commits a value to this end of a bounds pair.
    pub fn set<T>(self, bounds: &mut Bounds<T>, value: T) {
        match self {
            SliderEnd::Min => bounds.min = Some(value),
            SliderEnd::Max => bounds.max = Some(value),
        }
    }
}
