use bevy::prelude::*;
use serde::{Deserialize, Serialize};

pub const SETTINGS_SCHEMA_VERSION: u32 = 1;
pub const SETTINGS_STORAGE_KEY: &str = "derby.settings";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Resource, Serialize, Deserialize)]
pub struct PlayerSettings {
    pub schema_version: u32,
    pub sound_enabled: bool,
    /// `None` follows the system reduced-motion preference; `Some` is the player's override.
    pub reduced_motion: Option<bool>,
}

impl Default for PlayerSettings {
    fn default() -> Self {
        Self {
            schema_version: SETTINGS_SCHEMA_VERSION,
            sound_enabled: true,
            reduced_motion: None,
        }
    }
}

impl PlayerSettings {
    pub fn from_storage_value(raw: Option<&str>) -> Self {
        raw.and_then(|value| serde_json::from_str::<Self>(value).ok())
            .filter(|settings| settings.schema_version == SETTINGS_SCHEMA_VERSION)
            .unwrap_or_default()
    }

    pub fn to_storage_value(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    pub fn effective_reduced_motion(&self, system_prefers_reduced_motion: bool) -> bool {
        self.reduced_motion.unwrap_or(system_prefers_reduced_motion)
    }
}

pub const RECORD_SCHEMA_VERSION: u32 = 1;
pub const RECORD_STORAGE_KEY: &str = "derby.record";
const MAX_HOME_RUNS: u32 = 10;

/// Best completed round on this device.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LocalRecord {
    pub schema_version: u32,
    pub score: u32,
    pub home_runs: u32,
    pub longest_hit: f32,
}

impl LocalRecord {
    pub fn new(score: u32, home_runs: u32, longest_hit: f32) -> Option<Self> {
        Some(Self {
            schema_version: RECORD_SCHEMA_VERSION,
            score,
            home_runs,
            longest_hit,
        })
        .filter(Self::is_valid)
    }

    fn is_valid(&self) -> bool {
        self.schema_version == RECORD_SCHEMA_VERSION
            && self.home_runs <= MAX_HOME_RUNS
            && self.longest_hit.is_finite()
            && self.longest_hit >= 0.0
    }

    pub fn from_storage_value(raw: Option<&str>) -> Option<Self> {
        raw.and_then(|value| serde_json::from_str::<Self>(value).ok())
            .filter(Self::is_valid)
    }

    pub fn to_storage_value(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    /// Higher score wins; ties go to more home runs, then the longer hit.
    pub fn outranks(&self, other: &Self) -> bool {
        (self.score, self.home_runs)
            .cmp(&(other.score, other.home_runs))
            .then(self.longest_hit.total_cmp(&other.longest_hit))
            .is_gt()
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Resource)]
pub struct LocalBest {
    record: Option<LocalRecord>,
}

impl LocalBest {
    pub fn record(&self) -> Option<LocalRecord> {
        self.record
    }

    /// Submits a completed round; returns `true` when it becomes the new local best.
    pub fn submit(&mut self, candidate: LocalRecord) -> bool {
        let is_new = self
            .record
            .is_none_or(|current| candidate.outranks(&current));
        if is_new {
            self.record = Some(candidate);
        }
        is_new
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Resource)]
pub struct SystemMotionPreference {
    pub prefers_reduced_motion: bool,
}

pub struct PersistencePlugin;

impl Plugin for PersistencePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(PlayerSettings::from_storage_value(
            storage::read(SETTINGS_STORAGE_KEY).as_deref(),
        ));
        app.insert_resource(SystemMotionPreference {
            prefers_reduced_motion: storage::system_prefers_reduced_motion(),
        });
        app.insert_resource(LocalBest {
            record: LocalRecord::from_storage_value(storage::read(RECORD_STORAGE_KEY).as_deref()),
        });
        app.add_systems(Update, (save_changed_settings, save_changed_record));
    }
}

// Storage failures are ignored so persistence never blocks gameplay.
fn save_changed_settings(settings: Res<PlayerSettings>) {
    if settings.is_changed() && !settings.is_added() {
        let _ = storage::write(SETTINGS_STORAGE_KEY, &settings.to_storage_value());
    }
}

fn save_changed_record(best: Res<LocalBest>) {
    if best.is_changed()
        && !best.is_added()
        && let Some(record) = best.record
    {
        let _ = storage::write(RECORD_STORAGE_KEY, &record.to_storage_value());
    }
}

#[cfg(target_arch = "wasm32")]
mod storage {
    fn local_storage() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok().flatten()
    }

    pub fn read(key: &str) -> Option<String> {
        local_storage()?.get_item(key).ok().flatten()
    }

    pub fn write(key: &str, value: &str) -> bool {
        local_storage().is_some_and(|storage| storage.set_item(key, value).is_ok())
    }

    pub fn system_prefers_reduced_motion() -> bool {
        web_sys::window()
            .and_then(|window| {
                window
                    .match_media("(prefers-reduced-motion: reduce)")
                    .ok()
                    .flatten()
            })
            .is_some_and(|query| query.matches())
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod storage {
    pub fn read(_key: &str) -> Option<String> {
        None
    }

    pub fn write(_key: &str, _value: &str) -> bool {
        false
    }

    pub fn system_prefers_reduced_motion() -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::{
        LocalBest, LocalRecord, PlayerSettings, RECORD_SCHEMA_VERSION, SETTINGS_SCHEMA_VERSION,
    };

    fn record(score: u32, home_runs: u32, longest_hit: f32) -> LocalRecord {
        LocalRecord::new(score, home_runs, longest_hit).expect("valid record")
    }

    #[test]
    fn local_record_round_trips_through_storage_value() {
        let stored = record(2400, 3, 422.5);

        let restored = LocalRecord::from_storage_value(Some(&stored.to_storage_value()));

        assert_eq!(restored, Some(stored));
    }

    #[test]
    fn malformed_or_invalid_record_storage_falls_back_to_no_record() {
        let wrong_version = format!(
            r#"{{"schema_version":{},"score":100,"home_runs":1,"longest_hit":350.0}}"#,
            RECORD_SCHEMA_VERSION + 1
        );
        let too_many_home_runs = format!(
            r#"{{"schema_version":{RECORD_SCHEMA_VERSION},"score":100,"home_runs":11,"longest_hit":350.0}}"#
        );
        let negative_distance = format!(
            r#"{{"schema_version":{RECORD_SCHEMA_VERSION},"score":100,"home_runs":1,"longest_hit":-1.0}}"#
        );

        for raw in [
            None,
            Some("not json"),
            Some("{}"),
            Some(wrong_version.as_str()),
            Some(too_many_home_runs.as_str()),
            Some(negative_distance.as_str()),
        ] {
            assert_eq!(LocalRecord::from_storage_value(raw), None, "{raw:?}");
        }
    }

    #[test]
    fn malformed_settings_storage_falls_back_to_defaults() {
        assert_eq!(
            PlayerSettings::from_storage_value(Some("{\"sound_enabled\":")),
            PlayerSettings::default()
        );
    }

    #[test]
    fn local_best_keeps_higher_score_and_breaks_ties() {
        let mut best = LocalBest::default();
        assert!(
            best.submit(record(0, 0, 0.0)),
            "first completed round sets a record"
        );
        assert!(best.submit(record(1000, 2, 300.0)));
        assert!(
            !best.submit(record(900, 5, 480.0)),
            "lower score never replaces"
        );
        assert!(!best.submit(record(1000, 2, 300.0)), "exact tie is not new");
        assert!(
            best.submit(record(1000, 3, 250.0)),
            "tie uses more home runs"
        );
        assert!(best.submit(record(1000, 3, 260.0)), "then longer hit");
        assert_eq!(best.record(), Some(record(1000, 3, 260.0)));
    }

    #[test]
    fn settings_round_trip_through_storage_value() {
        let settings = PlayerSettings {
            schema_version: SETTINGS_SCHEMA_VERSION,
            sound_enabled: false,
            reduced_motion: Some(true),
        };

        let restored = PlayerSettings::from_storage_value(Some(&settings.to_storage_value()));

        assert_eq!(restored, settings);
    }

    #[test]
    fn reduced_motion_override_wins_over_system_preference() {
        let follows_system = PlayerSettings::default();
        let forced_off = PlayerSettings {
            reduced_motion: Some(false),
            ..PlayerSettings::default()
        };

        assert!(follows_system.effective_reduced_motion(true));
        assert!(!forced_off.effective_reduced_motion(true));
    }
}
