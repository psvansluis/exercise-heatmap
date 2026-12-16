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

// Cell heatmap (PLAN.md section 8): one fill layer under the track lines.
const HEATMAP_SOURCE_ID = "exercise-heatmap-cells";
const HEATMAP_LAYER_ID = "exercise-heatmap-cells-fill";

// Below this zoom, track lines are illegible mush while the heatmap is on,
// so they fade out (fully hidden at TRACK_FADE_START_ZOOM, back by the end).
const TRACK_OPACITY = 0.75;
const TRACK_FADE_START_ZOOM = 11;
const TRACK_FADE_END_ZOOM = 12;

// Whether the cell heatmap is enabled. updateTracks reads this so track
// layers created while the heatmap is on already carry the low-zoom fade.
let heatmapMode = false;

function trackOpacityExpression(enabled) {
  return enabled
    ? [
        "interpolate",
        ["linear"],
        ["zoom"],
        TRACK_FADE_START_ZOOM,
        0,
        TRACK_FADE_END_ZOOM,
        TRACK_OPACITY,
      ]
    : TRACK_OPACITY;
}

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
        "line-opacity": trackOpacityExpression(heatmapMode),
      },
    });
    return;
  }
  source.updateData(diff);
}

function updateHeatmap(map, diff) {
  const source = map.getSource(HEATMAP_SOURCE_ID);
  if (!source) {
    // First render (or a recreated map): create the source and layer from
    // the diff's cells. Updates and removals cannot apply to a source that
    // does not exist yet, so their cells join the adds. The layer is
    // inserted below the track lines when those already exist; otherwise
    // updateTracks appends the track layer on top later.
    const added = (diff.add ?? []).concat(
      (diff.update ?? []).map((change) => change.newCell),
    );
    map.addSource(HEATMAP_SOURCE_ID, {
      type: "geojson",
      data: { type: "FeatureCollection", features: added },
    });
    map.addLayer(
      {
        id: HEATMAP_LAYER_ID,
        type: "fill",
        source: HEATMAP_SOURCE_ID,
        layout: { visibility: heatmapMode ? "visible" : "none" },
        paint: {
          "fill-color": ["get", "color"],
          "fill-opacity": ["get", "opacity"],
          "fill-antialias": false,
        },
      },
      map.getLayer(TRACKS_LAYER_ID) ? TRACKS_LAYER_ID : undefined,
    );
    attachHeatmapTooltip(map);
    return;
  }
  source.updateData(toMapLibreDiff(diff));
}

// Translates the Rust diff into MapLibre's GeoJSONSourceDiff shape. Update
// entries carry the full new cell, which MapLibre's `updateData` does not
// accept whole — it wants per-entry partial ops (newGeometry plus property
// operations) and silently skips anything else.
function toMapLibreDiff(diff) {
  return {
    remove: diff.remove ?? [],
    add: diff.add ?? [],
    update: (diff.update ?? []).map((change) => ({
      id: change.id,
      newGeometry: change.newCell.geometry,
      addOrUpdateProperties: Object.entries(change.newCell.properties).map(
        ([key, value]) => ({ key, value }),
      ),
    })),
  };
}

// Cell properties (colour, opacity, tooltip text) are precomputed in Rust;
// this only renders the hovered cell's tooltip string.
function attachHeatmapTooltip(map) {
  const tooltip = document.createElement("div");
  tooltip.className = "map-heatmap-tooltip";
  tooltip.hidden = true;
  map.getContainer().appendChild(tooltip);

  map.on("mousemove", HEATMAP_LAYER_ID, (event) => {
    const feature = event.features && event.features[0];
    const text = feature && feature.properties && feature.properties.tooltip;
    if (!text) {
      tooltip.hidden = true;
      return;
    }
    tooltip.textContent = text;
    tooltip.style.left = `${event.point.x + 14}px`;
    tooltip.style.top = `${event.point.y + 14}px`;
    tooltip.hidden = false;
  });
  map.on("mouseleave", HEATMAP_LAYER_ID, () => {
    tooltip.hidden = true;
  });
  map.on("remove", () => tooltip.remove());
}

// heatmap mode: cell visibility plus the low-zoom fade of the track lines.
function setHeatmapMode(map, enabled) {
  heatmapMode = enabled;
  const heatLayer = map.getLayer(HEATMAP_LAYER_ID);
  if (heatLayer) {
    map.setLayoutProperty(
      HEATMAP_LAYER_ID,
      "visibility",
      enabled ? "visible" : "none",
    );
  }
  const trackLayer = map.getLayer(TRACKS_LAYER_ID);
  if (trackLayer) {
    map.setPaintProperty(
      TRACKS_LAYER_ID,
      "line-opacity",
      trackOpacityExpression(enabled),
    );
  }
}

// The bridge's only JS→Rust channel: report the zoom level after every
// moveend. Rust quantizes it into tiers so rebinning stays rare.
function onViewportChange(map, callback) {
  map.on("moveend", () => callback(map.getZoom()));
}

function updateCenter(map, center) {
  map.setCenter(center);
}

globalThis.exerciseMapLibre = {
  createMap,
  mapLoaded,
  removeMap,
  updateTracks,
  updateHeatmap,
  setHeatmapMode,
  onViewportChange,
  updateCenter,
};
