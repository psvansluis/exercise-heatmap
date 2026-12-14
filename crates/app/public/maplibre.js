// Thin renderer adapter for MapLibre. All lifecycle, state, and messaging
// lives in Rust (crates/app/src/components/maplibre_map.rs); this file only
// knows how to construct and destroy a map instance.
const maplibreModuleUrl =
  "https://unpkg.com/maplibre-gl@6.18.0/dist/maplibre-gl.mjs";

// Map instance -> reject function of the outstanding mapLoaded() promise.
// removeMap() settles these so a Rust-side timeout can break the load wait.
const loadWaiters = new WeakMap();

function mapError(reason) {
  const error = new Error(`maplibre adapter failure: ${reason}`);
  error.reason = reason;
  return error;
}

// options is a plain object produced in Rust (center, zoom, style, ...).
async function createMap(container, options) {
  let maplibregl;
  try {
    maplibregl = await import(maplibreModuleUrl);
  } catch {
    throw mapError("map-module");
  }

  try {
    const map = new maplibregl.Map({ ...options, container });
    map.addControl(
      new maplibregl.NavigationControl({ showCompass: false }),
      "top-right",
    );
    map.addControl(new maplibregl.FullscreenControl(), "top-right");
    return map;
  } catch {
    throw mapError("map-init");
  }
}

// Resolves on the map's "load" event; rejects if removeMap() is called first.
function mapLoaded(map) {
  return new Promise((resolve, reject) => {
    if (map.loaded()) {
      resolve();
      return;
    }
    loadWaiters.set(map, reject);
    map.once("load", () => {
      if (loadWaiters.get(map) === reject) loadWaiters.delete(map);
      resolve();
    });
  });
}

function removeMap(map) {
  const reject = loadWaiters.get(map);
  if (reject !== undefined) {
    loadWaiters.delete(map);
    reject(mapError("removed"));
  }
  map.remove();
}

const TRACKS_SOURCE_ID = "exercise-tracks";
const TRACKS_LAYER_ID = "exercise-tracks-line";

// colors is a plain object produced in Rust:
// { colors: { "<activityType>": "#rrggbb", ... }, default: "#rrggbb" }.
function trackColorExpression(colors) {
  const cases = Object.entries(colors.colors).flat();
  return ["match", ["get", "activityType"], ...cases, colors.default];
}

function updateTracks(map, diff, colors) {
  const source = map.getSource(TRACKS_SOURCE_ID);
  if (!source) {
    // First render (or a recreated map): create the source and layer from
    // the diff's features. Updates and removals cannot apply to a source
    // that does not exist yet, so their features join the adds.
    const added = (diff.add ?? []).concat(
      (diff.update ?? []).map((change) => change.newFeature),
    );
    map.addSource(TRACKS_SOURCE_ID, {
      type: "geojson",
      data: { type: "FeatureCollection", features: added },
    });
    map.addLayer({
      id: TRACKS_LAYER_ID,
      type: "line",
      source: TRACKS_SOURCE_ID,
      layout: {
        "line-cap": "round",
        "line-join": "round",
      },
      paint: {
        "line-color": trackColorExpression(colors),
        "line-width": 3.5,
        "line-opacity": 0.75,
      },
    });
    return;
  }
  source.updateData(diff);
}

function updateCenter(map, center) {
  map.setCenter(center);
}

globalThis.exerciseMapLibre = {
  createMap,
  mapLoaded,
  removeMap,
  updateTracks,
  updateCenter,
};
