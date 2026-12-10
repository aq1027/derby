//! One keyboard map and one dispatcher for every interface action.
//!
//! Keys and pointer buttons both become [`UiActionRequested`] messages, and only
//! [`dispatch_ui_actions`] turns them into round requests or settings changes, so menus always
//! show the state the shortcuts set. Swing input stays in `presentation/input.rs`.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::settings::{SettingRow, Step, apply_step, apply_toggle};
use super::{SettingsOverlay, UiScreen, ui_screen};
use crate::app::{Initialization, RetryLoading};
use crate::game::{PauseRequested, RestartRound, ReturnToTitle, StartRound};
use crate::platform::persistence::{PlayerSettings, SystemMotionPreference};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UiAction {
    Start,
    Resume,
    Pause,
    Restart,
    Title,
    Mute,
    ToggleReducedMotion,
    Retry,
    OpenSettings,
    CloseSettings,
    StepSetting(SettingRow, Step),
    ToggleSetting(SettingRow),
    RestoreDefaults,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Message)]
pub struct UiActionRequested(pub UiAction);

/// Keys this map reads each frame.
pub const MAPPED_KEYS: [KeyCode; 8] = [
    KeyCode::Enter,
    KeyCode::NumpadEnter,
    KeyCode::Escape,
    KeyCode::KeyR,
    KeyCode::KeyM,
    KeyCode::KeyV,
    KeyCode::ArrowLeft,
    KeyCode::ArrowRight,
];

/// The action a key performs on a screen (`contracts/ui-screens.md` keyboard map). Enter gives
/// the screen's default action; activating a focused control is handled by focus navigation.
/// `focused_setting` is the Settings row that has focus, if any.
pub fn action_for_key(
    screen: UiScreen,
    key: KeyCode,
    focused_setting: Option<SettingRow>,
) -> Option<UiAction> {
    use UiScreen as S;
    match key {
        KeyCode::Enter | KeyCode::NumpadEnter => match screen {
            S::Title | S::Results => Some(UiAction::Start),
            S::Paused => Some(UiAction::Resume),
            S::LoadFailure => Some(UiAction::Retry),
            S::Settings | S::InRound | S::Loading => None,
        },
        KeyCode::Escape => match screen {
            S::Settings => Some(UiAction::CloseSettings),
            S::InRound => Some(UiAction::Pause),
            S::Paused => Some(UiAction::Resume),
            S::Title | S::Results | S::LoadFailure | S::Loading => None,
        },
        KeyCode::KeyR => matches!(screen, S::Paused | S::Results).then_some(UiAction::Restart),
        KeyCode::KeyM => shortcut_screen(screen).then_some(UiAction::Mute),
        KeyCode::KeyV => shortcut_screen(screen).then_some(UiAction::ToggleReducedMotion),
        KeyCode::ArrowLeft | KeyCode::ArrowRight => {
            let row = focused_setting.filter(|row| row.is_stepper())?;
            (screen == S::Settings).then_some(())?;
            let step = if key == KeyCode::ArrowLeft {
                Step::Previous
            } else {
                Step::Next
            };
            Some(UiAction::StepSetting(row, step))
        }
        _ => None,
    }
}

/// Screens where M and V work.
fn shortcut_screen(screen: UiScreen) -> bool {
    matches!(
        screen,
        UiScreen::Title
            | UiScreen::Settings
            | UiScreen::InRound
            | UiScreen::Paused
            | UiScreen::Results
    )
}

/// Whether `action` may run on `screen`; anything else is dropped by the dispatcher.
pub fn action_allowed(screen: UiScreen, action: UiAction) -> bool {
    use UiScreen as S;
    match action {
        UiAction::Start => matches!(screen, S::Title | S::Results),
        UiAction::Resume => screen == S::Paused,
        UiAction::Pause => screen == S::InRound,
        UiAction::Restart | UiAction::Title => matches!(screen, S::Paused | S::Results),
        UiAction::Retry => screen == S::LoadFailure,
        UiAction::Mute | UiAction::ToggleReducedMotion => shortcut_screen(screen),
        UiAction::OpenSettings => matches!(screen, S::Title | S::Paused),
        UiAction::CloseSettings
        | UiAction::StepSetting(..)
        | UiAction::ToggleSetting(_)
        | UiAction::RestoreDefaults => screen == S::Settings,
    }
}

pub fn map_ui_keys(
    initialization: Res<Initialization>,
    overlay: Res<SettingsOverlay>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut actions: MessageWriter<UiActionRequested>,
) {
    let screen = ui_screen(initialization.state(), &overlay);
    for key in MAPPED_KEYS {
        if keyboard.just_pressed(key)
            && let Some(action) = action_for_key(screen, key, overlay.focused_setting())
        {
            actions.write(UiActionRequested(action));
        }
    }
}

#[derive(SystemParam)]
pub struct RoundRequestWriters<'w> {
    start: MessageWriter<'w, StartRound>,
    pause: MessageWriter<'w, PauseRequested>,
    restart: MessageWriter<'w, RestartRound>,
    title: MessageWriter<'w, ReturnToTitle>,
    retry: MessageWriter<'w, RetryLoading>,
}

pub fn dispatch_ui_actions(
    initialization: Res<Initialization>,
    system_motion: Option<Res<SystemMotionPreference>>,
    mut settings: ResMut<PlayerSettings>,
    mut overlay: ResMut<SettingsOverlay>,
    mut actions: MessageReader<UiActionRequested>,
    mut writers: RoundRequestWriters,
) {
    let state = initialization.state();
    let prefers_reduced_motion = system_motion.is_some_and(|pref| pref.prefers_reduced_motion);
    // At most one round request per frame, so Escape in Settings can never also toggle pause.
    let mut round_request_sent = false;
    for UiActionRequested(action) in actions.read() {
        // Recomputed per action: opening or closing Settings changes the screen mid-frame.
        let screen = ui_screen(state, &overlay);
        if !action_allowed(screen, *action) {
            continue;
        }
        match *action {
            UiAction::Start
            | UiAction::Resume
            | UiAction::Pause
            | UiAction::Restart
            | UiAction::Title
            | UiAction::Retry => {
                if round_request_sent {
                    continue;
                }
                round_request_sent = true;
                match *action {
                    UiAction::Start => {
                        writers.start.write(StartRound);
                    }
                    UiAction::Resume | UiAction::Pause => {
                        writers.pause.write(PauseRequested);
                    }
                    UiAction::Restart => {
                        writers.restart.write(RestartRound);
                    }
                    UiAction::Title => {
                        writers.title.write(ReturnToTitle);
                    }
                    _ => {
                        writers.retry.write(RetryLoading);
                    }
                }
            }
            UiAction::Mute => settings.toggle_mute(),
            UiAction::ToggleReducedMotion => settings.toggle_reduced_motion(prefers_reduced_motion),
            UiAction::OpenSettings => {
                overlay.open_from(screen);
            }
            UiAction::CloseSettings => {
                overlay.close();
                // Closing consumes this frame's round request so it cannot fall through to pause.
                round_request_sent = true;
            }
            UiAction::StepSetting(row, step) => apply_step(&mut settings, row, step),
            UiAction::ToggleSetting(row) => apply_toggle(&mut settings, row),
            UiAction::RestoreDefaults => settings.restore_defaults(),
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::input::keyboard::KeyCode;
    use bevy::prelude::*;

    use super::{UiAction, UiActionRequested, action_allowed, action_for_key, dispatch_ui_actions};
    use crate::app::{AssetsReady, Initialization, build_app};
    use crate::game::state::RoundState;
    use crate::game::{PauseRequested, StartRound};
    use crate::platform::persistence::PlayerSettings;
    use crate::presentation::ui::settings::{SettingRow, Step};
    use crate::presentation::ui::{ReturnTo, SettingsOverlay, UiScreen};

    const ALL_SCREENS: [UiScreen; 7] = [
        UiScreen::Loading,
        UiScreen::LoadFailure,
        UiScreen::Title,
        UiScreen::Settings,
        UiScreen::InRound,
        UiScreen::Paused,
        UiScreen::Results,
    ];

    fn key(screen: UiScreen, key: KeyCode) -> Option<UiAction> {
        action_for_key(screen, key, None)
    }

    #[test]
    fn enter_runs_each_screens_default_action() {
        assert_eq!(key(UiScreen::Title, KeyCode::Enter), Some(UiAction::Start));
        assert_eq!(
            key(UiScreen::Paused, KeyCode::Enter),
            Some(UiAction::Resume)
        );
        assert_eq!(
            key(UiScreen::Results, KeyCode::Enter),
            Some(UiAction::Start)
        );
        assert_eq!(
            key(UiScreen::LoadFailure, KeyCode::Enter),
            Some(UiAction::Retry)
        );
        assert_eq!(
            key(UiScreen::InRound, KeyCode::Enter),
            None,
            "Enter never pauses"
        );
        assert_eq!(key(UiScreen::Settings, KeyCode::Enter), None);
        assert_eq!(key(UiScreen::Loading, KeyCode::Enter), None);
        assert_eq!(
            key(UiScreen::Title, KeyCode::NumpadEnter),
            Some(UiAction::Start)
        );
    }

    #[test]
    fn escape_pauses_resumes_and_closes_settings() {
        assert_eq!(
            key(UiScreen::InRound, KeyCode::Escape),
            Some(UiAction::Pause)
        );
        assert_eq!(
            key(UiScreen::Paused, KeyCode::Escape),
            Some(UiAction::Resume)
        );
        assert_eq!(
            key(UiScreen::Settings, KeyCode::Escape),
            Some(UiAction::CloseSettings)
        );
        for screen in [
            UiScreen::Title,
            UiScreen::Results,
            UiScreen::LoadFailure,
            UiScreen::Loading,
        ] {
            assert_eq!(key(screen, KeyCode::Escape), None, "{screen:?}");
        }
    }

    #[test]
    fn r_restarts_only_from_paused_and_results() {
        for screen in ALL_SCREENS {
            let expected =
                matches!(screen, UiScreen::Paused | UiScreen::Results).then_some(UiAction::Restart);
            assert_eq!(key(screen, KeyCode::KeyR), expected, "{screen:?}");
        }
    }

    #[test]
    fn m_and_v_work_everywhere_but_loading_and_failure() {
        for screen in ALL_SCREENS {
            let works = !matches!(screen, UiScreen::Loading | UiScreen::LoadFailure);
            assert_eq!(
                key(screen, KeyCode::KeyM),
                works.then_some(UiAction::Mute),
                "{screen:?}"
            );
            assert_eq!(
                key(screen, KeyCode::KeyV),
                works.then_some(UiAction::ToggleReducedMotion),
                "{screen:?}"
            );
        }
    }

    #[test]
    fn every_mapped_key_action_is_allowed_on_its_screen() {
        for screen in ALL_SCREENS {
            for mapped in super::MAPPED_KEYS {
                for row in [None, Some(SettingRow::Theme)] {
                    if let Some(action) = action_for_key(screen, mapped, row) {
                        assert!(action_allowed(screen, action), "{screen:?} {mapped:?}");
                    }
                }
            }
        }
        assert!(!action_allowed(UiScreen::InRound, UiAction::OpenSettings));
        assert!(!action_allowed(UiScreen::Results, UiAction::OpenSettings));
        assert!(!action_allowed(
            UiScreen::Paused,
            UiAction::StepSetting(SettingRow::Volume, Step::Next)
        ));
    }

    fn settings_app(return_to: ReturnTo) -> App {
        let mut app = build_app();
        app.init_resource::<PlayerSettings>();
        app.insert_resource(SettingsOverlay::default());
        app.add_message::<UiActionRequested>();
        app.add_systems(Update, dispatch_ui_actions.before(crate::app::GameRulesSet));
        app.world_mut().write_message(AssetsReady);
        app.update();
        if return_to == ReturnTo::Paused {
            app.world_mut().write_message(StartRound);
            app.update();
            app.world_mut().write_message(PauseRequested);
            app.update();
        }
        app.world_mut()
            .write_message(UiActionRequested(UiAction::OpenSettings));
        app.update();
        assert!(app.world().resource::<SettingsOverlay>().open);
        app
    }

    #[test]
    fn escape_in_settings_closes_without_resuming() {
        let mut app = settings_app(ReturnTo::Paused);
        assert_eq!(
            app.world().resource::<SettingsOverlay>().return_to,
            ReturnTo::Paused
        );
        let screen = crate::presentation::ui::ui_screen(
            app.world().resource::<Initialization>().state(),
            app.world().resource::<SettingsOverlay>(),
        );
        let action = key(screen, KeyCode::Escape).unwrap();
        app.world_mut().write_message(UiActionRequested(action));
        // A second Escape-derived request in the same frame must not leak through as Resume.
        app.world_mut()
            .write_message(UiActionRequested(UiAction::Resume));
        app.update();

        assert!(!app.world().resource::<SettingsOverlay>().open);
        assert_eq!(
            app.world().resource::<Initialization>().state(),
            RoundState::Paused
        );
    }

    #[test]
    fn settings_actions_change_settings_only_while_open() {
        let mut app = settings_app(ReturnTo::Title);
        app.world_mut()
            .write_message(UiActionRequested(UiAction::StepSetting(
                SettingRow::Volume,
                Step::Next,
            )));
        app.world_mut()
            .write_message(UiActionRequested(UiAction::ToggleSetting(
                SettingRow::TimingMeter,
            )));
        app.update();
        let settings = *app.world().resource::<PlayerSettings>();
        assert_eq!(settings.volume_percent, 60);
        assert!(!settings.timing_meter);

        app.world_mut()
            .write_message(UiActionRequested(UiAction::RestoreDefaults));
        app.update();
        assert_eq!(
            *app.world().resource::<PlayerSettings>(),
            PlayerSettings::default()
        );

        app.world_mut()
            .write_message(UiActionRequested(UiAction::CloseSettings));
        app.update();
        app.world_mut()
            .write_message(UiActionRequested(UiAction::StepSetting(
                SettingRow::Volume,
                Step::Next,
            )));
        app.update();
        assert_eq!(
            app.world().resource::<PlayerSettings>().volume_percent,
            50,
            "closed settings ignore steps"
        );
        assert_eq!(
            app.world().resource::<Initialization>().state(),
            RoundState::Title
        );
    }
}
