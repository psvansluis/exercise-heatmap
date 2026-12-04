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

    /// The first valid point's coordinate, in track order — the natural
    /// "jump here" location for map views. `None` when the track is missing
    /// or has no valid points.
    pub fn first_valid_coordinate(&self) -> Option<Coordinate> {
        self.points
            .iter()
            .find(|p| p.has_valid_coordinates())
            .map(|p| p.coordinate)
    }

    /// The extent of the track's valid points, southwest to northeast.
    /// `None` when the track has no valid points.
    pub fn bounding_box(&self) -> Option<BoundingBox> {
        let mut valid = self.valid_points();
        let first = valid.next()?.coordinate;
        let (min_lon, max_lon, min_lat, max_lat) = valid.fold(
            (first.longitude, first.longitude, first.latitude, first.latitude),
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
    fn first_valid_coordinate_skips_invalid_points_and_is_lon_lat() {
        let track = Track {
            activity_id: ActivityId("test-1".into()),
            points: vec![point(f64::NAN, 4.90), point(52.37, 4.89)],
        };
        assert_eq!(
            track.first_valid_coordinate(),
            Some(Coordinate::new(4.89, 52.37))
        );
    }

    #[test]
    fn first_valid_coordinate_is_none_without_valid_points() {
        let track = Track {
            activity_id: ActivityId("test-1".into()),
            points: vec![point(91.0, 4.91)],
        };
        assert_eq!(track.first_valid_coordinate(), None);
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
}
