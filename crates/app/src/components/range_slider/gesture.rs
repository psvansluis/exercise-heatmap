use super::SliderEnd;

/// What the pointer is currently doing on the slider.
///
/// The variants are mutually exclusive by construction: at most one gesture
/// is ever active, so there is no two-signal invariant to maintain by hand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Gesture {
    /// A thumb is pressed but has not moved yet: a candidate activation click.
    Pending(SliderEnd),
    /// A thumb is actively sliding, with its in-progress value.
    Drag(SliderEnd, f64),
}
