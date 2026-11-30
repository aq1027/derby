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
        app.add_systems(Update, save_changed_settings);
    }
}

fn save_changed_settings(settings: Res<PlayerSettings>) {
    if settings.is_changed() && !settings.is_added() {
        // Storage failures are ignored so persistence never blocks gameplay.
        let _ = storage::write(SETTINGS_STORAGE_KEY, &settings.to_storage_value());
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
    use super::{PlayerSettings, SETTINGS_SCHEMA_VERSION};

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
