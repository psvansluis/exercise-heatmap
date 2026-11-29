/// Pixel-to-value mapping for the slider track.
pub(crate) struct TrackGeometry {
    left: f64,
    width: f64,
    min: f64,
    max: f64,
}

impl TrackGeometry {
    /// None for a zero-width track or an empty/degenerate span.
    pub fn new(left: f64, width: f64, span: (f64, f64)) -> Option<Self> {
        (width > 0.0 && span.1 > span.0).then_some(Self {
            left,
            width,
            min: span.0,
            max: span.1,
        })
    }

    /// Slider value under a pointer x.
    pub fn value_at(&self, x: f64) -> f64 {
        let fraction = ((x - self.left) / self.width).clamp(0.0, 1.0);
        self.min + fraction * (self.max - self.min)
    }

    /// The lower end of the represented span.
    pub fn min(&self) -> f64 {
        self.min
    }

    /// The upper end of the represented span.
    pub fn max(&self) -> f64 {
        self.max
    }

    /// Position of `value` within `span`, as a percentage.
    ///
    /// Pure span math, deliberately not tied to a track: style computations
    /// use this without reading the DOM (a `NodeRef` read there would be
    /// both fragile and force a layout on every render).
    pub fn pct(value: f64, span: (f64, f64)) -> f64 {
        ((value - span.0) / (span.1 - span.0)).clamp(0.0, 1.0) * 100.0
    }
}
