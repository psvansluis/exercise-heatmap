// @ts-check
//
// Thin renderer adapter for MapLibre. All lifecycle, state, and messaging
// lives in Rust (crates/app/src/components/maplibre_map.rs); this file only
// knows how to construct and destroy a map instance.
//
// The bridge types below are checked with `tsc --checkJs` in CI (the file
// still ships as plain JavaScript). Types come from the maplibre-gl package,
// a development-time dependency only: the runtime module is dynamically
// imported from the CDN at the version pinned in `maplibreModuleUrl`, so
// keep the two versions in sync.

const maplibreModuleUrl =
  "https://unpkg.com/maplibre-gl@6.18.0/dist/maplibre-gl.mjs";

/**
 * A MapLibre map instance.
 *
 * @typedef {import("maplibre-gl").Map} MapInstance
 */

/**
 * A track-source diff entry from Rust: the feature id plus the full
 * replacement track feature.
 *
 * @typedef {{ id: string, newFeature: import("geojson").Feature }} RustTrackDiffUpdate
 */

/**
 * A heatmap-source diff entry from Rust: the feature id plus the full
 * replacement cell.
 *
 * @typedef {{ id: string, newCell: import("geojson").Feature }} RustHeatmapDiffUpdate
 */

/**
 * A track-source diff as serialized by Rust.
 *
 * @typedef {{
 *   add?: import("geojson").Feature[],
 *   update?: RustTrackDiffUpdate[],
 *   remove?: string[],
 * }} RustTrackDiff
 */

/**
 * A heatmap-source diff as serialized by Rust.
 *
 * @typedef {{
 *   add?: import("geojson").Feature[],
 *   update?: RustHeatmapDiffUpdate[],
 *   remove?: string[],
 * }} RustHeatmapDiff
 */

/**
 * The diff shape MapLibre's `GeoJSONSource.updateData` accepts. Note that
 * update entries missing `id`, `newGeometry`, or `addOrUpdateProperties`
 * are *silently skipped* by MapLibre — see `validateUpdateEntries`.
 *
 * @typedef {import("maplibre-gl").GeoJSONSourceDiff} MapLibreSourceDiff
 */

/**
 * The palette payload from Rust: per-activity-type colours plus a fallback.
 *
 * @typedef {{ colors: Record<string, string>, default: string }} ActivityColorsPayload
 */

/**
 * Structural minimum shared by every Rust source diff. The per-source
 * typedefs (`RustTrackDiff`, `RustHeatmapDiff`) bind which whole-feature key
 * their update entries carry; this envelope just lets one applier handle
 * them all.
 *
 * @typedef {{
 *   add?: import("geojson").Feature[],
 *   update?: {
 *     id: string,
 *     newFeature?: import("geojson").Feature,
 *     newCell?: import("geojson").Feature,
 *   }[],
 *   remove?: string[],
 * }} RustSourceDiff
 */

/**
 * Everything the generic diff applier needs to know about one GeoJSON
 * overlay (a source plus its styled layer). Adding an overlay — e.g.
 * unwalked streets — means one descriptor plus a Rust diff typedef and its
 * translator; the applier below is shared.
 *
 * wholeFeatureKey names the property of an update entry that carries the
 * whole replacement feature, for folding updates into the adds on first
 * render. beforeLayer names where to insert the layer (omit to append on
 * top); onLayerCreated runs side effects once the layer exists, e.g.
 * attaching interactions.
 *
 * @template {RustSourceDiff} D
 * @typedef {{
 *   sourceId: string,
 *   layerId: string,
 *   wholeFeatureKey: "newFeature" | "newCell",
 *   translate: (diff: D) => MapLibreSourceDiff,
 *   createLayer: (map: MapInstance) => import("maplibre-gl").AddLayerObject,
 *   beforeLayer?: (map: MapInstance) => string | undefined,
 *   onLayerCreated?: (map: MapInstance) => void,
 * }} Overlay
 */

/**
 * Structural minimum every update entry must satisfy, whichever side
 * produced it. Lets one validator check both Rust-shaped and
 * MapLibre-shaped diffs.
 *
 * @typedef {{
 *   id?: unknown,
 *   newGeometry?: unknown,
 *   addOrUpdateProperties?: unknown,
 * }} UpdateEntryLike
 */

// Map instance -> reject function of the outstanding mapLoaded() promise.
// removeMap() settles these so a Rust-side timeout can break the load wait.
/** @type {WeakMap<object, (reason: Error) => void>} */
const loadWaiters = new WeakMap();

/**
 * Errors from this adapter carry a `reason` tag that the Rust side reads
 * (AdapterReason::from_js) to classify the failure — a property `Error`
 * does not declare, hence the widened type.
 *
 * @typedef {Error & { reason: string }} AdapterError
 */

/**
 * @param {string} reason - stable tag the Rust side classifies
 *   (AdapterReason); unknown tags classify as `Other`.
 * @param {string} [detail] - full error message; defaults to the reason.
 * @returns {AdapterError}
 */
function mapError(reason, detail) {
  const error = /** @type {AdapterError} */ (
    new Error(`maplibre adapter failure: ${detail ?? reason}`)
  );
  error.reason = reason;
  return error;
}

/**
 * @param {HTMLElement} container
 * @param {import("maplibre-gl").MapOptions} options
 * @returns {Promise<MapInstance>}
 */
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

/**
 * Resolves on the map's "load" event; rejects if removeMap() is called first.
 *
 * @param {MapInstance} map
 * @returns {Promise<void>}
 */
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

/**
 * @param {MapInstance} map
 */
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

/**
 * MapLibre's style setters demand its expression type, which maplibre-gl
 * does not re-export; it comes from @maplibre/maplibre-gl-style-spec, the
 * style-spec package maplibre-gl itself is built on (kept as an explicit
 * dev dependency, version-matched to maplibre-gl).
 *
 * @typedef {import("@maplibre/maplibre-gl-style-spec").ExpressionSpecification} StyleExpression
 */

/**
 * @param {boolean} enabled
 * @returns {number | StyleExpression}
 */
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

/**
 * @param {ActivityColorsPayload} colors
 * @returns {StyleExpression}
 */
function trackColorExpression(colors) {
  const cases = Object.entries(colors.colors).flat();
  // The type→colour branch pairs alternate, coming from runtime data, so no
  // static tuple type can witness the match shape; the cast asserts it, and
  // MapLibre re-checks the whole expression at style parse time.
  return /** @type {StyleExpression} */ (
    /** @type {unknown} */ ([
      "match",
      ["get", "activityType"],
      ...cases,
      colors.default,
    ])
  );
}

/**
 * MapLibre's `updateData` silently skips update entries that do not match
 * its contract, so every payload crossing the bridge is checked here:
 * shape drift between Rust and this file must fail loudly, not drop cells
 * or tracks without a trace.
 *
 * @param {{ update?: UpdateEntryLike[] }} diff
 * @param {string} label - which path produced the diff, for the error text
 */
function validateUpdateEntries(diff, label) {
  for (const change of diff.update ?? []) {
    if (
      typeof change.id !== "string" ||
      change.newGeometry == null ||
      !Array.isArray(change.addOrUpdateProperties)
    ) {
      throw mapError(
        "invalid-diff",
        `${label}: update entry ${JSON.stringify(change)} does not match ` +
          "MapLibre's updateData contract " +
          "(id, newGeometry, addOrUpdateProperties)",
      );
    }
  }
}

/**
 * Applies one Rust diff to its GeoJSON overlay. On first use (or a
 * recreated map) creates the source and layer — updates and removals
 * cannot apply to a source that does not exist yet, so their features join
 * the adds. Afterwards the translated diff goes to `updateData`.
 *
 * @template {RustSourceDiff} D
 * @param {MapInstance} map
 * @param {Overlay<D>} overlay
 * @param {D} diff
 */
function applyDiff(map, overlay, diff) {
  const source = map.getSource(overlay.sourceId);
  if (!source) {
    const added = (diff.add ?? []).concat(
      (diff.update ?? []).map((change) => {
        const feature = change[overlay.wholeFeatureKey];
        if (feature == null) {
          throw mapError(
            "invalid-diff",
            `${overlay.layerId}: update entry ${JSON.stringify(change)} ` +
              `carries no "${overlay.wholeFeatureKey}"`,
          );
        }
        return feature;
      }),
    );
    map.addSource(overlay.sourceId, {
      type: "geojson",
      data: { type: "FeatureCollection", features: added },
    });
    map.addLayer(overlay.createLayer(map), overlay.beforeLayer?.(map));
    overlay.onLayerCreated?.(map);
    return;
  }
  /** @type {import("maplibre-gl").GeoJSONSource} */ (source).updateData(
    overlay.translate(diff),
  );
}

/**
 * @param {MapInstance} map
 * @param {RustTrackDiff} diff
 * @param {ActivityColorsPayload} colors
 */
function updateTracks(map, diff, colors) {
  applyDiff(
    map,
    {
      sourceId: TRACKS_SOURCE_ID,
      layerId: TRACKS_LAYER_ID,
      wholeFeatureKey: "newFeature",
      translate: toMapLibreTrackDiff,
      createLayer: () => ({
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
      }),
    },
    diff,
  );
}

/**
 * @param {MapInstance} map
 * @param {RustHeatmapDiff} diff
 */
function updateHeatmap(map, diff) {
  applyDiff(
    map,
    {
      sourceId: HEATMAP_SOURCE_ID,
      layerId: HEATMAP_LAYER_ID,
      wholeFeatureKey: "newCell",
      translate: toMapLibreHeatmapDiff,
      createLayer: () => ({
        id: HEATMAP_LAYER_ID,
        type: "fill",
        source: HEATMAP_SOURCE_ID,
        layout: { visibility: heatmapMode ? "visible" : "none" },
        paint: {
          "fill-color": ["get", "color"],
          "fill-opacity": ["get", "opacity"],
          "fill-antialias": false,
        },
      }),
      // The heatmap fills sit under the track lines when those already exist;
      // otherwise updateTracks appends the track layer on top later.
      beforeLayer: (map) =>
        map.getLayer(TRACKS_LAYER_ID) ? TRACKS_LAYER_ID : undefined,
      onLayerCreated: attachHeatmapTooltip,
    },
    diff,
  );
}

/**
 * One MapLibre update entry from a whole replacement feature: the partial-op
 * shape (`newGeometry` plus property operations) that `updateData` accepts —
 * it does not take whole features. Callers add the entry's `id`.
 *
 * @param {import("geojson").Feature} feature
 * @returns {Omit<import("maplibre-gl").GeoJSONFeatureDiff, "id">}
 */
function featureToDiffEntry(feature) {
  // `?? undefined` turns GeoJSON's `geometry: null` — and, if the Rust
  // payload drifts from its typedef, a missing feature — into a missing
  // entry, which validateUpdateEntries then rejects loudly with the entry.
  return {
    newGeometry: feature?.geometry ?? undefined,
    addOrUpdateProperties: Object.entries(feature?.properties ?? {}).map(
      ([key, value]) => ({ key, value }),
    ),
  };
}

/**
 * Translates the track diff into MapLibre's GeoJSONSourceDiff shape. Rust
 * update entries carry the whole new feature; MapLibre wants per-entry
 * partial ops and silently skips anything else.
 *
 * @param {RustTrackDiff} diff
 * @returns {MapLibreSourceDiff}
 */
function toMapLibreTrackDiff(diff) {
  const translated = {
    remove: diff.remove ?? [],
    add: diff.add ?? [],
    update: (diff.update ?? []).map((change) => ({
      id: change.id,
      ...featureToDiffEntry(change.newFeature),
    })),
  };
  validateUpdateEntries(translated, "track diff");
  return translated;
}

/**
 * Translates the heatmap diff into MapLibre's GeoJSONSourceDiff shape.
 * Rust update entries carry the whole new cell; MapLibre wants per-entry
 * partial ops and silently skips anything else.
 *
 * @param {RustHeatmapDiff} diff
 * @returns {MapLibreSourceDiff}
 */
function toMapLibreHeatmapDiff(diff) {
  const translated = {
    remove: diff.remove ?? [],
    add: diff.add ?? [],
    update: (diff.update ?? []).map((change) => ({
      id: change.id,
      ...featureToDiffEntry(change.newCell),
    })),
  };
  validateUpdateEntries(translated, "heatmap diff");
  return translated;
}

/**
 * Cell properties (colour, opacity, tooltip text) are precomputed in Rust;
 * this only renders the hovered cell's tooltip string.
 *
 * @param {MapInstance} map
 */
function attachHeatmapTooltip(map) {
  const tooltip = document.createElement("div");
  tooltip.className = "map-heatmap-tooltip";
  tooltip.hidden = true;
  map.getContainer().appendChild(tooltip);

  /** @param {import("maplibre-gl").MapLayerMouseEvent} event */
  const onMouseMove = (event) => {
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
  };
  map.on("mousemove", HEATMAP_LAYER_ID, onMouseMove);
  map.on("mouseleave", HEATMAP_LAYER_ID, () => {
    tooltip.hidden = true;
  });
  map.on("remove", () => tooltip.remove());
}

/**
 * heatmap mode: cell visibility plus the low-zoom fade of the track lines.
 *
 * @param {MapInstance} map
 * @param {boolean} enabled
 */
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

/**
 * The viewport the bridge reports to Rust after every `moveend` — the
 * shapes match the serde field names of `adapter::Viewport` (center and
 * bounds as plain longitude/latitude objects).
 *
 * @typedef {{
 *   center: { longitude: number, latitude: number },
 *   zoom: number,
 *   bounds: {
 *     southwest: { longitude: number, latitude: number },
 *     northeast: { longitude: number, latitude: number },
 *   },
 * }} Viewport
 */

/**
 * The bridge's only JS→Rust channel: report the viewport (center, zoom,
 * bounds) after every moveend, so Rust can react to what the user is
 * looking at without further round-trips.
 *
 * @param {MapInstance} map
 * @param {(viewport: Viewport) => void} callback
 */
function onViewportChange(map, callback) {
  map.on("moveend", () => {
    const center = map.getCenter();
    const bounds = map.getBounds();
    callback({
      center: { longitude: center.lng, latitude: center.lat },
      zoom: map.getZoom(),
      bounds: {
        southwest: {
          longitude: bounds.getWest(),
          latitude: bounds.getSouth(),
        },
        northeast: {
          longitude: bounds.getEast(),
          latitude: bounds.getNorth(),
        },
      },
    });
  });
}

/**
 * @param {MapInstance} map
 * @param {import("maplibre-gl").LngLatLike} center
 */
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
