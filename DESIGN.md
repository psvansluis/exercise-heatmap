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

# Exercise Explorer — Design System ("The Field Operations Desk")

**Status:** Visual Design System
**Scope:** Static, client-side application for importing and exploring personal exercise history
**Implementation plan:** See `PLAN.md`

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

- **Index Card Surface:** Parchment cream (`#f0ead8`) overlaid with the ruled field-paper texture (`ruled-paper-tint.png`, tiled at native 412×300), framed by a 1px Divider Tan stroke (`#c8b898`). The texture is derived from the scanned lined-paper sheet (`public/lined-paper-2.png`): its gray marks re-tinted to faded brown ink and its coverage amplified, so the ruling and fiber grain stay visible over the parchment tone. Applied by the `field-paper` SCSS mixin to every card-style surface.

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
