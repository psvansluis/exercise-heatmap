//! Cell-aggregated activity heatmap (PLAN.md section 8): track length is
//! binned into a zoom-tiered square grid, each cell is coloured by the Oklab
//! mix of its two most frequent activity types, and its opacity scales with
//! the total length it contains. Pure computation; `super::adapter` ships
//! the resulting diff to the JS bridge.

use color::{Oklab, Srgb};
use exercise_domain::{ActivityEntry, ActivityType, Coordinate, TrackPoint};
use indexmap::IndexMap;
use serde::Serialize;

use super::geojson::activity_type_label;
use crate::colors::{ActivityColors, TrackColor, to_hex};

/// Default: a cell saturates at this multiple of its physical diagonal
/// (PLAN.md §8). Calibrated against real data; still tunable from the map
/// toolbar while that calibration settles.
pub(crate) const DEFAULT_SATURATION_DIAGONALS: f64 = 6.0;

/// Default target cell side length on screen, in pixels; zoom tiers
/// quantize around it. Calibrated against real data; still tunable from the
/// map toolbar while that calibration settles.
pub(crate) const DEFAULT_CELL_PX: f64 = 20.0;

/// Maximum fill opacity; the basemap must stay readable underneath.
const MAX_OPACITY: f64 = 0.85;

/// Metres per degree of latitude (spherical approximation).
const METERS_PER_DEGREE: f64 = 111_320.0;

/// Earth radius for haversine lengths, in metres.
const EARTH_RADIUS_M: f64 = 6_371_000.0;

/// One rendered cell as a GeoJSON polygon feature for the heatmap source.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub(crate) struct HeatmapCell {
    r#type: &'static str,
    id: String,
    geometry: HeatmapPolygon,
    properties: HeatmapCellProperties,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub(crate) struct HeatmapPolygon {
    r#type: &'static str,
    coordinates: Vec<Vec<[f64; 2]>>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct HeatmapCellProperties {
    /// Precomputed Oklab mix of the top two activity types, as `#rrggbb`.
    color: String,
    /// Precomputed opacity from the saturation curve, in `[0, MAX_OPACITY]`.
    opacity: f64,
    /// Total track length in the cell, metres, for future surfaces.
    total_length: f64,
    /// Display string, e.g. "Run 62% / Ride 38% · 14.2 km". The bridge
    /// stays dumb: it renders this verbatim in the hover tooltip.
    tooltip: String,
}

/// A change to the heatmap source, matching MapLibre's
/// `GeoJSONSource.updateData` diff shape.
#[derive(Clone, Debug, Default, Serialize)]
pub(crate) struct HeatmapDiff {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) add: Vec<HeatmapCell>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) update: Vec<HeatmapCellUpdate>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) remove: Vec<String>,
}

impl HeatmapDiff {
    /// How many features the source must ingest.
    pub(crate) fn change_count(&self) -> usize {
        self.add.len() + self.update.len() + self.remove.len()
    }
}

/// A replaced cell, addressed by its id.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct HeatmapCellUpdate {
    id: String,
    new_cell: HeatmapCell,
}

/// The zoom tier for `zoom`: one tier per zoom level, so a cell's on-screen
/// size changes by at most a factor of two before the grid is rebuilt.
pub(crate) fn zoom_tier(zoom: f64) -> i32 {
    zoom.round().clamp(0.0, 30.0) as i32
}

/// Requested cell side length in degrees at `tier` for a `cell_px` target.
/// At zoom `t` one screen pixel is `360 / (256 * 2^t)` degrees of longitude
/// at the equator.
pub(crate) fn cell_size_degrees(tier: i32, cell_px: f64) -> f64 {
    cell_px * 360.0 / (256.0 * (1i64 << tier.clamp(0, 30)) as f64)
}

/// Actual grid geometry for a `cell_px` target: the column count is rounded
/// so the grid tiles 360° exactly, and the returned cell width is
/// `360 / columns` — within a fraction of a percent of the request.
fn grid_layout(tier: i32, cell_px: f64) -> (f64, i64) {
    let columns = (360.0 / cell_size_degrees(tier, cell_px))
        .round()
        .max(1.0) as i64;
    (360.0 / columns as f64, columns)
}

/// Wraps a grid column into `[-columns/2, columns/2)`, mapping longitudes
/// beyond ±180 (from antimeridian-unwrapped segments) back onto the grid.
fn wrap_index(ix: i64, columns: i64) -> i64 {
    (ix + columns / 2).rem_euclid(columns) - columns / 2
}

fn cell_id(ix: i64, iy: i64) -> String {
    format!("{ix}:{iy}")
}

/// Reduces the cells computed from `entries` against the set currently
/// rendered on the map (cell id to cell), producing the smallest source
/// update, and records the new state in `rendered`. A tier, cell-size, or
/// saturation change re-keys or re-values the grid, surfacing as the
/// corresponding diff.
pub(crate) fn cell_diff(
    rendered: &mut IndexMap<String, HeatmapCell>,
    entries: &[ActivityEntry],
    tier: i32,
    cell_px: f64,
    saturation_diagonals: f64,
    colors: &ActivityColors,
) -> HeatmapDiff {
    let current = bin_entries(entries, tier, cell_px, saturation_diagonals, colors);
    let mut diff = HeatmapDiff::default();

    for (id, cell) in &current {
        match rendered.get(id) {
            // Unchanged: keep it, serialize nothing.
            Some(previous) if previous == cell => {}
            Some(_) => {
                diff.update.push(HeatmapCellUpdate {
                    id: id.clone(),
                    new_cell: cell.clone(),
                });
            }
            // New to the map: add it.
            None => diff.add.push(cell.clone()),
        }
    }

    // Still rendered but no longer binned.
    let removed = rendered
        .keys()
        .filter(|id| !current.contains_key(*id))
        .cloned()
        .collect::<Vec<_>>();
    diff.remove.extend(removed);
    *rendered = current;
    diff
}

fn bin_entries(
    entries: &[ActivityEntry],
    tier: i32,
    cell_px: f64,
    saturation_diagonals: f64,
    colors: &ActivityColors,
) -> IndexMap<String, HeatmapCell> {
    let (cell, columns) = grid_layout(tier, cell_px);
    let mut totals: IndexMap<(i64, i64), IndexMap<ActivityType, f64>> = IndexMap::new();

    for entry in entries {
        let Some(track) = &entry.track else { continue };
        let activity_type = entry.activity.activity_type.clone();
        let points: Vec<&TrackPoint> = track
            .points
            .iter()
            .filter(|point| point.has_valid_coordinates())
            .collect();
        for pair in points.windows(2) {
            walk_segment(
                &pair[0].coordinate,
                &pair[1].coordinate,
                cell,
                &mut |ix, iy, length| {
                    totals
                        .entry((wrap_index(ix, columns), iy))
                        .or_default()
                        .entry(activity_type.clone())
                        .and_modify(|total| *total += length)
                        .or_insert(length);
                },
            );
        }
    }

    totals
        .into_iter()
        .map(|((ix, iy), lengths)| {
            (
                cell_id(ix, iy),
                build_cell(ix, iy, cell, saturation_diagonals, lengths, colors),
            )
        })
        .collect()
}

fn build_cell(
    ix: i64,
    iy: i64,
    cell: f64,
    saturation_diagonals: f64,
    lengths: IndexMap<ActivityType, f64>,
    colors: &ActivityColors,
) -> HeatmapCell {
    let total: f64 = lengths.values().sum();

    // Rank by length; ties break by label so a cell's colour is stable
    // across recomputes (PLAN.md §8).
    let mut ranked: Vec<(String, ActivityType, f64)> = lengths
        .iter()
        .map(|(activity_type, length)| {
            (
                activity_type_label(activity_type),
                activity_type.clone(),
                *length,
            )
        })
        .collect();
    ranked.sort_by(|a, b| b.2.total_cmp(&a.2).then_with(|| a.0.cmp(&b.0)));
    let lengths_desc: Vec<f64> = ranked.iter().map(|(_, _, length)| *length).collect();

    // The colour always mixes only the top two types at their ratio within
    // the pair, so a third type shifts neither hue nor mix; the tooltip,
    // in contrast, reports every type's share of the cell.
    let (top_label, top_type, top_length) = ranked.remove(0);
    let color = match ranked.first() {
        Some((_, second_type, second_length)) => to_hex(&mix_colors(
            colors.color_for(&top_type),
            colors.color_for(second_type),
            (second_length / (top_length + second_length)) as f32,
        )),
        None => to_hex(&colors.color_for(&top_type)),
    };

    let tooltip = if ranked.is_empty() {
        format!("{top_label} \u{b7} {:.1} km", total / 1000.0)
    } else {
        let shares = rounded_percent_shares(&lengths_desc, total);
        let parts = std::iter::once(format!("{top_label} {}%", shares[0]))
            .chain(
                ranked
                    .iter()
                    .zip(shares[1..].iter())
                    .map(|((label, _, _), share)| format!("{label} {share}%")),
            )
            .collect::<Vec<_>>()
            .join(" / ");
        format!("{parts} \u{b7} {:.1} km", total / 1000.0)
    };

    let saturation = saturation_diagonals * cell_diagonal_meters(iy, cell);
    let opacity = cell_opacity(total, saturation);

    HeatmapCell {
        r#type: "Feature",
        id: cell_id(ix, iy),
        geometry: HeatmapPolygon {
            r#type: "Polygon",
            coordinates: vec![cell_ring(ix, iy, cell)],
        },
        properties: HeatmapCellProperties {
            color,
            opacity,
            total_length: total,
            tooltip,
        },
    }
}

/// Opacity from the saturation curve: a square-root ramp from zero to full
/// saturation, capped at [`MAX_OPACITY`]. The square root compresses the
/// heavy tail of per-cell lengths; the cap keeps the basemap readable.
fn cell_opacity(total_length: f64, saturation_length: f64) -> f64 {
    MAX_OPACITY * (total_length / saturation_length).sqrt().min(1.0)
}

/// Percent shares of `total` for each length, rounded so they sum to
/// exactly 100 (largest-remainder method): a tooltip for three equal
/// shares should read 33% / 33% / 34%, not lose a percent to rounding.
/// Ties in the fractional part break by input order, which is already
/// sorted by length descending.
fn rounded_percent_shares(lengths: &[f64], total: f64) -> Vec<i64> {
    let raw: Vec<f64> = lengths.iter().map(|length| length / total * 100.0).collect();
    let mut shares: Vec<i64> = raw.iter().map(|share| share.floor() as i64).collect();
    let mut remainder = 100 - shares.iter().sum::<i64>();
    let mut order: Vec<usize> = (0..raw.len()).collect();
    order.sort_by(|a, b| {
        (raw[*b] - shares[*b] as f64).total_cmp(&(raw[*a] - shares[*a] as f64))
    });
    for index in order {
        if remainder <= 0 {
            break;
        }
        shares[index] += 1;
        remainder -= 1;
    }
    shares
}

/// Ring of the cell `(ix, iy)` as a closed GeoJSON polygon ring.
///
/// Cell corners always lie in `[-180, 180]` because the column count divides
/// 360° exactly, so no longitude wrapping is needed here. A cell straddling
/// the antimeridian accumulates the length on both sides but its polygon
/// covers only the western side — a sliver-sized artifact at one meridian.
fn cell_ring(ix: i64, iy: i64, cell: f64) -> Vec<[f64; 2]> {
    let west = ix as f64 * cell;
    let south = (iy as f64 * cell).clamp(-90.0, 90.0);
    let north = ((iy as f64 + 1.0) * cell).clamp(-90.0, 90.0);
    let east = west + cell;
    vec![
        [west, south],
        [east, south],
        [east, north],
        [west, north],
        [west, south],
    ]
}

/// Physical diagonal of the cell row in metres at its own latitude: the
/// north–south side is fixed, the east–west side shrinks with the cosine of
/// the latitude, so saturation follows the cell's real ground area.
fn cell_diagonal_meters(iy: i64, cell: f64) -> f64 {
    let center_latitude = ((iy as f64 + 0.5) * cell).clamp(-90.0, 90.0).to_radians();
    let north_south = cell * METERS_PER_DEGREE;
    let east_west = north_south * center_latitude.cos();
    (north_south * north_south + east_west * east_west).sqrt()
}

/// Mixes two colours in Oklab at `t` (0 → `a`, 1 → `b`). sRGB midpoints of
/// near-complementary palette hues (walk teal, run orange) go muddy; Oklab
/// keeps blends vivid and intentional (PLAN.md §8).
fn mix_colors(a: TrackColor, b: TrackColor, t: f32) -> TrackColor {
    a.convert::<Oklab>()
        .lerp_rect(b.convert::<Oklab>(), t)
        .convert::<Srgb>()
}

/// Walks the segment `a → b` across the grid (Amanatides–Woo traversal) and
/// splits its geodesic length at cell boundaries, calling `visit(ix, iy,
/// length)` once per crossed cell. Midpoint attribution would visibly
/// misplace kilometre-scale cycling segments; clipping does not.
///
/// Longitudes are unwrapped first, so a dateline-crossing segment proceeds
/// monotonically and `ix` may lie outside the grid; the caller wraps
/// indices for accumulation.
fn walk_segment(a: &Coordinate, b: &Coordinate, cell: f64, visit: &mut impl FnMut(i64, i64, f64)) {
    let mut lon1 = b.longitude;
    let lon0 = a.longitude;
    let lat0 = a.latitude;
    let lat1 = b.latitude;

    // Unwrap the antimeridian: choose the representation of `lon1` within
    // 180° of `lon0`.
    if lon1 - lon0 > 180.0 {
        lon1 -= 360.0;
    } else if lon0 - lon1 > 180.0 {
        lon1 += 360.0;
    }

    let mut ix = (lon0 / cell).floor() as i64;
    let mut iy = (lat0 / cell).floor() as i64;

    let dx = lon1 - lon0;
    let dy = lat1 - lat0;
    let step_x = if dx > 0.0 {
        1
    } else if dx < 0.0 {
        -1
    } else {
        0
    };
    let step_y = if dy > 0.0 {
        1
    } else if dy < 0.0 {
        -1
    } else {
        0
    };
    let dt_x = if dx != 0.0 {
        cell / dx.abs()
    } else {
        f64::INFINITY
    };
    let dt_y = if dy != 0.0 {
        cell / dy.abs()
    } else {
        f64::INFINITY
    };
    let mut t_x = if dx > 0.0 {
        ((ix + 1) as f64 * cell - lon0) / dx
    } else if dx < 0.0 {
        (ix as f64 * cell - lon0) / dx
    } else {
        f64::INFINITY
    };
    let mut t_y = if dy > 0.0 {
        ((iy + 1) as f64 * cell - lat0) / dy
    } else if dy < 0.0 {
        (iy as f64 * cell - lat0) / dy
    } else {
        f64::INFINITY
    };

    let mut t_prev = 0.0;
    loop {
        let t_next = t_x.min(t_y).min(1.0);
        let length = segment_length_m(
            lon0 + t_prev * dx,
            lat0 + t_prev * dy,
            lon0 + t_next * dx,
            lat0 + t_next * dy,
        );
        if length > 0.0 {
            visit(ix, iy, length);
        }
        if t_next >= 1.0 {
            break;
        }
        if t_x < t_y {
            ix += step_x;
            t_x += dt_x;
        } else {
            iy += step_y;
            t_y += dt_y;
        }
        t_prev = t_next;
    }
}

/// Haversine length of a short segment in metres.
fn segment_length_m(lon0: f64, lat0: f64, lon1: f64, lat1: f64) -> f64 {
    let lat0 = lat0.to_radians();
    let lat1 = lat1.to_radians();
    let dlat = (lat1 - lat0) / 2.0;
    let dlon = (lon1 - lon0).to_radians() / 2.0;
    let h = dlat.sin().powi(2) + lat0.cos() * lat1.cos() * dlon.sin().powi(2);
    2.0 * EARTH_RADIUS_M * h.sqrt().asin()
}

#[cfg(test)]
mod tests {
    use super::*;
    use exercise_domain::{Activity, ActivityId, ActivitySource, Track};

    fn sample_activity(id: &str, activity_type: ActivityType) -> Activity {
        Activity {
            id: ActivityId(id.into()),
            source: ActivitySource::ImportedFile,
            source_id: None,
            name: Some("Test".into()),
            activity_type,
            started_at: None,
            elapsed_duration_seconds: Some(1200.0),
            timer_duration_seconds: Some(1100.0),
            distance_meters: Some(5000.0),
        }
    }

    fn sample_track(id: &str, points: Vec<TrackPoint>) -> Track {
        Track {
            activity_id: ActivityId(id.into()),
            points,
        }
    }

    fn entry(id: &str, activity_type: ActivityType, points: Vec<TrackPoint>) -> ActivityEntry {
        ActivityEntry::new(
            sample_activity(id, activity_type),
            Some(sample_track(id, points)),
        )
    }

    fn point(lat: f64, lon: f64) -> TrackPoint {
        TrackPoint {
            coordinate: Coordinate::new(lon, lat),
            timestamp: None,
        }
    }

    fn palette() -> ActivityColors {
        ActivityColors::default()
    }

    /// Bins one entry and returns the single resulting cell, if any.
    fn one_cell(entry: &ActivityEntry, tier: i32) -> HeatmapCell {
        let cells = bin_entries(
            std::slice::from_ref(entry),
            tier,
            DEFAULT_CELL_PX,
            DEFAULT_SATURATION_DIAGONALS,
            &palette(),
        );
        assert_eq!(cells.len(), 1, "expected exactly one cell");
        cells.values().next().unwrap().clone()
    }

    #[test]
    fn zoom_tier_rounds_and_clamps() {
        assert_eq!(zoom_tier(9.4), 9);
        assert_eq!(zoom_tier(9.6), 10);
        assert_eq!(zoom_tier(-3.0), 0);
    }

    #[test]
    fn cell_size_halves_per_tier() {
        let cell_px = 64.0;
        let tier_10 = cell_size_degrees(10, cell_px);
        assert!((tier_10 - 90.0 / 1024.0).abs() < 1e-12);
        assert!((cell_size_degrees(11, cell_px) * 2.0 - tier_10).abs() < 1e-12);
    }

    #[test]
    fn segment_within_one_cell_visits_once_with_full_length() {
        // Tier 10 cells are 90/1024° wide; this segment is far shorter.
        let cell = cell_size_degrees(10, DEFAULT_CELL_PX);
        let mut visits = Vec::new();
        walk_segment(
            &Coordinate::new(4.0, 52.0),
            &Coordinate::new(4.0 + cell / 10.0, 52.0 + cell / 10.0),
            cell,
            &mut |ix, iy, length| visits.push((ix, iy, length)),
        );
        assert_eq!(visits.len(), 1);
        assert!(visits[0].2 > 0.0);
    }

    #[test]
    fn segment_crossing_a_boundary_splits_across_cells() {
        let cell = cell_size_degrees(10, DEFAULT_CELL_PX);
        // Horizontal segment along the equator, from the middle of one cell
        // to the middle of the neighbouring cell: two visits, lengths that
        // sum to the whole segment.
        let mut visits = Vec::new();
        walk_segment(
            &Coordinate::new(cell * 0.5, 0.0),
            &Coordinate::new(cell * 1.5, 0.0),
            cell,
            &mut |ix, iy, length| visits.push((ix, iy, length)),
        );
        assert_eq!(visits.len(), 2);
        assert_eq!(visits[0].0 + 1, visits[1].0);
        assert_eq!(visits[0].1, visits[1].1);
        let whole = segment_length_m(cell * 0.5, 0.0, cell * 1.5, 0.0);
        let split: f64 = visits.iter().map(|v| v.2).sum();
        assert!((split - whole).abs() / whole < 1e-9);
        for (ix, _, length) in &visits {
            assert!(
                (*length - whole / 2.0).abs() / whole < 1e-9,
                "uneven split at {ix}"
            );
        }
    }

    #[test]
    fn dateline_crossing_wraps_onto_both_edge_columns() {
        let cell = 0.02f64;
        let columns = (360.0 / cell).round() as i64;
        let mut visits = Vec::new();
        walk_segment(
            &Coordinate::new(179.99, 0.0),
            &Coordinate::new(-179.99, 0.0),
            cell,
            &mut |ix, iy, length| visits.push((wrap_index(ix, columns), iy, length)),
        );
        let ids: Vec<String> = visits.iter().map(|(ix, iy, _)| cell_id(*ix, *iy)).collect();
        assert!(ids.contains(&cell_id(8999, 0)), "{ids:?}");
        assert!(ids.contains(&cell_id(-9000, 0)), "{ids:?}");
        let whole = segment_length_m(179.99, 0.0, 180.01, 0.0);
        let split: f64 = visits.iter().map(|v| v.2).sum();
        assert!((split - whole).abs() / whole < 1e-9);
    }

    #[test]
    fn opacity_ramp_is_sqrt_capped() {
        assert_eq!(cell_opacity(0.0, 100.0), 0.0);
        assert!((cell_opacity(25.0, 100.0) - MAX_OPACITY * 0.5).abs() < 1e-12);
        assert!((cell_opacity(100.0, 100.0) - MAX_OPACITY).abs() < 1e-12);
        assert_eq!(cell_opacity(1000.0, 100.0), MAX_OPACITY);
    }

    #[test]
    fn single_type_cell_uses_solid_palette_colour() {
        let cell = one_cell(
            &entry(
                "1",
                ActivityType::Run,
                vec![point(52.0, 4.0), point(52.001, 4.001)],
            ),
            10,
        );
        assert_eq!(
            cell.properties.color,
            crate::colors::type_color_hex(&ActivityType::Run)
        );
        assert!(cell.properties.tooltip.starts_with("Run \u{b7} "));
        assert!(cell.properties.opacity > 0.0 && cell.properties.opacity <= MAX_OPACITY);
    }

    #[test]
    fn two_type_mix_interpolates_between_endpoints() {
        let run_walk = bin_entries(
            &[entry(
                "1",
                ActivityType::Run,
                vec![point(52.0, 4.0), point(52.001, 4.001)],
            )],
            10,
            DEFAULT_CELL_PX,
            DEFAULT_SATURATION_DIAGONALS,
            &palette(),
        );
        let run_cell = run_walk.values().next().unwrap();

        // Same track, same cell, half the length: a walk entry added with an
        // equal-length track makes a 50/50 mix that differs from the solid
        // run colour, and a 3:1 split differs from the 50/50 one.
        let half = vec![point(52.0, 4.0), point(52.0005, 4.0005)];
        let mixed = bin_entries(
            &[
                entry("1", ActivityType::Run, half.clone()),
                entry("2", ActivityType::Walk, half),
            ],
            10,
            DEFAULT_CELL_PX,
            DEFAULT_SATURATION_DIAGONALS,
            &palette(),
        );
        let mixed_cell = mixed.values().next().unwrap();

        let unequal = bin_entries(
            &[
                entry(
                    "1",
                    ActivityType::Run,
                    vec![point(52.0, 4.0), point(52.001, 4.001)],
                ),
                entry(
                    "2",
                    ActivityType::Walk,
                    vec![point(52.0, 4.0), point(52.0005, 4.0005)],
                ),
            ],
            10,
            DEFAULT_CELL_PX,
            DEFAULT_SATURATION_DIAGONALS,
            &palette(),
        );
        let unequal_cell = unequal.values().next().unwrap();

        assert_ne!(mixed_cell.properties.color, run_cell.properties.color);
        assert_ne!(unequal_cell.properties.color, mixed_cell.properties.color);
        assert!(
            mixed_cell
                .properties
                .tooltip
                .starts_with("Run 50% / Walk 50%")
        );
        assert!(
            unequal_cell
                .properties
                .tooltip
                .starts_with("Run 67% / Walk 33%")
        );
    }

    #[test]
    fn length_ties_break_by_label_order() {
        let half = vec![point(52.0, 4.0), point(52.0005, 4.0005)];
        let both = bin_entries(
            &[
                entry("1", ActivityType::Run, half.clone()),
                entry("2", ActivityType::Ride, half),
            ],
            10,
            DEFAULT_CELL_PX,
            DEFAULT_SATURATION_DIAGONALS,
            &palette(),
        );
        let cell = both.values().next().unwrap();
        // "Ride" sorts before "Run", so the tie names Ride first.
        assert!(
            cell.properties.tooltip.starts_with("Ride 50% / Run 50%"),
            "{}",
            cell.properties.tooltip
        );
    }

    #[test]
    fn cell_diff_adds_then_goes_quiet_then_removes() {
        let entry_1 = entry(
            "1",
            ActivityType::Run,
            vec![point(52.0, 4.0), point(52.001, 4.001)],
        );
        let mut rendered = IndexMap::new();

        let first = cell_diff(
            &mut rendered,
            std::slice::from_ref(&entry_1),
            10,
            DEFAULT_CELL_PX,
            DEFAULT_SATURATION_DIAGONALS,
            &palette(),
        );
        assert_eq!(first.add.len(), 1);
        assert_eq!(first.change_count(), 1);

        let second = cell_diff(
            &mut rendered,
            std::slice::from_ref(&entry_1),
            10,
            DEFAULT_CELL_PX,
            DEFAULT_SATURATION_DIAGONALS,
            &palette(),
        );
        assert_eq!(second.change_count(), 0);

        let emptied = cell_diff(&mut rendered, &[], 10, DEFAULT_CELL_PX, DEFAULT_SATURATION_DIAGONALS, &palette());
        assert_eq!(emptied.remove.len(), 1);
        assert!(rendered.is_empty());

        let readded = cell_diff(
            &mut rendered,
            &[entry_1],
            10,
            DEFAULT_CELL_PX,
            DEFAULT_SATURATION_DIAGONALS,
            &palette(),
        );
        assert_eq!(readded.add.len(), 1);
    }

    #[test]
    fn changed_type_mix_is_an_update() {
        let mut rendered = IndexMap::new();
        let original = entry(
            "1",
            ActivityType::Run,
            vec![point(52.0, 4.0), point(52.001, 4.001)],
        );
        cell_diff(&mut rendered, &[original], 10, DEFAULT_CELL_PX, DEFAULT_SATURATION_DIAGONALS, &palette());

        let changed = entry(
            "1",
            ActivityType::Ride,
            vec![point(52.0, 4.0), point(52.001, 4.001)],
        );
        let diff = cell_diff(&mut rendered, &[changed], 10, DEFAULT_CELL_PX, DEFAULT_SATURATION_DIAGONALS, &palette());
        assert_eq!(diff.update.len(), 1);
        assert_eq!(diff.update[0].id, rendered.keys().next().unwrap().as_str());
    }

    #[test]
    fn tier_change_re_keys_the_grid() {
        let entry_1 = entry(
            "1",
            ActivityType::Run,
            vec![point(52.0, 4.0), point(52.001, 4.001)],
        );
        let mut rendered = IndexMap::new();
        cell_diff(
            &mut rendered,
            std::slice::from_ref(&entry_1),
            10,
            DEFAULT_CELL_PX,
            DEFAULT_SATURATION_DIAGONALS,
            &palette(),
        );

        let diff = cell_diff(&mut rendered, &[entry_1], 11, DEFAULT_CELL_PX, DEFAULT_SATURATION_DIAGONALS, &palette());
        assert!(!diff.add.is_empty());
        assert!(!diff.remove.is_empty());
        assert!(diff.update.is_empty());
    }

    #[test]
    fn three_type_tooltip_lists_all_shares_but_colour_mixes_top_two() {
        // 2 parts walking, 2 parts running, 1 part riding: the colour must
        // be the same 50/50 walking/running mix as a cell without riding,
        // while the tooltip reports all three shares.
        let walk_run = vec![point(52.0, 4.0), point(52.0005, 4.0005)];
        let ride_half = vec![point(52.0, 4.0), point(52.00025, 4.00025)];
        let with_ride = bin_entries(
            &[
                entry("1", ActivityType::Walk, walk_run.clone()),
                entry("2", ActivityType::Run, walk_run.clone()),
                entry("3", ActivityType::Ride, ride_half),
            ],
            10,
            DEFAULT_CELL_PX,
            DEFAULT_SATURATION_DIAGONALS,
            &palette(),
        )
        .values()
        .next()
        .unwrap()
        .clone();
        let equal_pair = bin_entries(
            &[
                entry("1", ActivityType::Walk, walk_run.clone()),
                entry("2", ActivityType::Run, walk_run),
            ],
            10,
            DEFAULT_CELL_PX,
            DEFAULT_SATURATION_DIAGONALS,
            &palette(),
        )
        .values()
        .next()
        .unwrap()
        .clone();

        assert_eq!(with_ride.properties.color, equal_pair.properties.color);
        assert_eq!(
            with_ride.properties.tooltip,
            "Run 40% / Walk 40% / Ride 20% \u{b7} 0.2 km"
        );
    }

    #[test]
    fn percent_shares_round_to_exactly_one_hundred() {
        // Three equal shares: floors are 33/33/33, the leftover percent
        // goes to the first (tie broken by input order).
        assert_eq!(rounded_percent_shares(&[1.0, 1.0, 1.0], 3.0), vec![34, 33, 33]);
        // A 2:1 split rounds to 67/33.
        assert_eq!(rounded_percent_shares(&[2.0, 1.0], 3.0), vec![67, 33]);
        // A single share is 100.
        assert_eq!(rounded_percent_shares(&[7.0], 7.0), vec![100]);
    }

    #[test]
    fn mix_colors_at_the_ends_return_the_inputs() {
        let run = palette().color_for(&ActivityType::Run);
        let ride = palette().color_for(&ActivityType::Ride);
        assert_eq!(to_hex(&mix_colors(run, ride, 0.0)), to_hex(&run));
        assert_eq!(to_hex(&mix_colors(run, ride, 1.0)), to_hex(&ride));
    }

    #[test]
    fn cell_pixel_size_re_keys_the_grid() {
        let entry_1 = entry(
            "1",
            ActivityType::Run,
            vec![point(52.0, 4.0), point(52.001, 4.001)],
        );
        let mut rendered = IndexMap::new();
        cell_diff(
            &mut rendered,
            std::slice::from_ref(&entry_1),
            10,
            64.0,
            DEFAULT_SATURATION_DIAGONALS,
            &palette(),
        );

        let diff = cell_diff(
            &mut rendered,
            std::slice::from_ref(&entry_1),
            10,
            32.0,
            DEFAULT_SATURATION_DIAGONALS,
            &palette(),
        );
        assert!(!diff.add.is_empty());
        assert!(!diff.remove.is_empty());
        assert!(diff.update.is_empty());
    }

    #[test]
    fn saturation_change_only_updates_values() {
        let entry_1 = entry(
            "1",
            ActivityType::Run,
            vec![point(52.0, 4.0), point(52.001, 4.001)],
        );
        let mut rendered = IndexMap::new();
        cell_diff(
            &mut rendered,
            std::slice::from_ref(&entry_1),
            10,
            DEFAULT_CELL_PX,
            3.0,
            &palette(),
        );

        let diff = cell_diff(
            &mut rendered,
            std::slice::from_ref(&entry_1),
            10,
            DEFAULT_CELL_PX,
            6.0,
            &palette(),
        );
        assert!(diff.add.is_empty() && diff.remove.is_empty());
        assert_eq!(diff.update.len(), 1);
    }

    #[test]
    fn grid_layout_tiles_the_world_exactly() {
        for cell_px in [16.0, 30.0, 64.0, 100.0, 128.0] {
            let (cell, columns) = grid_layout(10, cell_px);
            assert!((cell * columns as f64 - 360.0).abs() < 1e-9);
            // The adjusted cell stays within a fraction of a percent of the
            // requested size, so the on-screen target still holds.
            let requested = cell_size_degrees(10, cell_px);
            assert!((cell - requested).abs() / requested < 0.01);
        }
    }
}
