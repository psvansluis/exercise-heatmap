use crate::components::popover::Popover;
use leptos::children::ToChildren;
use leptos::prelude::*;
use wasm_bindgen::JsCast;

/// The map toolbar's heatmap entry point: the on/off toggle plus a "Tune"
/// popover with the cell-size and saturation sliders. The popover appears
/// only while the heatmap is on, and opens automatically when the heatmap
/// is enabled so the controls are discoverable. Pure UI — the signals are
/// owned by the parent and drive the heatmap effect there.
#[component]
pub fn HeatmapControls(
    enabled: RwSignal<bool>,
    cell_px: RwSignal<f64>,
    saturation: RwSignal<f64>,
) -> impl IntoView {
    let tuning_open = RwSignal::new(false);

    view! {
        <div class="map-heatmap-control">
            <label class="map-heatmap-toggle" title="Show activity density by type as a cell heatmap">
                <input
                    type="checkbox"
                    prop:checked=move || enabled.get()
                    on:change=move |event| {
                        let checked = event
                            .target()
                            .and_then(|target| target.dyn_into::<web_sys::HtmlInputElement>().ok())
                            .is_some_and(|input| input.checked());
                        enabled.set(checked);
                        // Disabling the heatmap must not leave the panel
                        // open; enabling stays quiet — the caret invites.
                        if !checked {
                            tuning_open.set(false);
                        }
                    }
                />
                <span>"Heatmap"</span>
            </label>
            // The tuner segment is always present but disabled while the
            // heatmap is off, so the control's size never changes and the
            // toolbar around it stays put. A bare caret: the segmented
            // shape already says this tunes the checkbox beside it.
            <Popover
                open=tuning_open
                disabled=Signal::derive(move || !enabled.get())
                panel_label="Heatmap tuning"
                trigger_label="Heatmap tuning"
                trigger=ChildrenFn::to_children(|| view! { <span class="caret" /> })
            >
                <div class="map-heatmap-tuning">
                    <TuneSlider
                        label="Cell"
                        title="Target cell side length on screen, in pixels"
                        min=8.0 max=64.0 step=4.0
                        display=Signal::derive(move || format!("{:.0}px", cell_px.get()))
                        value=cell_px
                    />
                    <TuneSlider
                        label="Heat"
                        title="Cell saturates at this multiple of its diagonal"
                        min=2.0 max=12.0 step=0.5
                        display=Signal::derive(move || format!("{:.1}x", saturation.get()))
                        value=saturation
                    />
                </div>
                </Popover>
        </div>
    }
}

/// One labelled range slider of the heatmap tuning panel.
#[component]
fn TuneSlider(
    label: &'static str,
    title: &'static str,
    min: f64,
    max: f64,
    step: f64,
    /// The current value rendered next to the label, e.g. `"20px"`.
    display: Signal<String>,
    value: RwSignal<f64>,
) -> impl IntoView {
    view! {
        <label class="map-heatmap-tune" title=title>
            <span class="map-heatmap-tune-label">
                {label} " " {move || display.get()}
            </span>
            <input
                type="range"
                min=min max=max step=step
                prop:value=move || value.get()
                on:input=move |event| set_number_input(event, value)
            />
        </label>
    }
}

/// Reads a numeric form-control value into `signal`, ignoring unparseable
/// intermediate states (a range input never produces them while dragging).
fn set_number_input(event: leptos::ev::Event, signal: RwSignal<f64>) {
    let value = event
        .target()
        .and_then(|target| target.dyn_into::<web_sys::HtmlInputElement>().ok())
        .and_then(|input| input.value().parse::<f64>().ok());
    if let Some(value) = value {
        signal.set(value);
    }
}
