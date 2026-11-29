use leptos::{
    IntoView,
    callback::{Callable, Callback},
    component,
    ev::PointerEvent,
    html::Div,
    prelude::*,
    view,
};

mod slider_value;

use exercise_domain::Bounds;
pub use slider_value::SliderValue;
use slider_value::into_slider;
use track_geometry::TrackGeometry;
mod track_geometry;

use crate::format::EMPTY_DASH;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SliderEnd {
    Min,
    Max,
}

/// What the pointer is currently doing on the slider.
///
/// The variants are mutually exclusive by construction: at most one gesture
/// is ever active, so there is no two-signal invariant to maintain by hand.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Gesture {
    /// A thumb is pressed but has not moved yet: a candidate activation click.
    Pending(SliderEnd),
    /// A thumb is actively sliding, with its in-progress value.
    Drag(SliderEnd, f64),
}

/// A dual-thumb range slider drawn on a plain div, driven by pointer events.
///
/// The observed data span comes from `bounds`; dragging commits the whole
/// selected pair through `on_change` once, on pointer release. Keyboard and
/// screen-reader support are not implemented yet.
#[component]
pub fn RangeSlider<T: SliderValue>(
    label: &'static str,
    bounds: Memo<Bounds<T>>,
    selected: Signal<Bounds<T>>,
    on_change: Callback<Bounds<T>>,
    format: fn(T) -> String,
    #[prop(optional)] on_thumb_activate: Option<Callback<SliderEnd>>,
) -> impl IntoView {
    let track_ref = NodeRef::<Div>::new();
    let gesture: RwSignal<Option<Gesture>> = RwSignal::new(None);

    // The usable data span, or None when there is nothing to slide over.
    let span = move || {
        let bounds = into_slider(bounds.get());
        match (bounds.min, bounds.max) {
            (Some(min), Some(max)) => (max > min).then_some((min, max)),
            _ => None,
        }
    };

    // The track's pixel geometry for the current span, if it is renderable.
    let geometry = move || -> Option<TrackGeometry> {
        let (min, max) = span()?;
        let track = track_ref.get_untracked()?;
        let rect = track.get_bounding_client_rect();
        TrackGeometry::new(rect.left(), rect.width(), (min, max))
    };

    // The bounds currently shown: the selection, with the dragged thumb's
    // in-progress value merged in so dragging previews live.
    let shown = Memo::new(move |_| {
        let mut bounds = selected.get();
        if let Some(Gesture::Drag(slider_end, value)) = gesture.get() {
            let value = T::from_slider(value);
            match slider_end {
                SliderEnd::Min => bounds.min = Some(value),
                SliderEnd::Max => bounds.max = Some(value),
            }
        }
        bounds
    });

    let shown_slider = Memo::new(move |_| into_slider(shown.get()));

    // Pressing the track jumps the nearest thumb to the cursor and drags from
    // there; a drag is seeded immediately because a track press is never an
    // activation click.
    let track_pointer_down = move |event: PointerEvent| {
        let Some(geometry) = geometry() else {
            return;
        };
        let current = into_slider(selected.get_untracked());
        let value = geometry.value_at(event.client_x() as f64);

        let thumb = if (value - current.min.unwrap_or(geometry.min())).abs()
            <= (current.max.unwrap_or(geometry.max()) - value).abs()
        {
            SliderEnd::Min
        } else {
            SliderEnd::Max
        };
        gesture.set(Some(Gesture::Drag(thumb, value)));
        if let Some(track) = track_ref.get_untracked() {
            let _ = track.set_pointer_capture(event.pointer_id());
        }
    };

    // Pressing a thumb starts a pending activation; the first move promotes
    // it to a drag. stop_propagation keeps the track handler (click-to-jump)
    // out of the way.
    let thumb_pointer_down = move |end: SliderEnd| {
        move |event: PointerEvent| {
            event.stop_propagation();
            gesture.set(Some(Gesture::Pending(end)));
            if let Some(track) = track_ref.get_untracked() {
                let _ = track.set_pointer_capture(event.pointer_id());
            }
        }
    };

    let on_pointer_move = move |event: PointerEvent| {
        let Some(active) = gesture.get_untracked() else {
            return;
        };
        let Some(geometry) = geometry() else {
            return;
        };
        let value = geometry.value_at(event.client_x() as f64);
        match active {
            // Promotion: a pressed thumb that starts moving becomes a drag.
            Gesture::Pending(slider_end) => {
                gesture.set(Some(Gesture::Drag(slider_end, value)));
            }
            Gesture::Drag(slider_end, _) => {
                let current = into_slider(selected.get_untracked());
                // A thumb may slide up to the resting position of the other one.
                let clamped = match slider_end {
                    SliderEnd::Min => value.min(current.max.unwrap_or(geometry.max())),
                    SliderEnd::Max => value.max(current.min.unwrap_or(geometry.min())),
                };
                gesture.set(Some(Gesture::Drag(slider_end, clamped)));
            }
        }
    };

    let on_pointer_up = move |_event: PointerEvent| {
        match gesture.get_untracked() {
            // A stationary thumb press was a click: activate, commit nothing.
            Some(Gesture::Pending(end)) => {
                gesture.set(None);
                if let Some(hook) = on_thumb_activate {
                    hook.run(end);
                }
            }
            // The end of a drag: commit the in-progress value.
            Some(Gesture::Drag(thumb, value)) => {
                gesture.set(None);
                let mut committed = selected.get_untracked();
                let value = T::from_slider(value);
                match thumb {
                    SliderEnd::Min => committed.min = Some(value),
                    SliderEnd::Max => committed.max = Some(value),
                }
                on_change.run(committed);
            }
            None => {}
        }
    };

    // A cancelled gesture (e.g. the browser claims the pointer) is discarded.
    let on_pointer_cancel = move |_event: PointerEvent| {
        gesture.set(None);
    };

    let end_text = move |end: SliderEnd| -> String {
        let (Some((min, max)), bounds) = (span(), shown.get()) else {
            return EMPTY_DASH.to_string();
        };
        let (shown_value, fallback) = match end {
            SliderEnd::Min => (bounds.min, min),
            SliderEnd::Max => (bounds.max, max),
        };
        format(shown_value.unwrap_or_else(|| T::from_slider(fallback)))
    };

    let fill_left = move || match (span(), shown_slider.get()) {
        (Some(span), bounds) => {
            format!("{}%", TrackGeometry::pct(bounds.min.unwrap_or(span.0), span))
        }
        _ => "0%".to_string(),
    };
    let fill_width = move || match (span(), shown_slider.get()) {
        (Some(span), bounds) => {
            let left = TrackGeometry::pct(bounds.min.unwrap_or(span.0), span);
            let right = TrackGeometry::pct(bounds.max.unwrap_or(span.1), span);
            format!("{}%", right - left)
        }
        _ => "0%".to_string(),
    };
    let thumb_min_left = move || match (span(), shown_slider.get()) {
        (Some(span), bounds) => {
            format!("{}%", TrackGeometry::pct(bounds.min.unwrap_or(span.0), span))
        }
        _ => "0%".to_string(),
    };
    let thumb_max_left = move || match (span(), shown_slider.get()) {
        (Some(span), bounds) => {
            format!("{}%", TrackGeometry::pct(bounds.max.unwrap_or(span.1), span))
        }
        _ => "0%".to_string(),
    };

    view! {
        <div class="range-slider">
            <div class="range-slider-header">
                <label>{label}</label>
                <span class="range-slider-values">
                    {move || end_text(SliderEnd::Min)}" – "{move || end_text(SliderEnd::Max)}
                </span>
            </div>
            <div
                class="range-slider-track"
                node_ref=track_ref
                on:pointerdown=track_pointer_down
                on:pointermove=on_pointer_move
                on:pointerup=on_pointer_up
                on:pointercancel=on_pointer_cancel
            >
                <div class="range-slider-fill" style:left=fill_left style:width=fill_width />
                <button
                    class="range-slider-thumb"
                    type="button"
                    style:left=thumb_min_left
                    on:pointerdown=thumb_pointer_down(SliderEnd::Min)
                />
                <button
                    class="range-slider-thumb"
                    type="button"
                    style:left=thumb_max_left
                    on:pointerdown=thumb_pointer_down(SliderEnd::Max)
                />
            </div>
        </div>
    }
}
