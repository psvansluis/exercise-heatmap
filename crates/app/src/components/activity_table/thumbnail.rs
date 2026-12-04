//! The Track column's route thumbnail: geometry for turning a domain [`Track`]
//! into an SVG path string inside a fixed view box, and the component that
//! renders it for one activity entry. The geometry is DOM-free and
//! unit-testable on its own.

use std::sync::LazyLock;

use crate::colors::ActivityColors;
use exercise_domain::{ActivityEntry, Track};
use leptos::prelude::*;
use svg::node::Value;
use svg::node::element::path::Data;

/// The map layer's per-type track palette, reused for thumbnail strokes so the
/// table and the map colour activities identically.
static TRACK_COLORS: LazyLock<ActivityColors> = LazyLock::new(ActivityColors::default_palette);

/// The view box thumbnails are drawn in; row rendering and CSS size match it.
pub(super) const VIEWBOX: &str = "0 0 48 32";

/// Width and height matching [`VIEWBOX`].
const VIEWBOX_WIDTH: f64 = 48.0;
const VIEWBOX_HEIGHT: f64 = 32.0;

/// Whitespace kept between the route's extent and the view-box edge so the
/// stroke is not clipped.
const PADDING: f64 = 3.0;

/// Upper bound on vertices per visible route.
const MAX_VERTICES: usize = 48;

/// Coordinate precision in view-box units; two decimals on a 48-unit box is
/// well below the rendered stroke width.
const COORD_DECIMALS: f64 = 100.0;

/// The Track cell for one activity: the route drawn as an inline SVG path in
/// the thumbnail view box, or an empty dashed frame when no route can be drawn
/// — no track, fewer than two valid points, or a zero-extent route.
#[component]
pub(super) fn TrackThumbnail(entry: ActivityEntry) -> impl IntoView {
    match entry.track.as_ref().and_then(track_thumbnail_path) {
        Some(path) => {
            let stroke = TRACK_COLORS.hex_for(&entry.activity.activity_type);
            view! {
                <svg class="track-thumb" viewBox=VIEWBOX role="img" aria-label="Route preview">
                    <path d=path stroke=stroke />
                </svg>
            }
            .into_any()
        }
        None => view! {
            <svg
                class="track-thumb track-thumb-empty"
                viewBox=VIEWBOX
                role="img"
                aria-label="No route preview"
            >
                <rect x="1.5" y="1.5" width="45" height="29" rx="5" />
            </svg>
        }
        .into_any(),
    }
}

/// The SVG `d` attribute for the route thumbnail, or `None` when no route can
/// be drawn: fewer than two valid points, or a zero-extent track (every valid
/// point at one spot).
///
/// Steps: filter to valid points (domain rule), evenly downsample to at most
/// [`MAX_VERTICES`], normalize around the track's bounding-box centre (domain
/// rule, over all valid points) with latitude inverted for screen coordinates,
/// then scale uniformly so the route's aspect ratio is preserved and the result
/// is centred in the padded view box. A degenerate axis (perfectly straight
/// line) renders as a centred line of full length on the other axis. Because
/// the extent spans the whole track while the drawn path is downsampled, a
/// downsampled-away extreme point leaves the route a hair inside the padding.
pub(super) fn track_thumbnail_path(track: &Track) -> Option<String> {
    let sampled = downsample(track.valid_points().collect::<Vec<_>>());
    let (Some(_first), Some(_second)) = (sampled.first(), sampled.get(1)) else {
        return None;
    };
    let bounds = track.bounding_box()?;

    let (min_lon, max_lon) = (bounds.southwest.longitude, bounds.northeast.longitude);
    let (min_lat, max_lat) = (bounds.southwest.latitude, bounds.northeast.latitude);

    let half_span_lon = (max_lon - min_lon) / 2.0;
    let half_span_lat = (max_lat - min_lat) / 2.0;
    if half_span_lon <= 0.0 && half_span_lat <= 0.0 {
        return None;
    }

    // Uniform scale from degrees to view-box units. A zero span on one axis
    // contributes no ratio constraint, so the other axis fills the box.
    let content_width = VIEWBOX_WIDTH - 2.0 * PADDING;
    let content_height = VIEWBOX_HEIGHT - 2.0 * PADDING;
    let scale_lon = (half_span_lon > 0.0).then(|| content_width / (2.0 * half_span_lon));
    let scale_lat = (half_span_lat > 0.0).then(|| content_height / (2.0 * half_span_lat));
    let scale = match (scale_lon, scale_lat) {
        (Some(a), Some(b)) => a.min(b),
        (Some(a), None) | (None, Some(a)) => a,
        (None, None) => return None,
    };

    let center_lon = (min_lon + max_lon) / 2.0;
    let center_lat = (min_lat + max_lat) / 2.0;
    let center_x = VIEWBOX_WIDTH / 2.0;
    let center_y = VIEWBOX_HEIGHT / 2.0;

    let mut data = Data::new();
    for (index, point) in sampled.iter().enumerate() {
        let x = round_coord(center_x + (point.coordinate.longitude - center_lon) * scale);
        // Invert latitude: larger latitude is further north, further up.
        let y = round_coord(center_y - (point.coordinate.latitude - center_lat) * scale);
        data = if index == 0 {
            data.move_to((x, y))
        } else {
            data.line_to((x, y))
        };
    }
    Some(Value::from(data).to_string())
}

/// Evenly samples `points` down to at most [`MAX_VERTICES`], always keeping
/// the first and last point. Fewer points pass through unchanged.
fn downsample(points: Vec<&exercise_domain::TrackPoint>) -> Vec<&exercise_domain::TrackPoint> {
    if points.len() <= MAX_VERTICES {
        return points;
    }
    let last_index = points.len() - 1;
    let step = last_index as f64 / (MAX_VERTICES - 1) as f64;
    (0..MAX_VERTICES)
        .map(|i| (i as f64 * step).round() as usize)
        .filter_map(|index| points.get(index).copied())
        .collect()
}

/// Rounds a coordinate to two decimals in view-box units; below the rendered
/// stroke width on a 48-unit box, but keeps path strings short.
fn round_coord(value: f64) -> f64 {
    (value * COORD_DECIMALS).round() / COORD_DECIMALS
}

#[cfg(test)]
mod tests {
    use super::*;
    use exercise_domain::{ActivityId, Coordinate, TrackPoint};

    fn track(points: Vec<(f64, f64)>) -> Track {
        Track {
            activity_id: ActivityId("test".into()),
            points: points
                .into_iter()
                .map(|(latitude, longitude)| TrackPoint {
                    coordinate: Coordinate::new(longitude, latitude),
                    timestamp: None,
                })
                .collect(),
        }
    }

    fn coords(path: &str) -> Vec<(f64, f64)> {
        path.split(['M', 'L'])
            .filter(|segment| !segment.is_empty())
            .map(|segment| {
                let (x, y) = segment.trim().split_once(',').expect("x,y pair");
                (x.parse().expect("x"), y.parse().expect("y"))
            })
            .collect()
    }

    #[test]
    fn fewer_than_two_valid_points_yields_none() {
        assert_eq!(track_thumbnail_path(&track(vec![])), None);
        assert_eq!(track_thumbnail_path(&track(vec![(52.37, 4.89)])), None);
        assert_eq!(track_thumbnail_path(&track(vec![(91.0, 4.89)])), None);
    }

    #[test]
    fn invalid_points_are_discarded_before_drawing() {
        let mut points = vec![(f64::NAN, 4.89), (200.0, 4.90)];
        points.push((52.37, 4.91));
        points.push((52.42, 4.95));

        let path = track_thumbnail_path(&track(points)).expect("drawable");
        assert_eq!(coords(&path).len(), 2);
    }

    #[test]
    fn zero_extent_track_yields_none() {
        assert_eq!(track_thumbnail_path(&track(vec![(52.37, 4.89); 3])), None);
    }

    #[test]
    fn straight_lines_render_as_centred_full_length_lines() {
        let vertical: Vec<(f64, f64)> = (0..10).map(|i| (52.0 + i as f64 * 0.1, 4.89)).collect();
        let path = track_thumbnail_path(&track(vertical)).expect("drawable");
        let points = coords(&path);
        assert!(points.iter().all(|(x, _)| (x - 24.0).abs() < 0.01));
        let ys: Vec<f64> = points.iter().map(|(_, y)| *y).collect();
        assert!(*ys.first().expect("first") > *ys.last().expect("last"));

        let horizontal: Vec<(f64, f64)> = (0..10).map(|i| (52.37, 4.0 + i as f64 * 0.1)).collect();
        let path = track_thumbnail_path(&track(horizontal)).expect("drawable");
        let points = coords(&path);
        assert!(points.iter().all(|(_, y)| (y - 16.0).abs() < 0.01));
    }

    #[test]
    fn latitude_is_inverted_so_north_is_up() {
        let path = track_thumbnail_path(&track(vec![(52.0, 4.0), (53.0, 4.0)])).expect("drawable");
        let points = coords(&path);
        assert!(
            points[0].1 > points[1].1,
            "higher latitude must map to smaller y"
        );
    }

    #[test]
    fn wide_and_tall_routes_share_the_same_box_with_aspect_preserved() {
        // 4:1 wide route.
        let wide = track(vec![(52.0, 4.0), (52.0, 5.0)]);
        let wide_path = track_thumbnail_path(&wide).expect("drawable");
        let wide_points = coords(&wide_path);
        let wide_dx = wide_points[1].0 - wide_points[0].0;

        // 1:4 tall route, same degree span.
        let tall = track(vec![(52.0, 4.0), (53.0, 4.0)]);
        let tall_path = track_thumbnail_path(&tall).expect("drawable");
        let tall_points = coords(&tall_path);
        let tall_dy = tall_points[0].1 - tall_points[1].1;

        assert!(
            (wide_dx - 42.0).abs() < 0.05,
            "wide route fills the width: {wide_dx}"
        );
        assert!(
            (tall_dy - 26.0).abs() < 0.05,
            "tall route fills the height: {tall_dy}"
        );
        // Aspect: the tall route's horizontal extent collapses to the centre.
        assert!((tall_points[0].0 - 24.0).abs() < 0.01);
    }

    #[test]
    fn long_track_is_downsampled_to_at_most_max_vertices() {
        let long: Vec<(f64, f64)> = (0..2_000)
            .map(|i| (52.0 + (i % 50) as f64 * 0.001, 4.0 + i as f64 * 0.001))
            .collect();
        let path = track_thumbnail_path(&track(long)).expect("drawable");
        assert!(coords(&path).len() <= MAX_VERTICES);
    }

    #[test]
    fn downsample_keeps_first_and_last_points() {
        let points: Vec<TrackPoint> = (0..100)
            .map(|i| TrackPoint {
                coordinate: Coordinate::new(4.0, 52.0 + i as f64 * 0.01),
                timestamp: None,
            })
            .collect();
        let sampled = downsample(points.iter().collect());
        assert!(sampled.len() <= MAX_VERTICES);
        assert_eq!(sampled.first().unwrap().coordinate.latitude, 52.0);
        assert_eq!(sampled.last().unwrap().coordinate.latitude, 52.99);
    }
}
