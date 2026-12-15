---
name: Exercise Explorer
description: A private, browser-only tool for exploring your exercise history on a map with a military field-office aesthetic
colors:
  ink: "#1a1e2e"
  cream: "#faf5eb"
  parchment: "#ede6d8eb"
  mist: "#e4e4e1"
  olive: "#4a5536"
  olive-deep: "#3b4429"
  olive-muted: "#5c634c"
  brown: "#5c4333"
  brown-deep: "#463226"
  khaki: "#b89f74"
  khaki-muted: "#9c845c"
  signal-orange: "#d4682a"
  signal-deep: "#b85620"
  field-dark: "#2c2e24"
  divider: "#bab39f"
  divider-light: "#cec7b7"
  header-tint: "#e4ddcf"
  rail: "#cec5b4"
  map-run: "#e0523c"
  map-ride: "#2564eb"
  map-walk: "#0d9489"
  map-swim: "#0284c7"
  map-default: "#7c3aed"
typography:
  display:
    fontFamily: "'Special Elite', 'Courier New', monospace"
    fontSize: "clamp(2.4rem, 6vw, 4.4rem)"
    fontWeight: 400
    lineHeight: 1.05
    letterSpacing: "-0.02em"
  headline:
    fontFamily: "'Special Elite', 'Courier New', monospace"
    fontSize: "clamp(1.4rem, 3vw, 1.9rem)"
    fontWeight: 400
    lineHeight: 1.2
    letterSpacing: "0em"
  label:
    fontFamily: "'Special Elite', 'Courier New', monospace"
    fontSize: "0.78rem"
    fontWeight: 400
    letterSpacing: "0.06em"
  body:
    fontFamily: "Inter, ui-sans-serif, system-ui, sans-serif"
    fontSize: "1rem"
    fontWeight: 400
    lineHeight: 1.55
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
components:
  button-primary:
    backgroundColor: "{colors.olive}"
    textColor: "{colors.cream}"
    rounded: "{rounded.sm}"
    padding: "0 20px"
    height: "46px"
  button-primary-hover:
    backgroundColor: "{colors.signal-orange}"
    textColor: "{colors.cream}"
  card-panel:
    backgroundColor: "{colors.parchment}"
    rounded: "{rounded.lg}"
    padding: "clamp(20px, 3vw, 30px)"
  table-container:
    backgroundColor: "{colors.parchment}"
    rounded: "{rounded.md}"
  table-header:
    backgroundColor: "{colors.header-tint}"
    textColor: "{colors.brown}"
  range-slider-thumb:
    backgroundColor: "{colors.cream}"
    rounded: "50%"
    size: "13px"
---

# Exercise Explorer — Design System ("The Field Operations Desk")

**Status:** Visual Design System
**Scope:** Static, client-side application for importing and exploring personal exercise history
**Implementation plan:** See `PLAN.md`

## Overview

**Creative North Star: "The Field Operations Desk"**

Exercise Explorer adopts the focused, rugged atmosphere of an analog military field office or dispatch desk set against a misted redwood forest. Structural furniture and panels are rendered in earthy shades of olive and rich redwood bark brown. Surface cards recall creamy, aged index cards lifted from a dusty metal filing cabinet, laid over a pale fog matte with a fixed misty-canopy photograph behind the page. Typography juxtaposes an ink-saturated, mechanical typewriter display face (`Special Elite`) with clean, utilitarian sans-serif for high-density tabular and telemetry records. High-contrast actions and active states strike through in vibrant signal orange.

The personality balances utilitarian discipline with tactile nostalgia: slightly rounded corners (8–14px) that feel like stamped sheet metal or trimmed card stock, translucent parchment cards (`#ede6d8eb`) over ruled field paper, ink-blue darks (`#1a1e2e`), and creamy highlights (`#faf5eb`).

**Key Characteristics:**

- Olive (`#4a5536`) and redwood bark brown (`#5c4333`) form structural furniture
- Signal orange (`#d4682a`) commands attention on hover, selection, and active states
- Translucent parchment index cards (`#ede6d8eb`) carry the ruled field-paper texture
- A pale fog matte (`#e4e4e1`) grounds a fixed misty-forest backdrop that pans with scroll on desktop
- Ink blue-black (`#1a1e2e`) on light grounds; creamy white (`#faf5eb`) on dark buttons
- Ink-smudged typewriter monospace (`Special Elite`) for headings and operational labels

## Colors

An earthbound military palette in Redwood Forest tones: olive and bark brown punctuated by tactical signal orange, over fog and parchment neutrals.

### Primary

- **Olive** (#4a5536): The standard uniform tone. Primary buttons at rest, slider fills, checkboxes, sort glyphs, and core controls.
- **Olive Deep** (#3b4429): Deeper shade for pressed states and shadows.
- **Olive Muted** (#5c634c): Muted green for secondary text, iconography, and placeholder values.
- **Signal Orange** (#d4682a): The tactical high-contrast accent. Hover states, keyboard focus indicators, text selection, and active control borders.
- **Signal Deep** (#b85620): Darker orange for pressed text and emphasized warning copy.

### Secondary

- **Brown** (#5c4333): Rich redwood bark brown. Table headers, import status, filter value readouts, and caret accents.
- **Brown Deep** (#463226): Darker bark brown for pressed emphasis.
- **Khaki** (#b89f74): Warm lichen accent; row hovers wash its legacy tint `rgba(196, 168, 112, 0.14)`.
- **Khaki Muted** (#9c845c): Muted wood for scrollbar thumbs.

### Neutral

- **Ink** (#1a1e2e): Primary typography on light surfaces. Deep ink with a cold, blue undertone.
- **Cream** (#faf5eb): Light text and iconography against dark elements; hover surfaces for form controls.
- **Parchment** (#ede6d8eb): Translucent index-card surfaces for panels, cards, menus, and sheets.
- **Mist** (#e4e4e1): Pale fog matte behind the fixed misty-forest page backdrop (paired with `--mist-rgb` for gradient washes).
- **Field Dark** (#2c2e24): Dark deep-canopy surface tone, declared for future dark furniture (currently unused).
- **Divider** (#bab39f): 1px structural borders defining panel perimeters.
- **Divider Light** (#cec7b7): Subtle interior row borders.
- **Header Tint** (#e4ddcf): Sticky table header surface and form-control ground.
- **Rail** (#cec5b4): Slider rail, map stage, and map canvas ground.

### Map Activity Colors

- **Run** (#e0523c): Signal red-orange.
- **Ride** (#2564eb): Tactical blue.
- **Walk** (#0d9489): Recon teal.
- **Swim** (#0284c7): Hydrology blue.
- **Default** (#7c3aed): Field violet. Also the fallback for unlisted activity types.

### Named Rules

- **The Signal Orange Rule.** Signal Orange is exclusively an active/interactive state color (hover, focus, selection). It never appears as a resting background or static decoration.
- **The Ink & Cream Rule.** Dark text on light backgrounds is always tinted blue-black (`#1a1e2e`). Light text on dark surfaces is always creamy off-white (`#faf5eb`), never stark digital `#ffffff`.

## Typography

- **Display Font:** Special Elite (with Courier New, monospace fallback)
- **Body Font:** Inter (with ui-sans-serif, system-ui fallback)

**Character:** Mechanical typewriter strikes meet clear field manual typesetting. Headings look typed through a well-inked ribbon with analog bleed and slight mechanical irregularities. Data tables and descriptive copy remain crisp and legible in Inter.

### Hierarchy

- **Display** (Special Elite, clamp(2.4rem, 6vw, 4.4rem), line-height 1.05, tracking -0.02em): Hero page title; compresses to clamp(1.4rem, 3vw, 2rem) left-aligned in the compact hero state.
- **Headline** (Special Elite, clamp(1.4rem, 3vw, 1.9rem), line-height 1.2): Section panel titles ("Import activity files", "Filters"); 1.15rem in compact panel states.
- **Operational Label** (Special Elite, 0.78rem, tracking 0.06em): Map toolbar labels and status readouts.
- **Table Header** (Special Elite, 0.74rem, tracking 0.03em): Column headers and technical status labels.
- **Body** (Inter, 400, 1rem, line-height 1.55): Narrative instructions and explanatory text.
- **Table Data** (Inter, 400, 0.85rem, line-height 1.4): Compact tabular entries.

## Iconography

Interface icons come from [**Iconoir**](https://iconoir.com) (MIT license). Icons are never hand-authored: find the closest Iconoir icon instead of drawing custom SVG paths for UI affordances. Data-driven drawings that are not icons (the map's route lines and track thumbnails) stay bespoke.

**Loading:** The Iconoir CSS package is pulled at runtime from jsDelivr (`https://cdn.jsdelivr.net/npm/iconoir@7.11.0/css/iconoir.css`), linked in `crates/app/index.html` alongside the MapLibre and font stylesheets. The app already requires the network for map tiles, so icons add no new offline constraint.

**Usage:** Iconoir's CSS renders each `iconoir-<name>` class as a `currentColor` mask sized to `1em`, so icons inherit text color and scale with font-size. Tint icons with palette tokens (e.g. the map activity colors on type pills), never fixed grays. The activity-type pill (`ActivityTypeBadge` component) maps Run → `iconoir-running`, Walk → `iconoir-walking`, Ride → `iconoir-bicycle`, Swim → `iconoir-swimming`, and unknown types → the neutral `iconoir-activity` pulse. The import panel's shared `.import-glyph` class maps format and action icons the same way (GPX → `iconoir-path-arrow`, FIT → `iconoir-wristwatch`, ZIP → `iconoir-archive`, plus `iconoir-import`, `iconoir-trash`, `iconoir-check`, and `iconoir-warning-triangle`).

## Layout

Vertical stack on a centered page column constrained to `min(1120px, calc(100% - 48px))` under a top clearance of `clamp(52px, 8vw, 104px)`. Panels follow an orderly field-log rhythm: 28px separations, 14–16px interior control gaps, 22px toolbar padding.

The page ground is a pale fog matte (`#e4e4e1`) washed over a fixed misty-forest photograph; on desktop (≥601px, scroll-timeline support) the backdrop pans horizontally with page scroll. On mobile viewports (≤600px) the backdrop crops to fill, gutters tighten to 28px total, the file picker expands to full width, and the map stage keeps a 360px minimum height (420px on desktop).

## Elevation & Depth

Subtle ambient shadowing with warm olive-ground undertones (`rgba(58, 62, 50, ...)`). Depth implies stacked heavy card stock rather than digital floating sheets.

### Shadow Vocabulary

- **Card ambient** (`0 18px 50px rgba(58, 62, 50, 0.08)`): Import panel.
- **Panel mid** (`0 12px 36px rgba(58, 62, 50, 0.06)`): Hero and filter panels; deepened to 0.12 for floating overlays like the map placeholder.
- **Map panel** (`0 24px 70px rgba(58, 62, 50, 0.12), 0 2px 8px rgba(58, 62, 50, 0.05)`): Deepest two-stage elevation.
- **Dropdown / Menu** (`0 12px 32px rgba(58, 62, 50, 0.16), 0 2px 6px rgba(58, 62, 50, 0.08)`): Floating option lists.
- **Quiet** (`0 4px 16px rgba(58, 62, 50, 0.05)`): Footer, table shell, and empty states.
- **Inset form** (`inset 0 1px 2px rgba(58, 62, 50, 0.04)`): Select triggers and slider wells.

## Shapes

- **Panels & Cards:** 14px radius (`border-radius: 14px`). Softened rectangular index card feel.
- **Tables, Footers & Scroll Containers:** 10px radius.
- **Empty States:** 12px radius with a dashed Divider border.
- **Interactive Controls:** 8px radius. Buttons, dropdown triggers, menus, map controls.
- **Circular Elements:** 50% radius for slider thumbs and status beacons.

## Components

### Buttons

- **Primary:** Olive background (`#4a5536`), Cream text (`#faf5eb`), 8px radius, 46px min-height.
- **Hover:** Rapidly shifts to Signal Orange (`#d4682a`) with a 0.15s transition.
- **Focus:** 2px solid Signal Orange outline with 2px offset.
- **Quiet secondary:** Transparent with a 1px Divider stroke and Brown text; hover tints the border orange and the fill `rgba(212, 104, 42, 0.08)` with Signal Deep text.

### Filing Cards

- **Index Card Surface:** Translucent Parchment (`#ede6d8eb`) overlaid with the ruled field-paper texture (`ruled-paper-tint.png`, tiled at native 412×300), framed by a 1px Divider stroke (`#bab39f`). The texture's gray marks were re-tinted to faded brown ink with amplified ruling so it stays visible over parchment. Applied by the `field-paper` SCSS mixin to every card-style surface.

### Data Tables

- **Header:** Sticky top with Header Tint (`#e4ddcf`), Brown typed labels (`Special Elite`); sort headers reveal Signal Deep on hover.
- **Rows:** 12px 14px padding, separated by `#cec7b7`. Hover row reveals a khaki tint (`rgba(196, 168, 112, 0.14)`); filter-dimmed rows drop to 0.35 opacity with muted text.

### Range Sliders

- **Rail:** 4px height in Rail (`#cec5b4`).
- **Fill:** 4px height in Olive (`#4a5536`).
- **Thumb:** 13px Cream disc bound with a 2px solid Ink stroke; hover scales 1.15 with an orange border, active fills Signal Orange.
- **Well:** 52px tall control on Header Tint with an inset shadow; hover and focus-within shift to Cream with an orange border and orange focus ring.

### Multi-Select

- **Trigger:** 52px tall, Header Tint ground, 8px radius, Ink 0.85rem value text with a Brown caret. Hover and expanded states shift to Cream with an orange border and orange caret.
- **Menu:** Field-paper surface, 8px radius, dropdown shadow, thin Khaki Muted scrollbar.
- **Options:** 8px 14px padding; hover washes `rgba(212, 104, 42, 0.12)`; selected options tint olive `rgba(74, 85, 54, 0.1)` with a filled olive checkbox and cream checkmark.

## Do's and Don'ts

### Do:

- **Do** use Signal Orange (#d4682a) as the high-visibility hover/active state on controls.
- **Do** ensure headings use `Special Elite` for that analog field typewriter presence.
- **Do** keep text on light parchment colored in deep blue-black (#1a1e2e).
- **Do** style browser chrome (selection highlight, scrollbar, focus ring) to match the earth-and-orange palette.
- **Do** pull interface icons from the Iconoir library and tint them with palette tokens via `currentColor`.

### Don't:

- **Don't** use pure stark white (#ffffff) or pure black (#000000) anywhere in the interface.
- **Don't** add decorative kickers/eyebrows above section headings.
- **Don't** use Signal Orange as a static resting background.
- **Don't** hand-author SVG paths for interface icons; use an Iconoir icon instead.

---
