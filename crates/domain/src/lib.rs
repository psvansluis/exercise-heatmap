//! Provider-independent types shared by import, storage, and analysis.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// An optional inclusive pair of bounds, e.g. the observed span of a numeric
/// property or a selected filter range. `Default` (both ends `None`) is the
/// empty, unbounded span.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bounds<T> {
    pub min: Option<T>,
    pub max: Option<T>,
}

impl<T: PartialOrd> Bounds<T> {
    pub fn min(&self) -> &Option<T> {
        &self.min
    }

    pub fn max(&self) -> &Option<T> {
        &self.max
    }

    /// Whether either end is set.
    pub fn is_active(&self) -> bool {
        self.min.is_some() || self.max.is_some()
    }

    /// Whether `value` lies within both ends; unset ends pass everything.
    pub fn contains(&self, value: &T) -> bool {
        self.min.as_ref().map_or(true, |min| *value >= *min)
            && self.max.as_ref().map_or(true, |max| *value <= *max)
    }

    /// Whether these bounds admit an optional `value`. Inactive bounds admit
    /// everything; active bounds exclude values that are missing entirely.
    pub fn admits(&self, value: &Option<T>) -> bool {
        if !self.is_active() {
            return true;
        }
        value.as_ref().map_or(false, |value| self.contains(value))
    }
}

impl<T: PartialOrd + Clone> FromIterator<T> for Bounds<T> {
    fn from_iter<I: IntoIterator<Item = T>>(values: I) -> Self {
        let mut values = values.into_iter();
        let Some(first) = values.next() else {
            return Self {
                min: None,
                max: None,
            };
        };
        let (mut min, mut max) = (first.clone(), first);
        values.for_each(|value| {
            if value < min {
                min = value.clone();
            }
            if value > max {
                max = value;
            }
        });
        Self {
            min: Some(min),
            max: Some(max),
        }
    }
}

/// Application-owned identity for an activity.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ActivityId(pub String);

/// Origin of a canonical activity record.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ActivitySource {
    StravaArchive,
    ImportedFile,
    Backup,
}

/// A normalized activity category, preserving provider values not yet mapped.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ActivityType {
    Run,
    Walk,
    Ride,
    Swim,
    Other(String),
}

/// Coarse activity kind for grouping and filtering. All `ActivityType::Other`
/// values, however their provider labels them, collapse into one category.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ActivityCategory {
    Run,
    Walk,
    Ride,
    Swim,
    Other,
}

impl ActivityType {
    pub fn category(&self) -> ActivityCategory {
        match self {
            ActivityType::Run => ActivityCategory::Run,
            ActivityType::Walk => ActivityCategory::Walk,
            ActivityType::Ride => ActivityCategory::Ride,
            ActivityType::Swim => ActivityCategory::Swim,
            ActivityType::Other(_) => ActivityCategory::Other,
        }
    }
}

/// The geographic extent of a set of coordinates, given by its southwest and
/// northeast corners in degrees — the `(min, max)` diagonal, matching GeoJSON
/// bbox order and MapLibre's `LngLatBounds`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct BoundingBox {
    /// Minimum longitude and latitude of the extent.
    pub southwest: Coordinate,
    /// Maximum longitude and latitude of the extent.
    pub northeast: Coordinate,
}

impl BoundingBox {
    /// The point halfway between the corners along the shorter longitude
    /// arc — the natural normalization center.
    pub fn center(&self) -> Coordinate {
        self.southwest.halfway(&self.northeast)
    }

    /// East–west extent in degrees.
    pub fn width(&self) -> f64 {
        self.northeast.longitude - self.southwest.longitude
    }

    /// North–south extent in degrees.
    pub fn height(&self) -> f64 {
        self.northeast.latitude - self.southwest.latitude
    }
}

/// Canonical activity metadata. Distances are metres and durations are seconds.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Activity {
    pub id: ActivityId,
    pub source: ActivitySource,
    pub source_id: Option<String>,
    pub name: Option<String>,
    pub activity_type: ActivityType,
    pub started_at: Option<DateTime<Utc>>,
    /// Wall-clock time including pauses, when available.
    pub elapsed_duration_seconds: Option<f64>,
    /// Timer-active time excluding pauses, when available.
    pub timer_duration_seconds: Option<f64>,
    pub distance_meters: Option<f64>,
}

/// Ordered GPS track associated with an activity.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Track {
    pub activity_id: ActivityId,
    pub points: Vec<TrackPoint>,
}

impl Track {
    /// The points whose coordinates pass [`TrackPoint::has_valid_coordinates`],
    /// in track order. Presentation code uses this so the validity rule lives
    /// in exactly one place.
    pub fn valid_points(&self) -> impl Iterator<Item = &TrackPoint> {
        self.points.iter().filter(|p| p.has_valid_coordinates())
    }

    /// The center of the track's extent (see [`Track::bounding_box`]) — the
    /// natural "jump here" location for map views, unlike the first point,
    /// which sits at one end of the route. `None` when the track has no
    /// valid points.
    pub fn center(&self) -> Option<Coordinate> {
        self.bounding_box().map(|bounds| bounds.center())
    }

    /// The extent of the track's valid points, southwest to northeast.
    /// `None` when the track has no valid points.
    pub fn bounding_box(&self) -> Option<BoundingBox> {
        let mut valid = self.valid_points();
        let first = valid.next()?.coordinate;
        let (min_lon, max_lon, min_lat, max_lat) = valid.fold(
            (
                first.longitude,
                first.longitude,
                first.latitude,
                first.latitude,
            ),
            |(min_lon, max_lon, min_lat, max_lat), p| {
                let c = p.coordinate;
                (
                    min_lon.min(c.longitude),
                    max_lon.max(c.longitude),
                    min_lat.min(c.latitude),
                    max_lat.max(c.latitude),
                )
            },
        );
        Some(BoundingBox {
            southwest: Coordinate::new(min_lon, min_lat),
            northeast: Coordinate::new(max_lon, max_lat),
        })
    }
}

/// An activity record together with its optional GPS track.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ActivityEntry {
    pub activity: Activity,
    pub track: Option<Track>,
}

impl ActivityEntry {
    pub fn new(activity: Activity, track: Option<Track>) -> Self {
        Self { activity, track }
    }

    /// Whether this entry has a GPS track and can be included on a map.
    pub fn can_include_on_map(&self) -> bool {
        self.track.is_some()
    }

    pub fn is_completed(&self) -> bool {
        self.can_include_on_map()
            && (self.activity.elapsed_duration_seconds.is_some()
                || self.activity.timer_duration_seconds.is_some())
    }
}

/// A geographic coordinate pair in degrees: longitude (east-positive) and
/// latitude (north-positive). Construct through [`Coordinate::new`] so the
/// axis order is explicit at every call site; map/GeoJSON consumers take the
/// `[longitude, latitude]` array via [`Coordinate::to_array`].
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Coordinate {
    pub longitude: f64,
    pub latitude: f64,
}

impl Coordinate {
    pub const fn new(longitude: f64, latitude: f64) -> Self {
        Self {
            longitude,
            latitude,
        }
    }

    /// Whether the coordinate is finite and within the legal geographic
    /// ranges.
    pub fn is_valid(&self) -> bool {
        self.latitude.is_finite()
            && (-90.0..=90.0).contains(&self.latitude)
            && self.longitude.is_finite()
            && (-180.0..=180.0).contains(&self.longitude)
    }

    /// The `[longitude, latitude]` array order used by GeoJSON and MapLibre.
    pub fn to_array(self) -> [f64; 2] {
        [self.longitude, self.latitude]
    }

    /// The coordinate halfway to `other`: longitude along the shorter arc, so
    /// pairs that straddle the antimeridian (e.g. `-179` and `179`) meet near
    /// ±180 instead of falling back onto Greenwich, latitude as the
    /// arithmetic mean. The resulting longitude is normalized to
    /// `[-180, 180)`; symmetric in its arguments.
    pub fn halfway(&self, other: &Self) -> Self {
        Self::new(
            Self::wrap_longitude(self.longitude + self.longitude_delta(other) / 2.0),
            (self.latitude + other.latitude) / 2.0,
        )
    }

    /// The signed longitude difference `other - self` in degrees, taking the
    /// shorter direction around the globe: a `+359` gap is reported as `-1`.
    fn longitude_delta(&self, other: &Self) -> f64 {
        let delta = (other.longitude - self.longitude).rem_euclid(360.0);
        if delta > 180.0 {
            delta - 360.0
        } else {
            delta
        }
    }

    /// Normalizes a longitude to `[-180, 180)`: `180` wraps to `-180`.
    fn wrap_longitude(longitude: f64) -> f64 {
        (longitude + 180.0).rem_euclid(360.0) - 180.0
    }
}

/// A single GPS sample: a coordinate and when it was recorded.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct TrackPoint {
    pub coordinate: Coordinate,
    pub timestamp: Option<DateTime<Utc>>,
}

impl TrackPoint {
    /// Whether coordinates are finite and within the legal geographic ranges.
    pub fn has_valid_coordinates(&self) -> bool {
        self.coordinate.is_valid()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_activity(elapsed: Option<f64>, timer: Option<f64>) -> Activity {
        Activity {
            id: ActivityId("test-1".into()),
            source: ActivitySource::ImportedFile,
            source_id: None,
            name: Some("Test Run".into()),
            activity_type: ActivityType::Run,
            started_at: None,
            elapsed_duration_seconds: elapsed,
            timer_duration_seconds: timer,
            distance_meters: Some(5000.0),
        }
    }

    fn sample_track() -> Track {
        Track {
            activity_id: ActivityId("test-1".into()),
            points: vec![TrackPoint {
                coordinate: Coordinate::new(4.89, 52.37),
                timestamp: None,
            }],
        }
    }

    #[test]
    fn activity_without_track_defaults_to_off_and_cannot_be_included() {
        let activity = sample_activity(Some(1200.0), Some(1100.0));
        let entry = ActivityEntry::new(activity, None);

        assert!(!entry.is_completed());
        assert!(!entry.can_include_on_map());
    }

    #[test]
    fn activity_with_track_and_durations_defaults_to_on() {
        let activity_with_both = sample_activity(Some(1200.0), Some(1100.0));
        let entry_both = ActivityEntry::new(activity_with_both, Some(sample_track()));
        assert!(entry_both.is_completed());
        assert!(entry_both.can_include_on_map());

        let activity_with_elapsed = sample_activity(Some(1200.0), None);
        let entry_elapsed = ActivityEntry::new(activity_with_elapsed, Some(sample_track()));
        assert!(entry_elapsed.is_completed());

        let activity_with_timer = sample_activity(None, Some(1100.0));
        let entry_timer = ActivityEntry::new(activity_with_timer, Some(sample_track()));
        assert!(entry_timer.is_completed());
    }

    #[test]
    fn activity_with_track_lacking_both_durations_defaults_to_off() {
        let activity = sample_activity(None, None);
        let entry = ActivityEntry::new(activity, Some(sample_track()));

        assert!(!entry.is_completed());
        assert!(entry.can_include_on_map());
    }

    #[test]
    fn bounds_admit_missing_values_only_when_inactive() {
        let inactive = Bounds::<f64>::default();
        assert!(inactive.admits(&None));
        assert!(inactive.admits(&Some(3.0)));

        let active = Bounds {
            min: Some(5.0),
            max: None,
        };
        assert!(active.admits(&Some(7.0)));
        assert!(!active.admits(&Some(3.0)));
        assert!(!active.admits(&None));
    }

    fn point(latitude: f64, longitude: f64) -> TrackPoint {
        TrackPoint {
            coordinate: Coordinate::new(longitude, latitude),
            timestamp: None,
        }
    }

    #[test]
    fn valid_points_keeps_only_finite_in_range_coordinates_in_order() {
        let track = Track {
            activity_id: ActivityId("test-1".into()),
            points: vec![
                point(52.37, 4.89),
                point(f64::NAN, 4.90),
                point(91.0, 4.91),
                point(52.38, 181.0),
                point(f64::INFINITY, 4.92),
                point(52.39, 4.93),
            ],
        };

        let kept: Vec<(f64, f64)> = track
            .valid_points()
            .map(|p| (p.coordinate.latitude, p.coordinate.longitude))
            .collect();
        assert_eq!(kept, vec![(52.37, 4.89), (52.39, 4.93)]);
    }

    #[test]
    fn valid_points_on_empty_track_yields_nothing() {
        let track = Track {
            activity_id: ActivityId("test-1".into()),
            points: Vec::new(),
        };
        assert_eq!(track.valid_points().count(), 0);
    }

    #[test]
    fn track_center_is_the_bounding_box_center_of_valid_points() {
        let track = Track {
            activity_id: ActivityId("test-1".into()),
            points: vec![point(52.0, 4.0), point(f64::NAN, 4.5), point(52.5, 5.0)],
        };
        assert_eq!(track.center(), Some(Coordinate::new(4.5, 52.25)));
    }

    #[test]
    fn track_center_is_none_without_valid_points() {
        let track = Track {
            activity_id: ActivityId("test-1".into()),
            points: vec![point(91.0, 4.91)],
        };
        assert_eq!(track.center(), None);
    }

    #[test]
    fn bounding_box_covers_valid_points_with_southwest_and_northeast_corners() {
        let track = Track {
            activity_id: ActivityId("test-1".into()),
            points: vec![
                point(52.37, 4.89),
                point(52.40, 4.85),
                point(52.35, 4.92),
                point(f64::NAN, 4.99),
            ],
        };
        assert_eq!(
            track.bounding_box(),
            Some(BoundingBox {
                southwest: Coordinate::new(4.85, 52.35),
                northeast: Coordinate::new(4.92, 52.40),
            })
        );
    }

    #[test]
    fn bounding_box_is_none_without_valid_points() {
        let track = Track {
            activity_id: ActivityId("test-1".into()),
            points: vec![point(91.0, 4.91)],
        };
        assert_eq!(track.bounding_box(), None);
    }

    #[test]
    fn halfway_averages_ordinary_coordinates() {
        let a = Coordinate::new(4.0, 52.0);
        let b = Coordinate::new(6.0, 54.0);
        assert_eq!(a.halfway(&b), Coordinate::new(5.0, 53.0));
    }

    #[test]
    fn halfway_crosses_antimeridian_on_the_shorter_arc() {
        let west = Coordinate::new(-179.0, 10.0);
        let east = Coordinate::new(179.0, 20.0);
        // The midpoint lies on the dateline, not on Greenwich.
        assert_eq!(west.halfway(&east), Coordinate::new(-180.0, 15.0));
        // Symmetric: the other direction wraps 180 to the same -180.
        assert_eq!(east.halfway(&west), Coordinate::new(-180.0, 15.0));
    }

    #[test]
    fn halfway_wraps_positive_dateline_to_negative() {
        let a = Coordinate::new(179.5, 0.0);
        let b = Coordinate::new(180.0, 0.0);
        assert_eq!(a.halfway(&b), Coordinate::new(179.75, 0.0));
    }

    #[test]
    fn bounding_box_center_width_and_height_derive_from_corners() {
        let bounds = BoundingBox {
            southwest: Coordinate::new(4.0, 52.0),
            northeast: Coordinate::new(6.0, 54.0),
        };
        assert_eq!(bounds.center(), Coordinate::new(5.0, 53.0));
        assert_eq!(bounds.width(), 2.0);
        assert_eq!(bounds.height(), 2.0);
    }
}
