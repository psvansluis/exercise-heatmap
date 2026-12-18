use std::hash::{Hash, Hasher};

use exercise_domain::{ActivityEntry, ActivityId, ActivityType, Coordinate, TrackPoint};
use indexmap::IndexMap;
use serde::Serialize;

/// One track feature, identified by its activity so the map source can be
/// updated one feature at a time.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct GeoJsonFeature {
    r#type: &'static str,
    id: String,
    geometry: GeoJsonLineString,
    properties: GeoJsonProperties,
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct GeoJsonLineString {
    r#type: &'static str,
    pub coordinates: Vec<LngLatLike>,
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct GeoJsonProperties {
    /// Serialized key matches the map's `["get", "activityType"]` color
    /// expression; a mismatch silently degrades every track to the
    /// default color.
    #[serde(rename = "activityType")]
    pub activity_type: String,
}

/// A change to the map's track source, matching MapLibre's
/// `GeoJSONSource.updateData` diff shape.
#[derive(Clone, Debug, Default, Serialize)]
pub(crate) struct TrackDiff {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) add: Vec<GeoJsonFeature>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) update: Vec<TrackFeatureUpdate>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) remove: Vec<String>,
}

impl TrackDiff {
    /// How many features the source must ingest.
    pub(crate) fn change_count(&self) -> usize {
        self.add.len() + self.update.len() + self.remove.len()
    }
}

/// A replaced feature, addressed by its id.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TrackFeatureUpdate {
    id: String,
    new_feature: GeoJsonFeature,
}

pub(crate) fn activity_type_label(t: &ActivityType) -> String {
    match t {
        ActivityType::Run => "Run".into(),
        ActivityType::Walk => "Walk".into(),
        ActivityType::Ride => "Ride".into(),
        ActivityType::Swim => "Swim".into(),
        ActivityType::Other(s) => s.clone(),
    }
}

/// The `[longitude, latitude]` pair that GeoJSON positions and MapLibre's
/// `LngLatLike` both expect. Every axis-ordered array crossing to the map
/// carries this name; `lng_lat` builds one from a domain `Coordinate`.
pub(crate) type LngLatLike = [f64; 2];

pub(crate) fn lng_lat(coordinate: Coordinate) -> LngLatLike {
    [coordinate.longitude, coordinate.latitude]
}

/// The GeoJSON feature for an entry's track, or `None` when the entry has
/// no track or fewer than two valid coordinates.
pub(crate) fn entry_feature(entry: &ActivityEntry) -> Option<GeoJsonFeature> {
    let track = entry.track.as_ref()?;
    let coordinates: Vec<LngLatLike> = track
        .points
        .iter()
        .filter(|p| p.has_valid_coordinates())
        .map(|p| lng_lat(p.coordinate))
        .collect();

    if coordinates.len() < 2 {
        return None;
    }

    Some(GeoJsonFeature {
        r#type: "Feature",
        id: entry.activity.id.0.clone(),
        geometry: GeoJsonLineString {
            r#type: "LineString",
            coordinates,
        },
        properties: GeoJsonProperties {
            activity_type: activity_type_label(&entry.activity.activity_type),
        },
    })
}

/// A cheap content fingerprint of what a feature renders: activity type
/// plus the track's point count and a strided sample of its points — every
/// `sqrt(n)`-th, always including first and last. Sampling keeps the diff
/// pass from re-reading every point on every run; the trade-off is that a
/// same-id re-import changing only unsampled middle points goes unnoticed
/// (pinned by `changes_to_unsampled_points_are_not_detected`).
fn fingerprint(entry: &ActivityEntry) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    entry.activity.activity_type.hash(&mut hasher);
    if let Some(track) = &entry.track {
        let points = &track.points;
        points.len().hash(&mut hasher);
        let stride = ((points.len() as f64).sqrt().ceil() as usize).max(1);
        let mut index = 0;
        while index < points.len() {
            hash_coordinates(&points[index], &mut hasher);
            index += stride;
        }
        if let Some(last) = points.last() {
            hash_coordinates(last, &mut hasher);
        }
    }
    hasher.finish()
}

fn hash_coordinates(
    point: &TrackPoint,
    hasher: &mut std::collections::hash_map::DefaultHasher,
) {
    if point.has_valid_coordinates() {
        point.coordinate.longitude.to_bits().hash(hasher);
        point.coordinate.latitude.to_bits().hash(hasher);
    }
}

/// Reduces `entries` against the set currently rendered on the map
/// (activity id to fingerprint), producing the smallest source update, and
/// records the new state in `rendered`. Unchanged entries are serialized
/// not at all; the cost per update is proportional to what changed.
pub(crate) fn track_diff(
    rendered: &mut IndexMap<ActivityId, u64>,
    entries: &[ActivityEntry],
) -> TrackDiff {
    let mut diff = TrackDiff::default();
    let mut current = IndexMap::<ActivityId, u64>::new();

    for entry in entries {
        let id = entry.activity.id.clone();
        let fingerprint = fingerprint(entry);
        match rendered.get(&id) {
            // Unchanged: keep it, serialize nothing.
            Some(&previous) if previous == fingerprint => {
                current.insert(id, fingerprint);
            }
            Some(_) => match entry_feature(entry) {
                // Same id, changed content: replace the feature.
                Some(feature) => {
                    current.insert(id.clone(), fingerprint);
                    diff.update.push(TrackFeatureUpdate {
                        id: id.0.clone(),
                        new_feature: feature,
                    });
                }
                // No longer renderable: the removals pass below drops it.
                None => {}
            },
            // New to the map: add it.
            None => {
                if let Some(feature) = entry_feature(entry) {
                    current.insert(id.clone(), fingerprint);
                    diff.add.push(feature);
                }
            }
        }
    }

    // Still rendered but no longer active.
    let removed = rendered
        .keys()
        .filter(|id| !current.contains_key(*id))
        .map(|id| id.0.clone())
        .collect::<Vec<_>>();
    diff.remove.extend(removed);
    *rendered = current;
    diff
}

#[cfg(test)]
mod tests {
    use super::*;
    use exercise_domain::*;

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

    fn point(lat: f64, lon: f64) -> TrackPoint {
        TrackPoint {
            coordinate: Coordinate::new(lon, lat),
            timestamp: None,
        }
    }

    fn run(entries: &[ActivityEntry]) -> (IndexMap<ActivityId, u64>, TrackDiff) {
        let mut rendered = IndexMap::new();
        let diff = track_diff(&mut rendered, entries);
        (rendered, diff)
    }

    #[test]
    fn empty_input_produces_no_changes() {
        let (_, diff) = run(&[]);
        assert_eq!(diff.change_count(), 0);
    }

    #[test]
    fn entries_without_track_are_skipped() {
        let entry = ActivityEntry::new(sample_activity("1", ActivityType::Run), None);
        let (_, diff) = run(&[entry]);
        assert_eq!(diff.change_count(), 0);
    }

    #[test]
    fn coordinates_are_lon_lat_order() {
        let track = sample_track("1", vec![point(52.37, 4.89), point(52.38, 4.90)]);
        let entry = ActivityEntry::new(sample_activity("1", ActivityType::Run), Some(track));
        let (_, diff) = run(&[entry]);

        assert_eq!(diff.add.len(), 1);
        assert_eq!(diff.add[0].id, "1");
        let coords = &diff.add[0].geometry.coordinates;
        assert_eq!(coords[0], [4.89, 52.37]); // [lon, lat]
        assert_eq!(coords[1], [4.90, 52.38]);
    }

    #[test]
    fn invalid_points_are_filtered() {
        let track = sample_track(
            "1",
            vec![
                point(52.37, 4.89),
                point(f64::NAN, 4.90),
                point(52.39, 4.91),
            ],
        );
        let entry = ActivityEntry::new(sample_activity("1", ActivityType::Run), Some(track));
        let (_, diff) = run(&[entry]);

        assert_eq!(diff.add.len(), 1);
        assert_eq!(diff.add[0].geometry.coordinates.len(), 2);
    }

    #[test]
    fn track_with_fewer_than_two_valid_points_is_skipped() {
        let track = sample_track("1", vec![point(52.37, 4.89)]);
        let entry = ActivityEntry::new(sample_activity("1", ActivityType::Run), Some(track));
        let (_, diff) = run(&[entry]);
        assert_eq!(diff.change_count(), 0);
    }

    #[test]
    fn unchanged_entries_are_not_re_sent() {
        let track = sample_track("1", vec![point(52.37, 4.89), point(52.38, 4.90)]);
        let entry = ActivityEntry::new(sample_activity("1", ActivityType::Run), Some(track));

        let mut rendered = IndexMap::new();
        let first = track_diff(&mut rendered, &[entry.clone()]);
        assert_eq!(first.add.len(), 1);

        let second = track_diff(&mut rendered, &[entry]);
        assert_eq!(second.change_count(), 0);
    }

    #[test]
    fn changes_to_unsampled_points_are_not_detected() {
        // Known trade-off of strided sampling: with 3 points the stride is
        // 2, so only the first and last points are hashed, and a change to
        // the middle point is invisible to the diff. See fingerprint's doc.
        let entry = ActivityEntry::new(
            sample_activity("1", ActivityType::Run),
            Some(sample_track(
                "1",
                vec![point(52.37, 4.89), point(52.38, 4.90), point(52.39, 4.91)],
            )),
        );
        let mut rendered = IndexMap::new();
        track_diff(&mut rendered, &[entry]);

        let changed = ActivityEntry::new(
            sample_activity("1", ActivityType::Run),
            Some(sample_track(
                "1",
                vec![point(52.37, 4.89), point(60.00, 20.00), point(52.39, 4.91)],
            )),
        );
        let diff = track_diff(&mut rendered, &[changed]);
        assert_eq!(diff.change_count(), 0);
    }

    #[test]
    fn changed_geometry_is_an_update() {
        let entry = ActivityEntry::new(
            sample_activity("1", ActivityType::Run),
            Some(sample_track("1", vec![point(52.37, 4.89), point(52.38, 4.90)])),
        );
        let mut rendered = IndexMap::new();
        track_diff(&mut rendered, &[entry]);

        let changed = ActivityEntry::new(
            sample_activity("1", ActivityType::Run),
            Some(sample_track("1", vec![point(52.37, 4.89), point(52.40, 4.95)])),
        );
        let diff = track_diff(&mut rendered, &[changed]);

        assert_eq!(diff.update.len(), 1);
        assert_eq!(diff.update[0].id, "1");
        assert_eq!(diff.update[0].new_feature.id, "1");
        assert!(diff.add.is_empty() && diff.remove.is_empty());
    }

    #[test]
    fn changed_activity_type_is_an_update() {
        let entry = ActivityEntry::new(
            sample_activity("1", ActivityType::Run),
            Some(sample_track("1", vec![point(52.37, 4.89), point(52.38, 4.90)])),
        );
        let mut rendered = IndexMap::new();
        track_diff(&mut rendered, &[entry]);

        let changed = ActivityEntry::new(
            sample_activity("1", ActivityType::Ride),
            Some(sample_track("1", vec![point(52.37, 4.89), point(52.38, 4.90)])),
        );
        let diff = track_diff(&mut rendered, &[changed]);
        assert_eq!(diff.update.len(), 1);
    }

    #[test]
    fn removed_entries_leave_the_rendered_set() {
        let track = sample_track("1", vec![point(52.37, 4.89), point(52.38, 4.90)]);
        let entry = ActivityEntry::new(sample_activity("1", ActivityType::Run), Some(track));
        let mut rendered = IndexMap::new();
        let first = track_diff(&mut rendered, &[entry]);
        assert_eq!(first.add.len(), 1);

        let second = track_diff(&mut rendered, &[]);
        assert_eq!(second.remove.len(), 1);
        assert_eq!(second.remove[0], "1");
        assert!(rendered.is_empty());
    }

    #[test]
    fn readded_entries_are_added_again() {
        let track = sample_track("1", vec![point(52.37, 4.89), point(52.38, 4.90)]);
        let entry = ActivityEntry::new(sample_activity("1", ActivityType::Run), Some(track));
        let mut rendered = IndexMap::new();
        track_diff(&mut rendered, &[entry.clone()]);

        let removed = track_diff(&mut rendered, &[]);
        assert_eq!(removed.remove.len(), 1);

        let readded = track_diff(&mut rendered, &[entry]);
        assert_eq!(readded.add.len(), 1);
    }

    #[test]
    fn entry_that_loses_renderability_is_removed() {
        let entry = ActivityEntry::new(
            sample_activity("1", ActivityType::Run),
            Some(sample_track("1", vec![point(52.37, 4.89), point(52.38, 4.90)])),
        );
        let mut rendered = IndexMap::new();
        track_diff(&mut rendered, &[entry]);

        let degraded = ActivityEntry::new(
            sample_activity("1", ActivityType::Run),
            Some(sample_track("1", vec![point(52.37, 4.89)])),
        );
        let diff = track_diff(&mut rendered, &[degraded]);

        assert_eq!(diff.remove.len(), 1);
        assert!(rendered.is_empty());
    }

    #[test]
    fn activity_type_strings() {
        assert_eq!(activity_type_label(&ActivityType::Run), "Run");
        assert_eq!(activity_type_label(&ActivityType::Ride), "Ride");
        assert_eq!(activity_type_label(&ActivityType::Walk), "Walk");
        assert_eq!(activity_type_label(&ActivityType::Swim), "Swim");
        assert_eq!(
            activity_type_label(&ActivityType::Other("Yoga".into())),
            "Yoga"
        );
    }

    #[test]
    fn properties_contain_activity_type() {
        let track = sample_track("run-42", vec![point(52.37, 4.89), point(52.38, 4.90)]);
        let entry = ActivityEntry::new(sample_activity("run-42", ActivityType::Ride), Some(track));
        let (_, diff) = run(&[entry]);

        let props = &diff.add[0].properties;
        assert_eq!(props.activity_type, "Ride");
    }

    #[test]
    fn activity_type_serializes_with_the_color_expression_key() {
        // The bridge's track-color expression reads `["get", "activityType"]`;
        // a snake_case key would make every track render in the default
        // color with no error anywhere.
        let track = sample_track("run-42", vec![point(52.37, 4.89), point(52.38, 4.90)]);
        let entry = ActivityEntry::new(sample_activity("run-42", ActivityType::Ride), Some(track));
        let (_, diff) = run(&[entry]);

        let json = serde_json::to_string(&diff.add[0]).unwrap();
        assert!(json.contains("\"activityType\":\"Ride\""), "{json}");
    }
}
