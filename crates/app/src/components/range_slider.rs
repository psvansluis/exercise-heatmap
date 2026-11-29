use leptos::{
    callback::{Callable, Callback},
    component,
    ev::PointerEvent,
    html::Div,
    prelude::*,
    view,
    IntoView,
};

use exercise_domain::Bounds;

use crate::format::EMPTY_DASH;

#[derive(Clone, Copy, PartialEq)]
enum Thumb {
    Min,
    Max,
}

/// A dual-thumb range slider drawn on a plain div, driven by pointer events.
///
/// The observed data span comes from `bounds`; dragging commits the whole
/// selected pair through `on_change` once, on pointer release. Keyboard and
/// screen-reader support are not implemented yet.
#[component]
pub fn RangeSlider(
    label: &'static str,
    bounds: Memo<Bounds<f64>>,
    selected: Signal<Bounds<f64>>,
    on_change: Callback<Bounds<f64>>,
    format: fn(f64) -> String,
) -> impl IntoView {
    let track_ref = NodeRef::<Div>::new();
    // The thumb being dragged and its in-progress value; None while idle.
    let drag: RwSignal<Option<(Thumb, f64)>> = RwSignal::new(None);

    // The usable data span, or None when there is nothing to slide over.
    let span = move || match bounds.get() {
        Bounds {
            min: Some(min),
            max: Some(max),
        } if max > min => Some((min, max)),
        _ => None,
    };

    let value_at = move |event: &PointerEvent| -> Option<f64> {
        let (min, max) = span()?;
        let track = track_ref.get_untracked()?;
        let rect = track.get_bounding_client_rect();
        let width = rect.width();
        if width <= 0.0 {
            return None;
        }
        let fraction =
            ((event.client_x() as f64 - rect.left() as f64) / width).clamp(0.0, 1.0);
        Some(min + fraction * (max - min))
    };

    // Non-capturing, hence Copy: safe to use from several closures below.
    let pct = |value: f64, (min, max): (f64, f64)| {
        ((value - min) / (max - min)).clamp(0.0, 1.0) * 100.0
    };

    // The bounds currently shown: the selection, with the dragged thumb's
    // in-progress value merged in so dragging previews live.
    let shown = Memo::new(move |_| {
        let mut bounds = selected.get();
        if let Some((thumb, value)) = drag.get() {
            match thumb {
                Thumb::Min => bounds.min = Some(value),
                Thumb::Max => bounds.max = Some(value),
            }
        }
        bounds
    });

    let on_pointer_down = move |event: PointerEvent| {
        let Some(value) = value_at(&event) else {
            return;
        };
        let Some((min, max)) = span() else {
            return;
        };
        let current = selected.get_untracked();
        let current_min = current.min.unwrap_or(min);
        let current_max = current.max.unwrap_or(max);
        let thumb = if (value - current_min).abs() <= (current_max - value).abs() {
            Thumb::Min
        } else {
            Thumb::Max
        };
        drag.set(Some((thumb, value)));
        if let Some(track) = track_ref.get_untracked() {
            let _ = track.set_pointer_capture(event.pointer_id());
        }
    };

    let on_pointer_move = move |event: PointerEvent| {
        let Some((thumb, _)) = drag.get_untracked() else {
            return;
        };
        let Some(value) = value_at(&event) else {
            return;
        };
        let Some((min, max)) = span() else {
            return;
        };
        // A thumb may slide up to the resting position of the other one.
        let current = selected.get_untracked();
        let clamped = match thumb {
            Thumb::Min => value.min(current.max.unwrap_or(max)),
            Thumb::Max => value.max(current.min.unwrap_or(min)),
        };
        drag.update(|drag| *drag = Some((thumb, clamped)));
    };

    let on_pointer_up = move |_event: PointerEvent| {
        let Some((thumb, value)) = drag.get_untracked() else {
            return;
        };
        drag.set(None);
        let mut committed = selected.get_untracked();
        match thumb {
            Thumb::Min => committed.min = Some(value),
            Thumb::Max => committed.max = Some(value),
        }
        on_change.run(committed);
    };

    // A cancelled gesture (e.g. the browser claims the pointer) is discarded.
    let on_pointer_cancel = move |_event: PointerEvent| {
        drag.set(None);
    };

    let min_text = move || match (span(), shown.get().min) {
        (Some((min, _)), shown_min) => format(shown_min.unwrap_or(min)),
        _ => EMPTY_DASH.to_string(),
    };
    let max_text = move || match (span(), shown.get().max) {
        (Some((_, max)), shown_max) => format(shown_max.unwrap_or(max)),
        _ => EMPTY_DASH.to_string(),
    };

    let fill_left = move || match (span(), shown.get()) {
        (Some(span), bounds) => format!("{}%", pct(bounds.min.unwrap_or(span.0), span)),
        _ => "0%".to_string(),
    };
    let fill_width = move || match (span(), shown.get()) {
        (Some(span), bounds) => {
            let left = pct(bounds.min.unwrap_or(span.0), span);
            let right = pct(bounds.max.unwrap_or(span.1), span);
            format!("{}%", right - left)
        }
        _ => "0%".to_string(),
    };
    let thumb_min_left = move || match (span(), shown.get()) {
        (Some(span), bounds) => format!("{}%", pct(bounds.min.unwrap_or(span.0), span)),
        _ => "0%".to_string(),
    };
    let thumb_max_left = move || match (span(), shown.get()) {
        (Some(span), bounds) => format!("{}%", pct(bounds.max.unwrap_or(span.1), span)),
        _ => "0%".to_string(),
    };

    view! {
        <div class="range-slider">
            <div class="range-slider-header">
                <label>{label}</label>
                <span class="range-slider-values">
                    {min_text}" – "{max_text}
                </span>
            </div>
            <div
                class="range-slider-track"
                node_ref=track_ref
                on:pointerdown=on_pointer_down
                on:pointermove=on_pointer_move
                on:pointerup=on_pointer_up
                on:pointercancel=on_pointer_cancel
            >
                <div class="range-slider-fill" style:left=fill_left style:width=fill_width />
                <div class="range-slider-thumb" style:left=thumb_min_left />
                <div class="range-slider-thumb" style:left=thumb_max_left />
            </div>
        </div>
    }
}
