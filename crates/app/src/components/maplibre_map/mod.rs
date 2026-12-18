use std::rc::Rc;

use exercise_domain::{ActivityEntry, ActivityId, Coordinate};
use indexmap::IndexMap;
use leptos::prelude::*;
use wasm_bindgen::JsCast;

mod adapter;
pub(crate) mod geojson;
mod heatmap;
mod lifecycle;
mod options;
mod status;

use crate::colors::ActivityColors;
use self::adapter::Viewport;
use adapter::Map;
use options::MapOptions;
use status::{MapStatus, unavailable_message};

const DEFAULT_ZOOM: f64 = 10.0;
const DEFAULT_MIN_ZOOM: f64 = 2.0;
const DEFAULT_MAX_ZOOM: f64 = 19.0;
const DEFAULT_TILE_URL: &str = "https://tile.openstreetmap.org/{z}/{x}/{y}.png";
const DEFAULT_TILE_ATTRIBUTION: &str = "© <a href=\"https://www.openstreetmap.org/copyright\" target=\"_blank\" rel=\"noopener noreferrer\">OpenStreetMap contributors</a>";
const DEFAULT_TILE_SERVICE_LABEL: &str = "OpenStreetMap";
const DEFAULT_LOAD_TIMEOUT_MS: u32 = 15_000;

// Leptos owns the map's lifetime, configuration, and all UI state; the
// modules below own the renderer bridge and the load lifecycle.
#[component]
pub fn MapLibreMap(
    /// Center of the map as `[longitude, latitude]`; `None` while no
    /// activity has provided a center yet, in which case moves are skipped.
    center: Signal<Option<Coordinate>>,
    #[prop(default = DEFAULT_ZOOM)] zoom: f64,
    #[prop(default = DEFAULT_MIN_ZOOM)] min_zoom: f64,
    #[prop(default = DEFAULT_MAX_ZOOM)] max_zoom: f64,
    /// Template tile URL with `{z}`, `{x}`, `{y}` placeholders.
    #[prop(default = DEFAULT_TILE_URL.to_string())]
    tile_url: String,
    /// HTML shown in the map attribution control.
    #[prop(default = DEFAULT_TILE_ATTRIBUTION.to_string())]
    tile_attribution: String,
    /// Label shown in the toolbar once the map has loaded.
    #[prop(default = DEFAULT_TILE_SERVICE_LABEL.to_string())]
    tile_service_label: String,
    /// How long to wait for tiles before declaring the map unavailable.
    #[prop(default = DEFAULT_LOAD_TIMEOUT_MS)]
    load_timeout_ms: u32,
    /// Activity entries whose tracks should be drawn on the map.
    #[prop(into, default = Signal::derive(|| Vec::new()))]
    active_entries: Signal<Vec<ActivityEntry>>,
    /// Track colours by activity type; unlisted types use the palette's
    /// fallback colour.
    #[prop(default = ActivityColors::default())]
    activity_colors: ActivityColors,
) -> impl IntoView {
    let map_container = NodeRef::<leptos::html::Div>::new();
    let status = RwSignal::new(MapStatus::Starting);
    let handle = lifecycle::MapHandle::new();

    // Heatmap state: an explicit toggle plus the zoom tier the grid is
    // currently binned at. The viewport signal is fed by the bridge's
    // moveend callback; the tier memo means panning within a tier costs
    // nothing. Cell size and saturation are exposed as tuning controls
    // while the defaults are being calibrated (PLAN.md §8).
    let heatmap_enabled = RwSignal::new(false);
    let heatmap_cell_px = RwSignal::new(heatmap::DEFAULT_CELL_PX);
    let heatmap_saturation = RwSignal::new(heatmap::DEFAULT_SATURATION_DIAGONALS);
    let initial_center = center.get_untracked().unwrap_or(Coordinate::new(0.0, 0.0));
    let (map_viewport, map_viewport_write) =
        RwSignal::new(Viewport::initial(initial_center, zoom)).split();
    let heatmap_tier = Memo::new(move |_| heatmap::zoom_tier(map_viewport.get().zoom));

    let options = Rc::new(MapOptions::openstreetmap(
        // One-time snapshot of the center at map construction, taken
        // untracked because component bodies run outside a reactive context.
        // The map is only mounted once a center exists (`MapWrapper`'s
        // `Show` gates on it); the fallback only covers the transient state,
        // and later center changes flow through the center effect below.
        initial_center,
        zoom,
        min_zoom,
        max_zoom,
        tile_url,
        tile_attribution,
    ));

    map_container.on_load({
        let handle = handle.clone();

        move |container| {
            let handle = handle.clone();
            let options = Rc::clone(&options);

            leptos::task::spawn_local(async move {
                status.set(MapStatus::Loading);

                match Map::create(container, &options).await {
                    Ok(map) if handle.is_cancelled() => map.remove(),
                    Ok(map) => {
                        handle.store(map.clone());
                        // The bridge's only JS→Rust channel: every moveend
                        // reports the viewport into the signal above.
                        handle.watch_viewport(&map, move |viewport| {
                            map_viewport_write.set(viewport)
                        });
                        lifecycle::watch_map_load(map, status, handle, load_timeout_ms);
                    }
                    Err(reason) => {
                        status.set(MapStatus::Unavailable(unavailable_message(reason)));
                    }
                }
            });
        }
    });

    on_cleanup({
        let handle = handle.clone();
        move || handle.dispose()
    });

    // Reactively push track changes whenever the active entries or map
    // status change. Each run sends only the diff against what the source
    // already shows, so updates cost is proportional to what changed.
    let heatmap_colors = activity_colors.clone();
    Effect::new({
        let handle = handle.clone();
        let mut rendered = IndexMap::<ActivityId, u64>::new();
        move |_| {
            handle.with_ready_map(status, |map| {
                // Diagnostic timing: with() rebuilds the active entries
                // (the derive still clones each matching entry once) and
                // the fingerprint/diff pass runs against the borrow.
                let diff =
                    active_entries.with(|entries| geojson::track_diff(&mut rendered, entries));
                if diff.change_count() > 0 {
                    map.update_tracks(&diff, &activity_colors);
                }
            });
        }
    });

    Effect::new({
        let handle = handle.clone();
        move |_| {
            handle.with_ready_map(status, |map| {
                if let Some(center) = center.get() {
                    map.update_center(center);
                }
            });
        }
    });

    // Reactively push heatmap cell changes. Depends on the toggle, the zoom
    // tier, the active entries, and map readiness; each run sends only the
    // diff against the currently rendered cells. Disabling clears the cells
    // and hides the layer; enabling recomputes from scratch.
    Effect::new({
        let handle = handle;
        let activity_colors = heatmap_colors;
        let mut rendered_cells = IndexMap::<heatmap::CellIndex, heatmap::HeatmapCell>::new();
        move |_| {
            handle.with_ready_map(status, |map| {
                let enabled = heatmap_enabled.get();
                let tier = heatmap_tier.get();
                if enabled {
                    let diff = active_entries.with(|entries| {
                        heatmap::cell_diff(
                            &mut rendered_cells,
                            entries,
                            tier,
                            heatmap_cell_px.get(),
                            heatmap_saturation.get(),
                            &activity_colors,
                        )
                    });
                    if diff.change_count() > 0 {
                        map.update_heatmap(&diff);
                    }
                } else if !rendered_cells.is_empty() {
                    let ids = rendered_cells
                        .keys()
                        .map(|index| index.id())
                        .collect::<Vec<_>>();
                    rendered_cells.clear();
                    map.update_heatmap(&heatmap::HeatmapDiff {
                        remove: ids,
                        ..Default::default()
                    });
                }
                // Also applies the track-line fade; the JS side remembers
                // the mode so track layers created later match.
                map.set_heatmap_mode(enabled);
            });
        }
    });

    let ready_label = tile_service_label.clone();

    view! {
        <section class="map-panel" aria-label="Activity map">
            <div class="map-toolbar">
                <span class="map-label">"Activity map"</span>
                <label class="map-heatmap-toggle" title="Show activity density by type as a cell heatmap">
                    <input
                        type="checkbox"
                        prop:checked=move || heatmap_enabled.get()
                        on:change=move |event| {
                            let checked = event
                                .target()
                                .and_then(|target| target.dyn_into::<web_sys::HtmlInputElement>().ok())
                                .is_some_and(|input| input.checked());
                            heatmap_enabled.set(checked);
                        }
                    />
                    <span>"Heatmap"</span>
                </label>
                <div class="map-heatmap-tuning" hidden=move || !heatmap_enabled.get()>
                    <label class="map-heatmap-tune" title="Target cell side length on screen, in pixels">
                        <span class="map-heatmap-tune-label">
                            "Cell " {move || format!("{:.0}", heatmap_cell_px.get())} "px"
                        </span>
                        <input
                            type="range"
                            min="8" max="64" step="4"
                            prop:value=move || heatmap_cell_px.get()
                            on:input=move |event| {
                                set_number_input(event, heatmap_cell_px);
                            }
                        />
                    </label>
                    <label class="map-heatmap-tune" title="Cell saturates at this multiple of its diagonal">
                        <span class="map-heatmap-tune-label">
                            "Heat " {move || format!("{:.1}x", heatmap_saturation.get())}
                        </span>
                        <input
                            type="range"
                            min="2" max="12" step="0.5"
                            prop:value=move || heatmap_saturation.get()
                            on:input=move |event| {
                                set_number_input(event, heatmap_saturation);
                            }
                        />
                    </label>
                </div>
                <span class="map-status" aria-live="polite">
                    <span class="status-dot" aria-hidden="true"></span>
                    <span data-map-status-text>
                        {move || match status.get() {
                            MapStatus::Starting => "Starting map".to_string(),
                            MapStatus::Loading => "Loading map".to_string(),
                            MapStatus::Ready => ready_label.clone(),
                            MapStatus::Unavailable(_) => "Map unavailable".to_string(),
                        }}
                    </span>
                </span>
            </div>
            <div class="map-stage">
                <div
                    node_ref=map_container
                    class="maplibre-canvas"
                    role="region"
                    aria-label="Interactive OpenStreetMap map"
                ></div>
                <div
                    class="map-placeholder"
                    aria-live="polite"
                    hidden=move || status.get() == MapStatus::Ready
                >
                    <span class="map-placeholder-icon" aria-hidden="true">"⌖"</span>
                    <p class="map-placeholder-title">
                        {move || match status.get() {
                            MapStatus::Starting => "Starting the map",
                            MapStatus::Loading => "Loading the map",
                            MapStatus::Ready => "",
                            MapStatus::Unavailable(_) => "The map could not load",
                        }}
                    </p>
                    <p class="map-placeholder-copy">
                        {move || match status.get() {
                            MapStatus::Starting => {
                                "The map will appear here as soon as it has loaded.".to_string()
                            }
                            MapStatus::Loading => {
                                format!("Connecting to the {tile_service_label} tile service…")
                            }
                            MapStatus::Ready => String::new(),
                            MapStatus::Unavailable(message) => message,
                        }}
                    </p>
                </div>
            </div>
        </section>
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
