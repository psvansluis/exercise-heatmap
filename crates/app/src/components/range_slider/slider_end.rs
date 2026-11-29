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

    /// The opposite end.
    pub fn other(self) -> Self {
        match self {
            SliderEnd::Min => SliderEnd::Max,
            SliderEnd::Max => SliderEnd::Min,
        }
    }

    /// The stricter of two candidate limits for this end: a Min end takes the
    /// lower candidate, a Max end the higher.
    pub fn tighten<T: PartialOrd>(self, a: T, b: T) -> T {
        match self {
            SliderEnd::Min => {
                if a <= b {
                    a
                } else {
                    b
                }
            }
            SliderEnd::Max => {
                if a >= b {
                    a
                } else {
                    b
                }
            }
        }
    }

    /// A thumb at `value` may slide up to the resting position of the other
    /// one, never past. An unset other end defers to the span edge. All
    /// values are in slider space.
    pub fn clamped(self, value: f64, current: Bounds<f64>, span: (f64, f64)) -> f64 {
        let other = self.other().pick(current);
        let span_edge = match self {
            SliderEnd::Min => span.1,
            SliderEnd::Max => span.0,
        };
        self.tighten(value, other.unwrap_or(span_edge))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPAN: (f64, f64) = (0.0, 100.0);

    #[test]
    fn min_thumb_never_passes_the_max_thumb() {
        let current = Bounds {
            min: Some(10.0),
            max: Some(40.0),
        };
        assert_eq!(SliderEnd::Min.clamped(50.0, current, SPAN), 40.0);
        assert_eq!(SliderEnd::Min.clamped(10.0, current, SPAN), 10.0);
    }

    #[test]
    fn max_thumb_never_passes_the_min_thumb() {
        let current = Bounds {
            min: Some(10.0),
            max: Some(40.0),
        };
        assert_eq!(SliderEnd::Max.clamped(0.0, current, SPAN), 10.0);
        assert_eq!(SliderEnd::Max.clamped(40.0, current, SPAN), 40.0);
    }

    #[test]
    fn an_unset_other_end_falls_back_to_the_span_edge() {
        // The max thumb may slide all the way down to the span's lower edge.
        let open_below = Bounds {
            min: None,
            max: Some(40.0),
        };
        assert_eq!(SliderEnd::Max.clamped(90.0, open_below, SPAN), 90.0);
        assert_eq!(SliderEnd::Max.clamped(0.0, open_below, SPAN), 0.0);

        // The min thumb may slide all the way up to the span's upper edge.
        let open_above = Bounds {
            min: Some(10.0),
            max: None,
        };
        assert_eq!(SliderEnd::Min.clamped(100.0, open_above, SPAN), 100.0);
    }

    #[test]
    fn tighten_picks_the_stricter_candidate() {
        assert_eq!(SliderEnd::Min.tighten(30.0, 70.0), 30.0);
        assert_eq!(SliderEnd::Max.tighten(30.0, 70.0), 70.0);
    }
}
