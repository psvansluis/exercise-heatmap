---
name: Exercise Explorer
description: A private, browser-only tool for exploring your exercise history on a map with a military field-office aesthetic
colors:
  olive-drab: "#4a5536"
  olive-deep: "#3b4429"
  olive-muted: "#6b7258"
  army-brown: "#6b5340"
  army-brown-deep: "#554230"
  khaki: "#c4a870"
  signal-orange: "#d4682a"
  signal-orange-deep: "#b85620"
  parchment: "#f0ead8"
  cream-white: "#faf5eb"
  ink-blue-black: "#1a1e2e"
  field-ground: "#e8e0d4"
  divider-tan: "#c8b898"
  divider-light: "#d8ceb8"
  header-tint: "#ece4d4"
  rail-tan: "#d8ceb4"
  map-run: "#e0523c"
  map-ride: "#2564eb"
  map-walk: "#0d9489"
  map-swim: "#0284c7"
  map-default: "#7c3aed"
typography:
  display:
    fontFamily: "'Special Elite', 'Courier New', monospace"
    fontSize: "clamp(2.6rem, 7vw, 5.4rem)"
    fontWeight: 400
    lineHeight: 1.05
    letterSpacing: "-0.02em"
  headline:
    fontFamily: "'Special Elite', 'Courier New', monospace"
    fontSize: "clamp(1.4rem, 3vw, 1.9rem)"
    fontWeight: 400
    lineHeight: 1.2
    letterSpacing: "0em"
  body:
    fontFamily: "Inter, ui-sans-serif, system-ui, sans-serif"
    fontSize: "clamp(1rem, 2vw, 1.18rem)"
    fontWeight: 400
    lineHeight: 1.7
  table:
    fontFamily: "Inter, ui-sans-serif, system-ui, sans-serif"
    fontSize: "0.85rem"
    fontWeight: 400
    lineHeight: 1.4
  table-header:
    fontFamily: "'Special Elite', 'Courier New', monospace"
    fontSize: "0.74rem"
    fontWeight: 400
    letterSpacing: "0.03em"
rounded:
  sm: "8px"
  md: "10px"
  lg: "14px"
spacing:
  xs: "8px"
  sm: "14px"
  md: "22px"
  lg: "28px"
  xl: "44px"
components:
  button-primary:
    backgroundColor: "{colors.olive-drab}"
    textColor: "{colors.cream-white}"
    rounded: "{rounded.sm}"
    padding: "0 20px"
    height: "46px"
  button-primary-hover:
    backgroundColor: "{colors.signal-orange}"
    textColor: "{colors.cream-white}"
  card-panel:
    backgroundColor: "{colors.parchment}"
    rounded: "{rounded.lg}"
    padding: "clamp(20px, 3vw, 30px)"
  table-container:
    backgroundColor: "{colors.parchment}"
    rounded: "{rounded.md}"
  table-header:
    backgroundColor: "{colors.header-tint}"
    textColor: "{colors.army-brown}"
  range-slider-thumb:
    backgroundColor: "{colors.cream-white}"
    rounded: "50%"
    size: "14px"
---

# Exercise Explorer — Design and Implementation Plan

**Status:** Architecture baseline for MVP planning & Visual Design System
**Scope:** Static, client-side application for importing and exploring personal exercise history
**Repository input inspected:** `assets/export_177699303.zip` (contains GPX, FIT, and `.fit.gz` activity files)

---

# Part I: Visual Design System ("The Field Operations Desk")

## Overview

**Creative North Star: "The Field Operations Desk"**

Exercise Explorer adopts the focused, rugged atmosphere of an analog military field office or dispatch desk. Structural furniture and panels are rendered in earthy shades of olive drab and weathered army brown. Surface cards recall creamy, aged index cards lifted from a dusty metal filing cabinet. Typography juxtaposes an ink-saturated, mechanical typewriter display face (`Special Elite`) with clean, utilitarian sans-serif for high-density tabular and telemetry records. High-contrast actions and active states strike through in vibrant signal orange.

The personality balances utilitarian discipline with tactile nostalgia: slightly rounded corners (8–14px) that feel like stamped sheet metal or trimmed card stock, paper-ground warmth (`#e8e0d4`), ink-blue darks (`#1a1e2e`), and creamy highlights (`#faf5eb`).

**Key Characteristics:**

- Earthy olive drab (`#4a5536`) and warm brown (`#6b5340`) form structural furniture
- Signal orange (`#d4682a`) commands attention on hover, selection, and active states
- Creamy parchment card backgrounds (`#f0ead8`) invoke index cards from a field cabinet
- Ink-blue-black (`#1a1e2e`) on light grounds; creamy white (`#faf5eb`) on dark buttons
- Ink-smudged typewriter monospace (`Special Elite`) for headings and operational labels

## Colors

An earthbound military palette: olive drab and canvas earth punctuated by tactical signal orange.

### Primary

- **Olive Drab** (#4a5536): The standard uniform tone. Primary buttons at rest, slider fills, and core controls.
- **Olive Deep** (#3b4429): Deeper shade for active pressed states and shadows.
- **Signal Orange** (#d4682a): The tactical high-contrast accent. Used on hover states, keyboard focus indicators, and text selection.

### Secondary

- **Army Brown** (#6b5340): Table headers, filter value readout, status accents.
- **Khaki** (#c4a870): Warm tan highlights, scrollbar tracks, and border accents.

### Neutral

- **Ink Blue-Black** (#1a1e2e): Primary typography on light surfaces. Deep ink with a cold, blue undertone.
- **Cream White** (#faf5eb): Light text and iconography against dark elements.
- **Parchment** (#f0ead8): Index card backgrounds for panels, cards, and modal sheets.
- **Field Ground** (#e8e0d4): The master canvas ground. Warm, dusty canvas tan.
- **Divider Tan** (#c8b898): 1px structural borders defining panel perimeters.
- **Divider Light** (#d8ceb8): Subtle interior row borders.
- **Header Tint** (#ece4d4): Sticky table header surface.
- **Rail Tan** (#d8ceb4): Track rail and map stage background.

### Map Activity Colors

- **Run** (#e0523c): Signal red-orange.
- **Ride** (#2564eb): Tactical blue.
- **Walk** (#0d9489): Recon teal.
- **Swim** (#0284c7): Hydrology blue.
- **Default** (#7c3aed): Field violet.

### Named Rules

- **The Signal Orange Rule.** Signal Orange is exclusively an active/interactive state color (hover, focus, selection). It never appears as a resting background or static decoration.
- **The Ink & Cream Rule.** Dark text on light backgrounds is always tinted blue-black (`#1a1e2e`). Light text on dark surfaces is always creamy off-white (`#faf5eb`), never stark digital `#ffffff`.

## Typography

- **Display Font:** Special Elite (with Courier New, monospace fallback)
- **Body Font:** Inter (with ui-sans-serif, system-ui fallback)

**Character:** Mechanical typewriter strikes meet clear field manual typesetting. Headings look typed through a well-inked ribbon with analog bleed and slight mechanical irregularities. Data tables and descriptive copy remain crisp and legible in Inter.

### Hierarchy

- **Display** (Special Elite, clamp(2.6rem, 7vw, 5.4rem), line-height 1.05, tracking -0.02em): Hero page title.
- **Headline** (Special Elite, clamp(1.4rem, 3vw, 1.9rem), line-height 1.2): Section panel titles ("Import activity files", "Filters").
- **Table Header / Operational Label** (Special Elite, 0.74rem, tracking 0.03em): Column headers and technical status labels.
- **Body** (Inter, 400, clamp(1rem, 2vw, 1.18rem), line-height 1.7): Narrative instructions and explanatory text.
- **Table Data** (Inter, 400, 0.85rem, line-height 1.4): Compact tabular entries.

## Layout

Vertical stack on a centered page column constrained to `min(1120px, calc(100% - 48px))`. Cards and panels follow an orderly field-log rhythm: 44px hero clearance, 28px panel separations, 18–28px interior grid gaps.

On mobile viewports (≤600px), margins tighten to 14px horizontal gutter, form buttons expand to full width, and map stage maintains 360px minimum height.

## Elevation & Depth

Subtle ambient shadowing with warm olive-ground undertones (`rgba(58, 62, 50, ...)`). Depth implies stacked heavy card stock rather than digital floating sheets.

### Shadow Vocabulary

- **Card ambient** (`0 18px 50px rgba(58, 62, 50, 0.08)`): Import and filter panels.
- **Map panel** (`0 24px 70px rgba(58, 62, 50, 0.12), 0 2px 8px rgba(58, 62, 50, 0.05)`): Deepest two-stage elevation.
- **Dropdown / Menu** (`0 8px 24px rgba(58, 62, 50, 0.12)`): Floating options lists.

## Shapes

- **Panels & Cards:** 14px radius (`border-radius: 14px`). Softened rectangular index card feel.
- **Tables & Scroll Containers:** 10px radius.
- **Interactive Controls:** 8px radius. Buttons, dropdown triggers.
- **Circular Elements:** 50% radius for slider thumbs and status beacons.

## Components

### Buttons

- **Primary:** Olive Drab background (`#4a5536`), Cream White text (`#faf5eb`), 8px radius, 46px min-height.
- **Hover:** Rapidly shifts to Signal Orange (`#d4682a`) with smooth 0.15s transition.
- **Focus:** 2px solid Signal Orange outline with 2px offset.

### Filing Cards

- **Index Card Surface:** Parchment cream (`#f0ead8`), framed by a 1px Divider Tan stroke (`#c8b898`).

### Data Tables

- **Header:** Sticky top with Header Tint (`#ece4d4`), Army Brown typed labels (`Special Elite`).
- **Rows:** 12px 14px padding, separated by `#d8ceb8`. Hover row reveals subtle khaki tint (`rgba(196, 168, 112, 0.1)`).

### Range Sliders

- **Rail:** 4px height in Rail Tan (`#d8ceb4`).
- **Fill:** 4px height in Olive Drab (`#4a5536`).
- **Thumb:** 14px Cream White disc bound with 2px solid Ink Blue-Black stroke.

## Do's and Don'ts

### Do:

- **Do** use Signal Orange (#d4682a) as the high-visibility hover/active state on controls.
- **Do** ensure headings use `Special Elite` for that analog field typewriter presence.
- **Do** keep text on light parchment colored in deep blue-black (#1a1e2e).
- **Do** style browser chrome (selection highlight, scrollbar, focus ring) to match the earth-and-orange palette.

### Don't:

- **Don't** use pure stark white (#ffffff) or pure black (#000000) anywhere in the interface.
- **Don't** add decorative kickers/eyebrows above section headings.
- **Don't** use Signal Orange as a static resting background.

---

# Part II: Technical Architecture and Implementation Plan

## 1. Purpose and principles

Exercise Explorer helps a person explore past walks, runs, and other recorded exercise on a map, then progressively understand which streets and paths they have covered. It is a static website: importing, parsing, analysis, visualization, and persistence of personal activity data happen in the browser. There is no application backend or application database.

The application should support activity history worldwide and hundreds of activities. It should query detailed tracks according to the visible map range, instead of loading and drawing every track whenever the map opens. Long-term street exploration is a central feature, but it must be built on an explicit, measurable street-network coverage model rather than a visual heatmap alone.

### Decision labels used here

- **Confirmed** means the user explicitly selected or stated this in the design conversation.
- **Recommendation** means a concrete implementation direction proposed here, still open to revision.
- **Open question / spike** means implementation should wait for evidence or a product decision.

## 2. Confirmed product and architecture decisions

| Area                    | Status              | Decision                                                                                                           |
| ----------------------- | ------------------- | ------------------------------------------------------------------------------------------------------------------ |
| Initial import          | Confirmed           | Import a full Strava data-export ZIP in the browser for MVP.                                                       |
| Later source            | Confirmed direction | Garmin Personal API may be considered after MVP; it is not an MVP dependency.                                      |
| Scale                   | Confirmed           | Plan for hundreds of historical activities.                                                                        |
| Geographic scope        | Confirmed           | Support activities everywhere.                                                                                     |
| Map loading             | Confirmed           | Load/query only activities that occurred in the current map range.                                                 |
| MVP activity fields     | Confirmed           | Coordinates, distance, duration, activity datetime, and activity type.                                             |
| Client-side boundary    | Confirmed           | No application backend; static hosting serves application files only. User activity data is not sent to that host. |
| Frontend                | Confirmed           | Leptos.                                                                                                            |
| Map choice              | Confirmed           | OpenStreetMap (OSM) data/ecosystem.                                                                                |
| Local persistence       | Confirmed           | IndexedDB.                                                                                                         |
| Backup                  | Confirmed           | User-controlled export.                                                                                            |
| Implementation sequence | Confirmed           | Deliver the feature groups in the phased order below.                                                              |

The conversation also selected Rust/WASM for the application’s business logic and named MapLibre GL JS as the proposed map renderer. It proposed GitHub Pages and Trunk as deployment/build choices. These are carried forward as **recommendations** in this document, rather than treating every implementation detail as a user-confirmed commitment.

## 3. Recommended system architecture

```text
Static host (GitHub Pages candidate)
  HTML/CSS + Leptos CSR + small JS map bridge + Rust/WASM
       |                     |                    |
       | local import        | IndexedDB          | map style/tile requests
       v                     v                    v
  Strava ZIP          browser-local data      configurable OSM-derived provider
                             |
                             +-- optional OSM street-network acquisition/cache
```

### Responsibilities

- **Leptos client-rendered UI (CSR):** import flow, filters, activity list/details, settings, status and errors. Keep application state and domain decisions in Rust.
- **Rust/WASM core:** archive/file classification where compatible, format parsing, normalization, validation, deduplication, bounding boxes, spatial filtering, street matching, and coverage statistics.
- **MapLibre GL JS (recommendation):** WebGL map display, gestures, map layers and hit testing. A narrow `wasm-bindgen` bridge exposes operations such as create map, set viewport, update routes, select feature, and dispose map. MapLibre owns rendering state; Rust owns activity and analysis state.
- **IndexedDB (confirmed):** persistent local records, tracks, derived indexes, street data cache, settings, and schema version. A thin Rust/JS adapter is acceptable if it makes browser transaction behavior clearer; keep storage behind an interface.
- **Static hosting (GitHub Pages candidate):** ships assets only. No server-rendered personal data, analytics payloads containing user data, or upload endpoint.
- **Map/street providers:** external services are separate from the application host. Their requests can reveal IP address and requested geographic area; see Privacy.

Use GeoJSON as the map interchange format, with coordinates ordered `[longitude, latitude]` as required by GeoJSON even though the domain model names latitude and longitude separately. Avoid sending full activity records to JavaScript when only geometry and a stable ID are needed.

### Suggested Rust workspace

Start with a small workspace; split crates only when boundaries provide testability or compilation value. Proposed layout:

```text
Cargo.toml                  # workspace and shared dependency versions
rust-toolchain.toml
Trunk.toml                  # candidate build configuration
crates/
  domain/                   # IDs, types, units, activity and track types
  import/                   # archive inspection, Strava manifest/CSV, GPX/FIT adapters
  geo/                      # bounds, geometry and matching
  storage/                  # IndexedDB abstraction, migrations, backup format
  app/                      # Leptos CSR UI, application state, worker orchestration
web/
  index.html
  map_bridge.js             # minimal MapLibre interop
  styles/
```

Avoid premature crate proliferation. The ZIP decoder and format libraries are candidate dependencies only. Rust crates worth evaluating include `serde`, `serde_json`, `wasm-bindgen`, `serde-wasm-bindgen`, `geo`, `rstar`, and `quick-xml`; IndexedDB wrappers and FIT decoders must be selected after a browser/WASM proof of concept. Use a Web Worker for long parsing/analysis tasks where supported and useful, with cancellation/progress messages so a large import does not freeze the UI.

## 4. Canonical data model

The internal schema is provider-independent. Import formats are adapters; they must not dictate persistent identity or map semantics.

```rust
struct Activity {
    id: ActivityId,                  // app-generated stable ID
    source: ActivitySource,          // StravaArchive, future provider, backup
    source_id: Option<String>,       // original provider ID when available
    name: Option<String>,
    activity_type: ActivityType,
    started_at: Option<DateTime<Utc>>,
    elapsed_duration_seconds: Option<f64>, // wall-clock interval, including pauses
    timer_duration_seconds: Option<f64>,   // active timer interval, excluding pauses
    distance_meters: Option<f64>,
    bounds: Option<BoundingBox>,
}

struct Track {
    activity_id: ActivityId,
    points: Vec<TrackPoint>,
}

struct TrackPoint {
    latitude: f64,
    longitude: f64,
    timestamp: Option<DateTime<Utc>>,
}
```

**Confirmed MVP fields** are coordinates, distance, duration, activity datetime and type. The name, source/source ID, bounding box, application ID, and optional per-point timestamp above are **implementation recommendations**: provenance and IDs support deduplication; bounds support viewport queries; timestamps should be preserved when present but are not required for MVP display. The user did not settle whether per-point timestamps are in scope, so do not make timestamp availability a condition of import.

Data rules:

- Store missing/unknown values as absent, never as zero.
- Validate finite coordinate values and legal latitude/longitude ranges; retain source data only if the product later chooses to offer raw-file preservation.
- Normalize timestamps to UTC while retaining enough information to present local time correctly.
- Keep track points in source order. Never infer a timestamp for a point from activity start time without marking it as derived.
- Store distance in metres and both elapsed and timer duration in seconds; elapsed time includes pauses, while timer time excludes pauses. Prefer valid FIT summary values and GPX point-time elapsed estimates when available, with CSV values as fallback. Format values at the UI boundary.
- Use an app-owned ID plus a deduplication key derived from provider ID where available. Fallback matching should combine stable metadata and track characteristics and must avoid silently merging similar activities.
- A track with no valid coordinates may still have useful activity metadata; record an import warning and retain or skip it according to an explicit policy.

## 5. Activity file import

### Recommended import pipeline

1. Accept individual `.gpx`, `.fit`, and `.fit.gz` files, as well as ZIP archives. Allow multiple files in one upload; process each ZIP as its own batch.
2. Inspect archive entry names and sizes before extraction. Find supported activity files at any path depth; ignore unrelated content and reject unsafe paths, unreasonable expansion ratios, oversized entries, and malformed archives.
3. Treat `activities.csv` as optional metadata for its containing ZIP only. Match rows to supported files by exact archive path; do not use basename, provider ID, timestamp, or other fuzzy matching.
4. Parse every supported activity file, including files not mentioned in the CSV. Use parsed activity data as primary values and exact-path CSV metadata to fill missing fields such as activity name. A CSV row with no corresponding supported file remains a metadata-only result with a warning.
5. Parse loose uploads without looking for or reconciling an `activities.csv`. Use the filename as display fallback and the content/path as the imported-file identity.
6. Emit each completed entry and progress as an import event so the UI can add results while a batch continues. Preserve per-file errors so one malformed activity does not discard other results.
7. Validate, normalize, compute bounds, and expose imported, metadata-only, duplicate, skipped, and malformed outcomes. When persistence is implemented, write a batch in IndexedDB transaction(s) and consider cancellation and interrupted imports.

Support GPX and FIT, including `.fit.gz`, because they appear in the sample. TCX is a reasonable later format adapter, not a confirmed sample requirement. Keep CSV metadata parsing independent from activity-file parsing so missing or evolving archive fields do not prevent importing supported files.

The sample archive is user data and should remain a local fixture; do not add it to public builds, logs, screenshots, or test fixtures committed to a public repository. Create small synthetic and anonymized fixtures for tests.

## 6. IndexedDB and portable backup

### Suggested object stores

| Store            | Key                | Contents                                                        |
| ---------------- | ------------------ | --------------------------------------------------------------- |
| `activities`     | `ActivityId`       | metadata and derived bounding box                               |
| `tracks`         | `ActivityId`       | ordered points, optionally chunked for long tracks              |
| `spatial_index`  | implementation key | rebuildable spatial index or bbox cells                         |
| `street_network` | region/tile key    | cached OSM-derived network geometry and source/version metadata |
| `settings`       | setting key        | preferences and schema version                                  |

Keep the index rebuildable from activity/track data. Consider storing a compact grid/H3-like cell index or R-tree only after measuring IndexedDB query cost; the number of activities is in the hundreds, so a simple bounding-box index may be adequate initially.

### Track loading behavior

- Load each activity's full track together with its metadata when activities are imported or restored from storage; do not scope retrieval by map viewport (see ADR-007).
- Hundreds of activities render acceptably as one MapLibre source. Keep map updates batched, and if profiling shows the full-source update is a bottleneck, make it incremental (send only new or changed tracks) rather than re-serializing all tracks per change.
- Revisit viewport scoping only if datasets grow well beyond the hundreds scale or memory pressure appears.

### Portable backup

Use a versioned, documented ZIP export, for example:

```text
exercise-explorer-backup.zip
  manifest.json
  activities.json
  tracks/<activity-id>.json
  settings.json
```

The manifest should identify backup-format version, application version, export time, record counts, and serialization rules. Export should include all locally stored canonical activity/track data and settings selected for backup; it should not include rebuildable spatial indexes, provider credentials, or cached basemap tiles. Restore must validate before writing, show counts/warnings, support duplicate detection and merge, and handle unknown future versions safely. Add round-trip and interrupted-restore tests.

## 7. MapLibre and OpenStreetMap strategy

**Confirmed:** OSM is the chosen map ecosystem. **Recommendation:** use MapLibre GL JS as the renderer and keep its integration behind a small JS bridge so it can be replaced independently.

There are two distinct data products:

1. **Basemap:** cartographic streets, labels, parks and water for display.
2. **Street network:** routable/attributable OSM way geometry used for coverage calculations.

Do not treat visible basemap features as a complete analysis network. Map styles may omit, generalize, or change features at zoom levels.

The public `tile.openstreetmap.org` service is not an unrestricted production tile CDN. It has a usage policy, attribution and caching requirements, and does not permit bulk prefetching; it offers no service-level guarantee. Use it only for a compliant prototype if appropriate, show attribution, obey cache headers, and never hard-code it as an assumed permanent provider. Before public launch, choose a provider whose style/tile terms permit the intended use, or operate a suitable tile source. A configurable style URL/provider boundary is recommended.

Map tile requests disclose approximate viewport geography and ordinary network metadata such as IP address to the selected provider. Activity coordinates should be passed only to local map rendering code, never encoded in tile, style, geocoding, or telemetry requests. Review the chosen provider’s terms, attribution requirements, retention practices, and privacy policy before release.

## 8. Street-network acquisition and coverage methodology

### Acquisition recommendation

Define a `StreetNetworkProvider` boundary that retrieves pedestrian-relevant ways for a requested region. Candidate source: Overpass API, queried for footways, pedestrian streets, paths, steps where appropriate, service roads and alley-like ways with access tags considered. Cache results by geographic tile/region in IndexedDB and store retrieval time, query/source, attribution/license metadata, and a dataset/version fingerprint. Bound query area and size, handle failures gracefully, and never make street coverage dependent on an unbounded global download.

Overpass is shared infrastructure, not a guaranteed high-volume application API. Query CORS behavior from the actual static deployment origin, instance policies/rate limits, timeouts, max-area constraints, and whether a user-operated download/import path is needed. Provide backoff, caching, cancellation, and clear retry messaging. Do not repeatedly query on every pan; fetch only uncovered regions with a deliberate margin.

### Coverage methodology recommendation

1. Filter OSM ways to the relevant walk/run network using tags and access semantics; preserve way/node IDs and tags for deduplication and explanation.
2. Build spatial indexes for both track segments and network segments.
3. Match track segments to nearby candidate street segments using a configurable distance tolerance, GPS accuracy considerations, heading/continuity, and topology where feasible.
4. Avoid declaring a street covered from simple proximity alone. Parallel roads, GPS drift, bridges, private paths, and paths crossing streets create false positives. Require plausible alignment/overlap and expose threshold assumptions.
5. Aggregate covered length / eligible network length, with explicit treatment of duplicates, direction, disconnected segments, access-restricted ways, and missing OSM data.
6. Visualize matched/uncertain/unmatched network separately during development. Show coverage as an estimate, not an objective claim that a person physically traversed every mapped way.

Street coverage can vary with OSM completeness and tagging. A regional score must state its denominator, network filters, date/version, and matching tolerance. “Unexplored” means not matched by imported tracks in the selected dataset, not necessarily never walked.

## 9. Feature roadmap and acceptance checkpoints

Implement in this order, preserving usable increments.

### Phase 0 — Foundation and first GitHub Pages release

Set up the Cargo workspace, Leptos client-side rendering (CSR), WASM build, MapLibre bridge, and a responsive landing page. Add a GitHub Actions workflow that builds the static single-page application, packages the generated site as a Pages artifact, and deploys it to GitHub Pages on pushes to the default branch; pull requests should run the build without deploying. Configure the repository Pages source to GitHub Actions and grant the workflow only the permissions needed to publish. Use Trunk as the proposed Rust/WASM build tool, subject to confirming the repository setup.

**Phase 0 is complete when the landing page is publicly visible at the repository’s GitHub Pages URL after a successful Actions deployment.** The deployed output must be static and require no application backend. Confirm the Pages project-site base path, asset/WASM URLs, and SPA navigation behavior so the page also works when the repository is hosted below the account root. The map bridge and map rendering can be added in this phase, but are not prerequisites for the landing-page deployment milestone.

### Phase 1 — Activity explorer and local data

Implement Strava ZIP selection/inspection, metadata and GPX/FIT parsing, normalization, deduplication, IndexedDB persistence, backup export/restore, filters, activity selection, and map routes. **Checkpoint:** hundreds of sample-like activities import without duplicate re-import; refresh retains them; all stored tracks render on the map; export can restore data.

### Phase 2 — Street coverage

Prove street-data acquisition and caching; implement network filters, segment matching, coverage estimate, and map overlay. **Checkpoint:** test regions include known parallel streets, GPS jitter, crossings, and incomplete OSM data; the UI communicates estimate assumptions.

### Phase 3 — Exploration tools

Identify candidate uncovered streets/areas and add sorting/filtering or route suggestions only after coverage quality is measured. **Checkpoint:** suggestions explain why a segment is considered uncovered and do not imply turn-by-turn routing unless a routing source is deliberately added.

### Later candidates (not MVP commitments)

Temporal summaries, richer route analysis, GPX/TCX imports, Garmin Personal API, offline basemap support, account/multi-user features, and route generation. Garmin is explicitly deferred until after the Strava ZIP MVP.

## 10. Performance and reliability

- Keep initial download small; lazy-load map/style and expensive parsing code where practical.
- Parse/import in a worker when practical, stream entries where the ZIP library permits, and report progress, warnings, and cancellation.
- Avoid copying full tracks repeatedly across Rust/WASM/JS boundaries; serialize only new or changed tracks and batch map updates.
- Cluster or aggregate display at low zoom rather than creating one map feature per dense segment if profiling shows the need.
- Debounce rapid filter changes; cap concurrent IndexedDB reads and network fetches.
- Use bounded, indexed street caches with clear eviction behavior; never evict canonical activity data automatically.
- Measure startup time, import throughput, peak memory, and frame responsiveness with synthetic large archives as well as the actual scale target of hundreds.
- Treat browser storage as quota-limited and user-clearable. Surface quota/write errors and offer an export reminder after successful imports.

## 11. Testing strategy

Test the domain and algorithms natively where possible, then test browser-specific integrations in a real browser.

- Unit tests: normalization, unit conversion, coordinate validation, timestamps, bounds, antimeridian handling, deduplication, and backup versioning.
- Parser tests: minimal GPX/FIT/CSV fixtures, malformed and truncated entries, `.fit.gz`, missing metadata, unsupported files, and compressed-size limits.
- Storage tests: IndexedDB migrations, transaction rollback/failure, duplicate merge, export/restore round-trip, and quota errors.
- Geospatial tests: bounds and antimeridian handling; parallel street and crossing cases once street coverage lands.
- Browser end-to-end checks: import, refresh persistence, route selection, map pan/zoom rendering, backup download/restore, offline/error states, and no activity payload to app host.
- Privacy regression: inspect network requests and assert activity coordinates are absent from requests except the local renderer boundary; verify no analytics or error reporting captures personal records.
- Use synthetic/anonymized data in CI. Never publish the supplied real export as a fixture.

## 12. Privacy and security

The confirmed privacy boundary is “no personal activity data reaches the static application backend.” Since there is no application backend, static hosting receives asset requests only. This does not mean every external network interaction is private: map style/tile and optional Overpass providers can see IP address and requested geographic area.

- Keep parsing, activity storage, filtering, and analysis in the browser.
- Minimize third-party scripts and dependencies; pin and audit build dependencies.
- Never send raw ZIP contents, route geometry, home/work locations, or activity identifiers to telemetry or tile endpoints.
- Avoid logging coordinates, archive filenames, parser payloads, or personal activity names. Error messages should be actionable but data-minimal.
- Use HTTPS; apply a restrictive Content Security Policy and explicit `connect-src` allowlist for selected map/network providers.
- Treat imported ZIPs as untrusted input: defend against path traversal, decompression bombs, huge entries, malformed encodings, parser panics, and memory exhaustion; set limits and isolate work.
- IndexedDB data is available to scripts running on the same origin and can be removed by browser/user actions. A public static site’s shipped JavaScript is inspectable. Keep future credentials out of persistent storage by default; Garmin is not MVP.
- Make export and clear-local-data controls obvious. Document that backup files contain sensitive location history and should be stored carefully.
- Consider optional home-location masking as a later product decision; it was not confirmed and must not silently alter imported coordinates.

## 13. Open technical spikes and product questions

| Question                                               | Why it matters                                                                                                                                                                         | Spike / decision gate                                                                                                                                                                                                                                              |
| ------------------------------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| FIT parser compatibility with `wasm32-unknown-unknown` | Candidate crates may use unsupported APIs or inflate WASM.                                                                                                                             | Compile and parse a small FIT fixture in browser WASM; inspect license, bundle size, error handling, and `.fit.gz` decompression path. Keep parser behind adapter.                                                                                                 |
| Overpass CORS and rate limits                          | Browser fetch may be blocked or constrained, and shared instances may throttle.                                                                                                        | Test from actual static origin against candidate instances; record CORS, query limits, timeouts, terms, cache policy. Decide whether optional user-supplied extract import is needed.                                                                              |
| Trackpoint timestamps                                  | MVP says activity datetime but not explicitly per-point timestamps.                                                                                                                    | Preserve timestamps when available, but allow absent values. Confirm whether pace/time-colored route visualization is a near-term requirement before expanding UI or requiring timestamps.                                                                         |
| Strava export shape variation                          | CSV columns and file naming can vary; archives may contain compressed files.                                                                                                           | Inspect archive metadata formats with anonymized samples; make parsers tolerant and version-independent.                                                                                                                                                           |
| IndexedDB Rust interface                               | Wrapper ergonomics, transaction semantics, and WASM support differ.                                                                                                                    | Prototype atomic batch import and backup with candidate wrapper vs a tiny JS adapter; select the thinnest maintainable boundary.                                                                                                                                   |
| OSM map tile/style provider                            | Public OSM tile server has policy limits; vector providers have different cost/privacy terms.                                                                                          | Select before public launch based on attribution, terms, privacy, reliability, and expected traffic.                                                                                                                                                               |
| Coverage tolerance and eligible network                | GPS precision and OSM tagging change the score.                                                                                                                                        | Build a small labeled evaluation area; tune thresholds and report uncertainty before presenting a percentage.                                                                                                                                                      |
| GitHub Pages SPA path and build configuration          | GitHub Pages and a GitHub Actions deployment pipeline are confirmed; project sites are hosted below the account root and Rust/WASM output needs correct asset paths and MIME handling. | In Phase 0, build and deploy a landing-page SPA through Actions; verify the repository base path, generated asset/WASM URLs, direct navigation behavior, and Pages configuration. Keep Trunk as the proposed build tool until the repository build proves it fits. |

Garmin Personal API remains a future investigation. Direct browser integration may encounter CORS, credential, authentication, and provider-policy constraints; no design should assume that a token alone makes it safe or possible. Reassess only after MVP and verify current official provider requirements at that time.

## 14. ADR-style decisions

### ADR-001 — Client-only application

- **Status:** Accepted (confirmed)
- **Context:** Personal routes are sensitive; user wants a static website and client-side processing.
- **Decision:** Serve static assets only; process and persist activity data in the browser. No application server or database.
- **Consequences:** Simple deployment and a strong application-host data boundary; map/network providers still receive ordinary requests and approximate areas.

### ADR-002 — Leptos frontend with Rust/WASM domain logic

- **Status:** Leptos confirmed; exact UI/WASM split recommended
- **Context:** User is curious about a Rust-based frontend and selected Leptos.
- **Decision:** Use Leptos CSR and Rust for domain logic. Keep browser APIs and third-party map integration behind narrow adapters.
- **Consequences:** More logic can be shared/tested in Rust; some JS interop remains necessary, especially for MapLibre and potentially IndexedDB.

### ADR-003 — Strava ZIP as MVP ingestion

- **Status:** Accepted (confirmed)
- **Context:** Strava offers a full ZIP export and direct API integration would add backend/auth complexity.
- **Decision:** Import the archive locally in the browser; do not make live Strava or Garmin API access an MVP dependency.
- **Consequences:** User initiates updates; importer must tolerate archive differences and supported file formats.

### ADR-004 — Provider-independent canonical activity model

- **Status:** Recommended
- **Context:** Multiple file formats and a possible future Garmin source should feed one analysis engine.
- **Decision:** Normalize provider records into stable app-owned activity/track entities; preserve source provenance and optional source ID.
- **Consequences:** Adapters and deduplication require design, but future sources do not dictate storage schema.

### ADR-005 — IndexedDB and versioned export backup

- **Status:** Accepted storage/backup choices; format recommended
- **Context:** Data should persist locally and remain portable without a server.
- **Decision:** Store canonical records in IndexedDB and provide a versioned ZIP export/restore; rebuild indexes after restore.
- **Consequences:** Browser quota and migration handling matter; backups themselves contain sensitive data.

### ADR-006 — OSM ecosystem, MapLibre candidate, separate network analysis data

- **Status:** OSM confirmed; MapLibre and acquisition approach recommended
- **Context:** The product needs a map display and a distinct road graph for coverage analysis.
- **Decision:** Keep the renderer/provider configurable; use separate sources and policies for basemap tiles and street-network geometry.
- **Consequences:** Attribution and provider terms are part of product behavior; coverage depends on OSM completeness and matching quality.

### ADR-007 — Viewport-scoped track retrieval

- **Status:** Superseded — all tracks load and render directly
- **Context:** Viewport scoping was accepted to keep worldwide data responsive, but it requires index maintenance, cancellation, antimeridian handling, and clipping complexity. At the actual scale target of hundreds of activities, MapLibre renders a fully loaded source without it, and profiling during Phase 1 showed the remaining per-import cost is full-source map updates rather than rendering.
- **Decision:** Load each activity's full track with its metadata and render all stored tracks in one map source. If full-source updates become a bottleneck, make map updates incremental (send only new or changed tracks); revisit viewport scoping only if datasets grow well beyond hundreds.
- **Consequences:** Memory holds every loaded track; no spatial index or cancellation machinery is needed for display. Spatial indexing may still return for street-coverage analysis in later phases.

## 15. MVP exit criteria

The MVP is ready for broader use when a user can import the supplied archive types supported by the chosen parser path, review warnings, store hundreds of activities locally, see routes for their activities, filter/select activities, export a portable backup, restore it without data loss, and confirm by network inspection that no activity data reaches the application host or external map requests. Street coverage is a later phase and must be labeled approximate until validated against known cases.
