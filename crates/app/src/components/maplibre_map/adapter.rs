use js_sys::{Function, Promise, Reflect};
use serde::{Deserialize, Serialize};
use serde_wasm_bindgen::Serializer;
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use wasm_bindgen_futures::JsFuture;

use super::geojson::{self, TrackDiff};
use super::heatmap::HeatmapDiff;
use super::options::MapOptions;
use crate::colors::ActivityColors;
use exercise_domain::{BoundingBox, Coordinate};

const ADAPTER_GLOBAL: &str = "exerciseMapLibre";

/// Why the adapter (public/maplibre.js) rejected a call. The adapter names
/// these on `error.reason`; this enum is the typed Rust view of them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum AdapterReason {
    /// The maplibre-gl module could not be fetched from the CDN.
    Module,
    /// The map could not be constructed in this browser.
    Init,
    /// A pending load was cancelled through `removeMap`.
    Removed,
    /// Anything else the adapter reports.
    Other,
}

impl AdapterReason {
    pub(crate) fn from_js(error: &JsValue) -> Self {
        let Ok(reason) = Reflect::get(error, &JsValue::from_str("reason")) else {
            return Self::Other;
        };

        match reason {
            reason if reason == JsValue::from_str("map-module") => Self::Module,
            reason if reason == JsValue::from_str("map-init") => Self::Init,
            reason if reason == JsValue::from_str("removed") => Self::Removed,
            _ => Self::Other,
        }
    }
}

/// A live map instance owned by the renderer.
#[derive(Clone)]
pub(crate) struct Map(JsValue);

/// What part of the world the map currently shows: the typed view of the
/// payload the bridge reports on every `moveend` (its only JS→Rust channel).
/// The natural unit for any "what is the user looking at" computation —
/// zoom-tier binning today, visited-street queries later.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Viewport {
    pub center: Coordinate,
    pub zoom: f64,
    pub bounds: BoundingBox,
}

impl Viewport {
    /// The viewport implied by the map's construction options, used until
    /// the first `moveend` reports. The bounds are unknown at that point and
    /// collapse to the center point; nothing reads them before the first
    /// report arrives.
    pub(crate) fn initial(center: Coordinate, zoom: f64) -> Self {
        Self {
            center,
            zoom,
            bounds: BoundingBox {
                southwest: center,
                northeast: center,
            },
        }
    }
}

impl Map {
    fn from_value(value: JsValue) -> Option<Self> {
        (!value.is_null() && !value.is_undefined()).then_some(Self(value))
    }

    /// Builds a map in `container`; resolves once the map object exists,
    /// before its tiles finish loading.
    pub(crate) async fn create<E: Into<JsValue>>(
        container: E,
        options: &MapOptions,
    ) -> Result<Self, AdapterReason> {
        // MapLibre's style validator needs plain objects, not ES Maps.
        let options = options
            .serialize(&Serializer::new().serialize_maps_as_objects(true))
            .map_err(|_| AdapterReason::Other)?;
        let value = await_api_2("createMap", &container.into(), &options)
            .await
            .map_err(|error| AdapterReason::from_js(&error))?;
        Self::from_value(value).ok_or(AdapterReason::Other)
    }

    /// Resolves once the map fires "load"; rejects with `Removed` when
    /// `remove` settles the wait first.
    pub(crate) async fn loaded(&self) -> Result<JsValue, AdapterReason> {
        await_api_1("mapLoaded", &self.0)
            .await
            .map_err(|error| AdapterReason::from_js(&error))
    }

    /// Sends a track-source change to the JS adapter, which applies it
    /// incrementally or creates the source and layer on first use.
    pub(crate) fn update_tracks(&self, diff: &TrackDiff, colors: &ActivityColors) {
        if let Ok(api) = maplibre_api()
            && let Ok(update_tracks) = api_function(&api, "updateTracks")
            && let Ok(js_data) = serde_wasm_bindgen::to_value(diff)
            // MapLibre needs plain objects; a map would serialize as a JS Map.
            && let Ok(js_colors) = colors
                .serialize(&Serializer::new().serialize_maps_as_objects(true))
        {
            let _ = update_tracks.call3(&api, &self.0, &js_data, &js_colors)
                .inspect_err(|error| log_rejected_diff("track", error));
        }
    }

    /// Sends a heatmap-cell change to the JS adapter, which applies it
    /// incrementally or creates the source and layer on first use.
    pub(crate) fn update_heatmap(&self, diff: &HeatmapDiff) {
        if let Ok(api) = maplibre_api()
            && let Ok(update_heatmap) = api_function(&api, "updateHeatmap")
            && let Ok(js_data) = serde_wasm_bindgen::to_value(diff)
        {
            let _ = update_heatmap.call2(&api, &self.0, &js_data)
                .inspect_err(|error| log_rejected_diff("heatmap", error));
        }
    }

    /// Enables or disables the heatmap mode: cell visibility plus the
    /// low-zoom fade of the track lines. The JS side also remembers the mode
    /// so track layers created later carry the right opacity.
    pub(crate) fn set_heatmap_mode(&self, enabled: bool) {
        if let Ok(api) = maplibre_api()
            && let Ok(set_heatmap_mode) = api_function(&api, "setHeatmapMode")
        {
            let _ = set_heatmap_mode.call2(&api, &self.0, &JsValue::from_bool(enabled));
        }
    }

    /// Registers a viewport callback with the JS adapter: the bridge's only
    /// JS→Rust channel, reporting center, zoom, and bounds after every
    /// `moveend`. The payload crosses as a `JsValue`; `lifecycle` owns its
    /// deserialization into [`Viewport`]. `callback` must be kept alive by
    /// the caller for as long as the map lives.
    pub(crate) fn on_viewport_change(&self, callback: &Closure<dyn FnMut(JsValue)>) {
        if let Ok(api) = maplibre_api()
            && let Ok(on_viewport_change) = api_function(&api, "onViewportChange")
        {
            let _ = on_viewport_change.call2(&api, &self.0, callback.as_ref());
        }
    }

    pub(crate) fn update_center(&self, center: Coordinate) {
        if let Ok(api) = maplibre_api()
            && let Ok(update_center) = api_function(&api, "updateCenter")
        {
            let _ = update_center.call2(
                &api,
                &self.0,
                &serde_wasm_bindgen::to_value(&geojson::lng_lat(center)).unwrap(),
            );
        }
    }

    /// Asks the renderer to destroy the instance and settle any pending
    /// load wait.
    pub(crate) fn remove(&self) {
        if let Ok(api) = maplibre_api()
            && let Ok(remove) = api_function(&api, "removeMap")
        {
            let _ = remove.call1(&api, &self.0);
        }
    }
}

fn maplibre_api() -> Result<JsValue, JsValue> {
    Reflect::get(&js_sys::global(), &JsValue::from_str(ADAPTER_GLOBAL))
}

/// Logs a diff the renderer rejected (e.g. the adapter's `invalid-diff`
/// validation) instead of discarding it: a silently-dropped diff would leave
/// the map stale with no trace. The JS side tags the rejection reason on
/// `error.reason` and puts the offending entry in the message.
fn log_rejected_diff(source: &str, error: &JsValue) {
    let message = Reflect::get(error, &JsValue::from_str("message"))
        .ok()
        .and_then(|message| message.as_string())
        .unwrap_or_else(|| format!("{error:?}"));
    log::error!("{source} diff rejected by the renderer: {message}");
}

fn api_function(api: &JsValue, name: &str) -> Result<Function, JsValue> {
    Reflect::get(api, &JsValue::from_str(name))?.dyn_into::<Function>()
}

/// Calls adapter API `name` with one argument, wraps the returned promise,
/// and awaits it.
async fn await_api_1(name: &str, arg: &JsValue) -> Result<JsValue, JsValue> {
    api_promise_1(name, arg)?.await
}

/// Calls adapter API `name` with two arguments, wraps the returned promise,
/// and awaits it.
async fn await_api_2(name: &str, first: &JsValue, second: &JsValue) -> Result<JsValue, JsValue> {
    api_promise_2(name, first, second)?.await
}

fn api_promise_1(name: &str, arg: &JsValue) -> Result<JsFuture, JsValue> {
    let api = maplibre_api()?;
    let function = api_function(&api, name)?;
    Ok(JsFuture::from(Promise::resolve(
        &function.call1(&api, arg)?,
    )))
}

fn api_promise_2(name: &str, first: &JsValue, second: &JsValue) -> Result<JsFuture, JsValue> {
    let api = maplibre_api()?;
    let function = api_function(&api, name)?;
    Ok(JsFuture::from(Promise::resolve(
        &function.call2(&api, first, second)?,
    )))
}

/// One-shot timeout future backing the load watchdog. Uses `setTimeout` from
/// the global object so no extra timer crate is needed.
pub(crate) fn timeout_future(ms: u32) -> JsFuture {
    JsFuture::from(Promise::new(&mut |resolve, _reject| {
        let set_timeout = Reflect::get(&js_sys::global(), &JsValue::from_str("setTimeout"))
            .ok()
            .and_then(|f| f.dyn_into::<Function>().ok());
        if let Some(set_timeout) = set_timeout {
            let fire = Closure::once_into_js(move || {
                let _ = resolve.call0(&JsValue::NULL);
            });
            let _ = set_timeout.call2(&js_sys::global(), &fire, &ms.into());
        }
    }))
}

#[cfg(test)]
mod tests {
    use super::{AdapterReason, Viewport};
    use exercise_domain::Coordinate;
    use wasm_bindgen::JsValue;
    use wasm_bindgen_test::*;

    /// The serde shape `Viewport` deserializes from must match what
    /// `onViewportChange` builds in maplibre.js, field for field.
    #[test]
    fn viewport_deserializes_from_the_bridge_payload() {
        let payload = serde_json::json!({
            "center": { "longitude": 4.9, "latitude": 52.37 },
            "zoom": 11.4,
            "bounds": {
                "southwest": { "longitude": 4.8, "latitude": 52.3 },
                "northeast": { "longitude": 5.0, "latitude": 52.45 },
            },
        });
        let viewport: Viewport = serde_json::from_value(payload).unwrap();
        assert_eq!(viewport.zoom, 11.4);
        assert_eq!(viewport.center, Coordinate::new(4.9, 52.37));
        assert_eq!(viewport.bounds.southwest, Coordinate::new(4.8, 52.3));
        assert_eq!(viewport.bounds.northeast, Coordinate::new(5.0, 52.45));
    }

    #[wasm_bindgen_test]
    fn adapter_reasons_map_from_js_values() {
        let with_reason = |reason: &str| {
            let error = js_sys::Error::new(reason);
            js_sys::Reflect::set(&error, &"reason".into(), &reason.into()).unwrap();
            error.into()
        };
        assert_eq!(
            AdapterReason::from_js(&with_reason("map-module")),
            AdapterReason::Module
        );
        assert_eq!(
            AdapterReason::from_js(&with_reason("map-init")),
            AdapterReason::Init
        );
        assert_eq!(
            AdapterReason::from_js(&with_reason("removed")),
            AdapterReason::Removed
        );
        assert_eq!(
            AdapterReason::from_js(&with_reason("who-knows")),
            AdapterReason::Other
        );
        let no_reason: JsValue = js_sys::Error::new("no reason").into();
        assert_eq!(AdapterReason::from_js(&no_reason), AdapterReason::Other);
    }
}
