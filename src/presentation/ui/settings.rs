//! Settings rows and how each one changes `PlayerSettings`.
//!
//! The Settings panel itself arrives in US4 (T046); the rows and their transitions live here so
//! the keyboard dispatcher and the panel share one definition.

use crate::platform::persistence::PlayerSettings;

/// One row of the Settings panel, in focus order (see `contracts/ui-screens.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SettingRow {
    Theme,
    Volume,
    InterfaceSize,
    ReducedMotion,
    CameraShake,
    TimingMeter,
}

impl SettingRow {
    pub const ALL: [SettingRow; 6] = [
        SettingRow::Theme,
        SettingRow::Volume,
        SettingRow::InterfaceSize,
        SettingRow::ReducedMotion,
        SettingRow::CameraShake,
        SettingRow::TimingMeter,
    ];

    /// Steppers take Left/Right; toggles flip on activate.
    pub fn is_stepper(self) -> bool {
        !matches!(self, SettingRow::CameraShake | SettingRow::TimingMeter)
    }
}

/// Stepper direction: Left / ◀ is `Previous`, Right / ▶ is `Next`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Step {
    Previous,
    Next,
}

impl Step {
    pub fn signum(self) -> i32 {
        match self {
            Step::Previous => -1,
            Step::Next => 1,
        }
    }
}

/// Steps a stepper row; toggles ignore steps.
pub fn apply_step(settings: &mut PlayerSettings, row: SettingRow, step: Step) {
    let direction = step.signum();
    match row {
        SettingRow::Theme => settings.theme = settings.theme.stepped(direction),
        SettingRow::Volume => settings.step_volume(direction),
        SettingRow::InterfaceSize => settings.ui_size = settings.ui_size.stepped(direction),
        SettingRow::ReducedMotion => settings.step_reduced_motion(direction),
        SettingRow::CameraShake | SettingRow::TimingMeter => {}
    }
}

/// Flips a toggle row; steppers ignore toggles.
pub fn apply_toggle(settings: &mut PlayerSettings, row: SettingRow) {
    match row {
        SettingRow::CameraShake => settings.camera_shake = !settings.camera_shake,
        SettingRow::TimingMeter => settings.timing_meter = !settings.timing_meter,
        SettingRow::Theme
        | SettingRow::Volume
        | SettingRow::InterfaceSize
        | SettingRow::ReducedMotion => {}
    }
}

#[cfg(test)]
mod tests {
    use super::{SettingRow, Step, apply_step, apply_toggle};
    use crate::platform::persistence::{PlayerSettings, ThemeId, UiSize};

    #[test]
    fn steppers_step_and_toggles_flip() {
        let mut settings = PlayerSettings::default();
        apply_step(&mut settings, SettingRow::Theme, Step::Next);
        assert_eq!(settings.theme, ThemeId::Broadcast);
        apply_step(&mut settings, SettingRow::Volume, Step::Previous);
        assert_eq!(settings.volume_percent, 40);
        apply_step(&mut settings, SettingRow::InterfaceSize, Step::Previous);
        assert_eq!(settings.ui_size, UiSize::Small);
        apply_step(&mut settings, SettingRow::ReducedMotion, Step::Next);
        assert_eq!(settings.reduced_motion, Some(true));

        let before = settings;
        apply_step(&mut settings, SettingRow::CameraShake, Step::Next);
        apply_toggle(&mut settings, SettingRow::Theme);
        assert_eq!(
            settings, before,
            "steps and toggles only reach their own rows"
        );

        apply_toggle(&mut settings, SettingRow::CameraShake);
        apply_toggle(&mut settings, SettingRow::TimingMeter);
        assert!(!settings.camera_shake && !settings.timing_meter);
    }

    #[test]
    fn only_shake_and_meter_are_toggles() {
        let toggles: Vec<_> = SettingRow::ALL
            .into_iter()
            .filter(|row| !row.is_stepper())
            .collect();
        assert_eq!(toggles, [SettingRow::CameraShake, SettingRow::TimingMeter]);
    }
}
