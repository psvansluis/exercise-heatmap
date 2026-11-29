# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

Built for the developer first, then for anyone with a Strava data export who wants to explore their exercise history privately. The user is a runner, walker, or hiker with months or years of GPS-tracked activities who wants to revisit past routes, spot patterns, and eventually understand street-level coverage — all without uploading data anywhere.

## Product Purpose

Exercise Explorer lets a person import their Strava data export, explore past walks and runs on a map, and progressively discover which streets they have and haven't covered. Everything — parsing, analysis, storage, visualization — runs in the browser. There is no server, no account, no data upload. The user's location history never leaves their machine.

## Positioning

Total privacy as the product boundary: activity data never reaches any server. Where Strava, Wandrer, and CityStrides require accounts and cloud processing, Exercise Explorer treats the browser as the entire backend. Street-coverage insight without a subscription or data handoff.

## Operating Context

The user downloads a full data export ZIP from Strava (Settings → My Account → Download or Delete Your Account → Request Your Archive), drops it into the app, and explores from there. Activities persist in IndexedDB across sessions. A portable backup export protects against browser-storage loss. The map runs on OpenStreetMap tiles via MapLibre GL JS.

## Capabilities and Constraints

**Implemented (Phase 0–1 in progress):**
- Strava ZIP import (GPX and FIT, including `.fit.gz`)
- Activity parsing, normalization, and deduplication
- Activity table with filtering by type, date range, distance, and duration
- MapLibre GL JS map with per-activity route rendering
- Viewport-scoped track loading
- GitHub Pages deployment via Trunk + GitHub Actions

**Planned:**
- IndexedDB persistence and portable backup export/restore (Phase 1 completion)
- Street-network acquisition via Overpass API and coverage analysis (Phase 2)
- Exploration suggestions for uncovered streets (Phase 3)
- Garmin import is explicitly deferred beyond MVP

**Constraints:**
- Static hosting only — no application backend, no server-rendered data
- Browser storage is quota-limited and user-clearable
- Map tile requests reveal approximate viewport location and IP to the tile provider
- Overpass API is shared infrastructure with rate and area limits

## Evidence on Hand

- `assets/export_177699303.zip`: real Strava data export used as the development fixture. Must never appear in public builds, logs, or committed test data.
- No logo, wordmark, or brand assets exist. Working names ("Exercise heatmap", "Exercise Explorer") are placeholders.
- No testimonials, case studies, or public user feedback.

## Product Principles

1. **Your data stays with you.** Activity coordinates, routes, and personal metadata never leave the browser. Privacy is structural, not policy.
2. **Show real things.** Every statistic, coverage percentage, and "unexplored" label explains its source, assumptions, and limits. No invented precision.
3. **Work at personal scale.** Handle hundreds of activities from years of exercise history without choking, but don't pretend to be a social network or a training platform.
4. **Progressive depth.** Start with a map of past routes; grow into street-level coverage and exploration. Each phase is usable on its own.
5. **Offline-first resilience.** Imported data and analysis survive refresh, offline use, and browser restarts. External dependencies (tiles, Overpass) degrade gracefully.
