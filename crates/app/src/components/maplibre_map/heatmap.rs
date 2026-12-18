//! Cell-aggregated activity heatmap (PLAN.md section 8): track length is
//! binned into a zoom-tiered square grid, each cell is coloured by the Oklab
//! mix of its two most frequent activity types, and its opacity scales with
//! the total length it contains. Pure computation; `super::adapter` ships
//! the resulting diff to the JS bridge.

use color::{Oklab, Srgb};
use exercise_domain::{ActivityEntry, ActivityType, BoundingBox, Coordinate, TrackPoint};
use indexmap::IndexMap;
use serde::Serialize;

use super::geojson::{LngLatLike, activity_type_label};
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
    coordinates: Vec<Vec<LngLatLike>>,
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

/// The rectangular grid that bins activities: square cells of
/// `cell_width_degrees` on a side, `columns` of them around the equator so
/// the grid tiles 360° exactly. Internal to the heatmap computation; only
/// [`HeatmapCell`] crosses to the JS bridge.
struct Grid {
    cell_width_degrees: f64,
    columns: i64,
}

impl Grid {
    /// Actual grid geometry for a `cell_px` target: the column count is
    /// rounded so the grid tiles 360° exactly, and the resulting cell width
    /// is `360 / columns` — within a fraction of a percent of the request.
    fn layout(tier: i32, cell_px: f64) -> Self {
        let columns = (360.0 / cell_size_degrees(tier, cell_px)).round().max(1.0) as i64;
        Self {
            cell_width_degrees: 360.0 / columns as f64,
            columns,
        }
    }

    /// Wraps a grid column into `[-columns/2, columns/2)`, mapping longitudes
    /// beyond ±180 (from antimeridian-unwrapped segments) back onto the grid.
    fn wrap_column(&self, column: i64) -> i64 {
        (column + self.columns / 2).rem_euclid(self.columns) - self.columns / 2
    }

    /// Bounding corners of the cell at `index`.
    fn bounds(&self, index: CellIndex) -> BoundingBox {
        let west = index.column as f64 * self.cell_width_degrees;
        let south = (index.row as f64 * self.cell_width_degrees).clamp(-90.0, 90.0);
        let north = ((index.row as f64 + 1.0) * self.cell_width_degrees).clamp(-90.0, 90.0);
        let east = west + self.cell_width_degrees;
        BoundingBox {
            southwest: Coordinate::new(west, south),
            northeast: Coordinate::new(east, north),
        }
    }

    /// Physical diagonal of the cell row in metres at its own latitude: the
    /// north–south side is fixed, the east–west side shrinks with the cosine
    /// of the latitude, so saturation follows the cell's real ground area.
    fn diagonal_meters(&self, row: i64) -> f64 {
        let center_latitude = ((row as f64 + 0.5) * self.cell_width_degrees)
            .clamp(-90.0, 90.0)
            .to_radians();
        let north_south = self.cell_width_degrees * METERS_PER_DEGREE;
        let east_west = north_south * center_latitude.cos();
        (north_south * north_south + east_west * east_west).sqrt()
    }
}

/// A cell's position in the grid: its column (longitude) and row (latitude).
/// Keys the rendered-cell state on the Rust side; feature id strings are
/// derived via [`CellIndex::id`] only when a diff crosses to MapLibre.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct CellIndex {
    column: i64,
    row: i64,
}

impl CellIndex {
    /// MapLibre feature id for the cell, `"column:row"`.
    pub(crate) fn id(self) -> String {
        format!("{}:{}", self.column, self.row)
    }
}

/// Closed GeoJSON polygon ring of `bounds` as `(longitude, latitude)` pairs.
///
/// Cell corners always lie in `[-180, 180]` because the column count divides
/// 360° exactly, so no longitude wrapping is needed here. A cell straddling
/// the antimeridian accumulates the length on both sides but its polygon
/// covers only the western side — a sliver-sized artifact at one meridian.
fn geojson_ring(bounds: &BoundingBox) -> Vec<LngLatLike> {
    let west = bounds.southwest.longitude;
    let south = bounds.southwest.latitude;
    let east = bounds.northeast.longitude;
    let north = bounds.northeast.latitude;
    vec![
        [west, south],
        [east, south],
        [east, north],
        [west, north],
        [west, south],
    ]
}

/// Reduces the cells computed from `entries` against the set currently
/// rendered on the map (grid index to cell), producing the smallest source
/// update, and records the new state in `rendered`. Feature ids are
/// materialized from [`CellIndex::id`] only here, at the boundary to
/// MapLibre. A tier, cell-size, or saturation change re-keys or re-values
/// the grid, surfacing as the corresponding diff.
pub(crate) fn cell_diff(
    rendered: &mut IndexMap<CellIndex, HeatmapCell>,
    entries: &[ActivityEntry],
    tier: i32,
    cell_px: f64,
    saturation_diagonals: f64,
    colors: &ActivityColors,
) -> HeatmapDiff {
    let current = bin_entries(entries, tier, cell_px, saturation_diagonals, colors);
    let mut diff = HeatmapDiff::default();

    for (index, cell) in &current {
        match rendered.get(index) {
            // Unchanged: keep it, serialize nothing.
            Some(previous) if previous == cell => {}
            Some(_) => {
                diff.update.push(HeatmapCellUpdate {
                    id: index.id(),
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
        .filter(|index| !current.contains_key(*index))
        .map(|index| index.id())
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
) -> IndexMap<CellIndex, HeatmapCell> {
    let grid = Grid::layout(tier, cell_px);
    let mut totals: IndexMap<CellIndex, IndexMap<ActivityType, f64>> = IndexMap::new();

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
                &grid,
                &mut |index, length| {
                    let wrapped = CellIndex {
                        column: grid.wrap_column(index.column),
                        row: index.row,
                    };
                    totals
                        .entry(wrapped)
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
        .map(|(index, lengths)| {
            (
                index,
                build_cell(index, &grid, saturation_diagonals, lengths, colors),
            )
        })
        .collect()
}

/// One activity type's presence in a cell, with its display label.
struct RankedType {
    label: String,
    activity_type: ActivityType,
    length: f64,
}

/// The activity types in a cell ranked by length, longest first. Ties break
/// by label so a cell's colour and tooltip are stable across recomputes
/// (PLAN.md §8).
fn rank_types(lengths: &IndexMap<ActivityType, f64>) -> Vec<RankedType> {
    let mut ranked: Vec<RankedType> = lengths
        .iter()
        .map(|(activity_type, length)| RankedType {
            label: activity_type_label(activity_type),
            activity_type: activity_type.clone(),
            length: *length,
        })
        .collect();
    ranked.sort_by(|a, b| {
        b.length
            .total_cmp(&a.length)
            .then_with(|| a.label.cmp(&b.label))
    });
    ranked
}

/// Hex colour for the cell: the palette colours of the top two types mixed
/// in Oklab at their ratio within the pair, so a third type shifts neither
/// hue nor mix; a single-type cell gets the solid palette colour.
fn cell_color(ranked: &[RankedType], colors: &ActivityColors) -> String {
    let (top, rest) = ranked.split_first().expect("cells have at least one type");
    match rest.first() {
        Some(second) => to_hex(&mix_colors(
            colors.color_for(&top.activity_type),
            colors.color_for(&second.activity_type),
            (second.length / (top.length + second.length)) as f32,
        )),
        None => to_hex(&colors.color_for(&top.activity_type)),
    }
}

/// Hover text: every type's share of the cell (largest-remainder-rounded to
/// 100%, longest first), then the total in kilometres.
fn cell_tooltip(ranked: &[RankedType], total: f64) -> String {
    let (top, rest) = ranked.split_first().expect("cells have at least one type");
    if rest.is_empty() {
        return format!("{} \u{b7} {:.1} km", top.label, total / 1000.0);
    }
    let lengths_desc: Vec<f64> = ranked.iter().map(|ranked| ranked.length).collect();
    let shares = rounded_percent_shares(&lengths_desc, total);
    let parts = std::iter::once(format!("{} {}%", top.label, shares[0]))
        .chain(
            rest.iter()
                .zip(shares[1..].iter())
                .map(|(ranked, share)| format!("{} {}%", ranked.label, share)),
        )
        .collect::<Vec<_>>()
        .join(" / ");
    format!("{parts} \u{b7} {:.1} km", total / 1000.0)
}

fn build_cell(
    index: CellIndex,
    grid: &Grid,
    saturation_diagonals: f64,
    lengths: IndexMap<ActivityType, f64>,
    colors: &ActivityColors,
) -> HeatmapCell {
    let total: f64 = lengths.values().sum();
    let ranked = rank_types(&lengths);

    // The colour always mixes only the top two types at their ratio within
    // the pair, so a third type shifts neither hue nor mix; the tooltip,
    // in contrast, reports every type's share of the cell.
    let color = cell_color(&ranked, colors);
    let tooltip = cell_tooltip(&ranked, total);

    let saturation = saturation_diagonals * grid.diagonal_meters(index.row);
    let opacity = cell_opacity(total, saturation);

    HeatmapCell {
        r#type: "Feature",
        id: index.id(),
        geometry: HeatmapPolygon {
            r#type: "Polygon",
            coordinates: vec![geojson_ring(&grid.bounds(index))],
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
    let raw: Vec<f64> = lengths
        .iter()
        .map(|length| length / total * 100.0)
        .collect();
    let mut shares: Vec<i64> = raw.iter().map(|share| share.floor() as i64).collect();
    let mut remainder = 100 - shares.iter().sum::<i64>();
    let mut order: Vec<usize> = (0..raw.len()).collect();
    order.sort_by(|a, b| (raw[*b] - shares[*b] as f64).total_cmp(&(raw[*a] - shares[*a] as f64)));
    for index in order {
        if remainder <= 0 {
            break;
        }
        shares[index] += 1;
        remainder -= 1;
    }
    shares
}

/// Mixes two colours in Oklab at `t` (0 → `a`, 1 → `b`). sRGB midpoints of
/// near-complementary palette hues (walk teal, run orange) go muddy; Oklab
/// keeps blends vivid and intentional (PLAN.md §8).
fn mix_colors(a: TrackColor, b: TrackColor, t: f32) -> TrackColor {
    a.convert::<Oklab>()
        .lerp_rect(b.convert::<Oklab>(), t)
        .convert::<Srgb>()
}

/// `-1`, `0`, or `1`: the direction a change of `d` moves along an axis.
fn step_direction(d: f64) -> i64 {
    if d > 0.0 {
        1
    } else if d < 0.0 {
        -1
    } else {
        0
    }
}

/// The fraction of a segment consumed per cell crossed along one axis, when
/// the axis changes by `d` over the whole segment and cells are `cell`
/// degrees wide. Zero movement never crosses a boundary, so the fraction is
/// infinite.
fn fraction_per_cell(d: f64, cell: f64) -> f64 {
    if d != 0.0 {
        cell / d.abs()
    } else {
        f64::INFINITY
    }
}

/// The fraction of a segment at which it first crosses a cell boundary along
/// one axis, starting at `start` (degrees) inside cell `index`. Moving
/// forward it exits through the cell's far edge; backward, through its near
/// edge. Zero movement never crosses, so the fraction is infinite.
fn fraction_at_first_boundary(start: f64, d: f64, index: i64, cell: f64) -> f64 {
    let boundary = if d > 0.0 {
        (index + 1) as f64 * cell
    } else if d < 0.0 {
        index as f64 * cell
    } else {
        return f64::INFINITY;
    };
    (boundary - start) / d
}

/// Walks the segment `a → b` across the grid (Amanatides–Woo traversal) and
/// splits its geodesic length at cell boundaries, calling `visit(index,
/// length)` once per crossed cell.
///
/// Why this traversal: attributing a whole segment to the cell of its
/// midpoint visibly misplaces kilometre-scale cycling segments, and clipping
/// against every cell of the segment's bounding box rescans mostly-uncrossed
/// cells and re-opens clipping edge cases (segments on shared boundaries
/// counted twice, corner grazes). The walk visits exactly the crossed cells,
/// once each, so the pieces provably partition the segment — asserted by the
/// sum-to-whole tests below.
///
/// Longitudes are unwrapped first (via [`Coordinate::longitude_delta`]), so
/// a dateline-crossing segment proceeds monotonically and the visited
/// column may lie outside the grid; the caller wraps it for accumulation.
fn walk_segment(
    a: &Coordinate,
    b: &Coordinate,
    grid: &Grid,
    visit: &mut impl FnMut(CellIndex, f64),
) {
    let cell = grid.cell_width_degrees;
    let lon0 = a.longitude;
    let lat0 = a.latitude;

    // Unwrap the antimeridian: place `b`'s longitude within 180° of `a`'s,
    // so the walk proceeds monotonically across the ±180 seam. The endpoint
    // may leave the valid range; linear_interpolation documents this.
    let unwrapped_end = Coordinate::new(lon0 + a.longitude_delta(b), b.latitude);

    let mut column = (lon0 / cell).floor() as i64;
    let mut row = (lat0 / cell).floor() as i64;

    let dx = unwrapped_end.longitude - lon0;
    let dy = unwrapped_end.latitude - lat0;
    let step_x = step_direction(dx);
    let step_y = step_direction(dy);
    // Fraction of the segment (0 = at `a`, 1 = at `b`) consumed per cell
    // crossed along each axis.
    let dt_x = fraction_per_cell(dx, cell);
    let dt_y = fraction_per_cell(dy, cell);
    // Fraction at which each axis first crosses a cell boundary.
    let mut t_x = fraction_at_first_boundary(lon0, dx, column, cell);
    let mut t_y = fraction_at_first_boundary(lat0, dy, row, cell);

    let mut t_prev = 0.0;
    loop {
        let t_next = t_x.min(t_y).min(1.0);
        // The sub-segment between the previous and next boundary crossings,
        // located by the fraction of the way along the segment (t = 0 at
        // `a`, 1 at `b`).
        let length = a
            .linear_interpolation(&unwrapped_end, t_prev)
            .distance_meters(&a.linear_interpolation(&unwrapped_end, t_next));
        if length > 0.0 {
            visit(CellIndex { column, row }, length);
        }
        if t_next >= 1.0 {
            break;
        }
        if t_x < t_y {
            column += step_x;
            t_x += dt_x;
        } else {
            row += step_y;
            t_y += dt_y;
        }
        t_prev = t_next;
    }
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
        let grid = Grid::layout(10, DEFAULT_CELL_PX);
        let mut visits = Vec::new();
        walk_segment(
            &Coordinate::new(4.0, 52.0),
            &Coordinate::new(
                4.0 + grid.cell_width_degrees / 10.0,
                52.0 + grid.cell_width_degrees / 10.0,
            ),
            &grid,
            &mut |index, length| visits.push((index, length)),
        );
        assert_eq!(visits.len(), 1);
        assert!(visits[0].1 > 0.0);
    }

    #[test]
    fn segment_crossing_a_boundary_splits_across_cells() {
        let grid = Grid::layout(10, DEFAULT_CELL_PX);
        let cell = grid.cell_width_degrees;
        // Horizontal segment along the equator, from the middle of one cell
        // to the middle of the neighbouring cell: two visits, lengths that
        // sum to the whole segment.
        let mut visits = Vec::new();
        walk_segment(
            &Coordinate::new(cell * 0.5, 0.0),
            &Coordinate::new(cell * 1.5, 0.0),
            &grid,
            &mut |index, length| visits.push((index, length)),
        );
        assert_eq!(visits.len(), 2);
        assert_eq!(visits[0].0.column + 1, visits[1].0.column);
        assert_eq!(visits[0].0.row, visits[1].0.row);
        let whole =
            Coordinate::new(cell * 0.5, 0.0).distance_meters(&Coordinate::new(cell * 1.5, 0.0));
        let split: f64 = visits.iter().map(|v| v.1).sum();
        assert!((split - whole).abs() / whole < 1e-9);
        for (index, length) in &visits {
            assert!(
                (*length - whole / 2.0).abs() / whole < 1e-9,
                "uneven split at column {}",
                index.column
            );
        }
    }

    #[test]
    fn dateline_crossing_wraps_onto_both_edge_columns() {
        let grid = Grid {
            cell_width_degrees: 0.02,
            columns: (360.0 / 0.02f64).round() as i64,
        };
        let mut visits = Vec::new();
        walk_segment(
            &Coordinate::new(179.99, 0.0),
            &Coordinate::new(-179.99, 0.0),
            &grid,
            &mut |index, length| {
                visits.push((
                    CellIndex {
                        column: grid.wrap_column(index.column),
                        row: index.row,
                    },
                    length,
                ))
            },
        );
        let ids: Vec<String> = visits.iter().map(|(index, _)| index.id()).collect();
        assert!(
            ids.contains(
                &CellIndex {
                    column: 8999,
                    row: 0
                }
                .id()
            ),
            "{ids:?}"
        );
        assert!(
            ids.contains(
                &CellIndex {
                    column: -9000,
                    row: 0
                }
                .id()
            ),
            "{ids:?}"
        );
        let whole = Coordinate::new(179.99, 0.0).distance_meters(&Coordinate::new(-179.99, 0.0));
        let split: f64 = visits.iter().map(|v| v.1).sum();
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

        let emptied = cell_diff(
            &mut rendered,
            &[],
            10,
            DEFAULT_CELL_PX,
            DEFAULT_SATURATION_DIAGONALS,
            &palette(),
        );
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
        cell_diff(
            &mut rendered,
            &[original],
            10,
            DEFAULT_CELL_PX,
            DEFAULT_SATURATION_DIAGONALS,
            &palette(),
        );

        let changed = entry(
            "1",
            ActivityType::Ride,
            vec![point(52.0, 4.0), point(52.001, 4.001)],
        );
        let diff = cell_diff(
            &mut rendered,
            &[changed],
            10,
            DEFAULT_CELL_PX,
            DEFAULT_SATURATION_DIAGONALS,
            &palette(),
        );
        assert_eq!(diff.update.len(), 1);
        assert_eq!(diff.update[0].id, rendered.keys().next().unwrap().id());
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

        let diff = cell_diff(
            &mut rendered,
            &[entry_1],
            11,
            DEFAULT_CELL_PX,
            DEFAULT_SATURATION_DIAGONALS,
            &palette(),
        );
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
        assert_eq!(
            rounded_percent_shares(&[1.0, 1.0, 1.0], 3.0),
            vec![34, 33, 33]
        );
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
            let grid = Grid::layout(10, cell_px);
            assert!((grid.cell_width_degrees * grid.columns as f64 - 360.0).abs() < 1e-9);
            // The adjusted cell stays within a fraction of a percent of the
            // requested size, so the on-screen target still holds.
            let requested = cell_size_degrees(10, cell_px);
            assert!((grid.cell_width_degrees - requested).abs() / requested < 0.01);
        }
    }
}
