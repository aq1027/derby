//! One keyboard map and one dispatcher for every interface action.
//!
//! Keys and pointer buttons both become [`UiActionRequested`] messages, and only
//! [`dispatch_ui_actions`] turns them into round requests or settings changes, so menus always
//! show the state the shortcuts set. [`navigate_focus`] moves keyboard focus between a menu's
//! stops; Enter and Space activate the focused stop. Swing input stays in `presentation/input.rs`,
//! which reads the round state before any request here applies, so a key or click that starts or
//! resumes play never also swings.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::settings::{SettingRow, SettingsTab, Step, apply_step, apply_toggle};
use super::widgets::{FocusOrder, FocusScope, Focusable, UiFocus, stop_displayed};
use super::{SettingsOverlay, UiScreen, ui_screen};
use crate::app::{Initialization, RetryLoading};
use crate::game::{PauseRequested, RestartRound, ReturnToTitle, StartRound};
use crate::platform::persistence::{CameraView, PlayerSettings, SystemMotionPreference};
use crate::presentation::touch::InputMode;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UiAction {
    Start,
    Resume,
    Pause,
    Restart,
    Title,
    Mute,
    ToggleReducedMotion,
    /// Flips the plate and side views and saves the choice (spec 005). Never a swing or a load.
    ToggleCamera,
    /// Steps the plate view's height and saves the choice (spec 009); nothing in the side view.
    /// Never a swing or a load.
    NextCameraHeight,
    Retry,
    OpenSettings,
    CloseSettings,
    StepSetting(SettingRow, Step),
    ToggleSetting(SettingRow),
    RestoreDefaults,
    /// Shows a Settings tab (spec 011).
    ShowTab(SettingsTab),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Message)]
pub struct UiActionRequested(pub UiAction);

/// Keys this map reads each frame.
pub const MAPPED_KEYS: [KeyCode; 11] = [
    KeyCode::Enter,
    KeyCode::NumpadEnter,
    KeyCode::Space,
    KeyCode::Escape,
    KeyCode::KeyR,
    KeyCode::KeyM,
    KeyCode::KeyV,
    KeyCode::KeyC,
    KeyCode::KeyH,
    KeyCode::ArrowLeft,
    KeyCode::ArrowRight,
];

/// Menu screens, where Enter and Space activate the focused stop.
fn menu_screen(screen: UiScreen) -> bool {
    matches!(
        screen,
        UiScreen::Title
            | UiScreen::Settings
            | UiScreen::Paused
            | UiScreen::Results
            | UiScreen::LoadFailure
    )
}

/// The action a key performs on a screen (`contracts/ui-screens.md` keyboard map). Enter and
/// Space activate `focused`, the stop that has keyboard focus; with nothing focused, Enter runs
/// the screen's default action, as in spec 001. Left/Right step `focused` only when it is a
/// stepper of this screen: a Settings row, or the title's mode picker.
pub fn action_for_key(
    screen: UiScreen,
    key: KeyCode,
    focused: Option<Focusable>,
) -> Option<UiAction> {
    use UiScreen as S;
    match key {
        KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::Space => {
            if let Some(stop) = focused.filter(|_| menu_screen(screen)) {
                return Some(stop.action);
            }
            let enter = key != KeyCode::Space;
            match screen {
                S::Title | S::Results if enter => Some(UiAction::Start),
                S::Paused if enter => Some(UiAction::Resume),
                S::LoadFailure => Some(UiAction::Retry),
                _ => None,
            }
        }
        KeyCode::Escape => match screen {
            S::Settings => Some(UiAction::CloseSettings),
            S::InRound => Some(UiAction::Pause),
            S::Paused => Some(UiAction::Resume),
            S::Title | S::Results | S::LoadFailure | S::Loading => None,
        },
        KeyCode::KeyR => matches!(screen, S::Paused | S::Results).then_some(UiAction::Restart),
        KeyCode::KeyM => shortcut_screen(screen).then_some(UiAction::Mute),
        KeyCode::KeyV => shortcut_screen(screen).then_some(UiAction::ToggleReducedMotion),
        KeyCode::KeyC => shortcut_screen(screen).then_some(UiAction::ToggleCamera),
        KeyCode::KeyH => shortcut_screen(screen).then_some(UiAction::NextCameraHeight),
        KeyCode::ArrowLeft | KeyCode::ArrowRight => {
            let row = focused?.setting.filter(|row| row.is_stepper())?;
            let step = if key == KeyCode::ArrowLeft {
                Step::Previous
            } else {
                Step::Next
            };
            let action = UiAction::StepSetting(row, step);
            action_allowed(screen, action).then_some(action)
        }
        _ => None,
    }
}

/// Screens whose focus can move (the "move focus" row of the keyboard map).
fn focus_moves_on(screen: UiScreen) -> bool {
    matches!(
        screen,
        UiScreen::Title | UiScreen::Settings | UiScreen::Paused | UiScreen::Results
    )
}

/// Tab and Down move focus forward; Shift+Tab and Up move it back.
pub fn focus_step(key: KeyCode, shift: bool) -> Option<Step> {
    match key {
        KeyCode::Tab if shift => Some(Step::Previous),
        KeyCode::Tab | KeyCode::ArrowDown => Some(Step::Next),
        KeyCode::ArrowUp => Some(Step::Previous),
        _ => None,
    }
}

/// The stop after (or before) `current` in `order`, wrapping at either end. With no current
/// stop, or one not in `order`, focus goes to the first stop.
pub fn moved_focus(order: &[Entity], current: Option<Entity>, step: Step) -> Option<Entity> {
    let last = order.len().checked_sub(1)?;
    let Some(index) = current.and_then(|entity| order.iter().position(|stop| *stop == entity))
    else {
        return order.first().copied();
    };
    let next = match step {
        Step::Next if index == last => 0,
        Step::Next => index + 1,
        Step::Previous if index == 0 => last,
        Step::Previous => index - 1,
    };
    Some(order[next])
}

/// The focus stops of `screen`, in focus order.
pub fn focus_order(
    screen: UiScreen,
    stops: impl IntoIterator<Item = (Entity, FocusScope, FocusOrder)>,
) -> Vec<Entity> {
    let mut found: Vec<(FocusOrder, Entity)> = stops
        .into_iter()
        .filter(|(_, scope, _)| scope.0 == screen)
        .map(|(entity, _, order)| (order, entity))
        .collect();
    found.sort();
    found.into_iter().map(|(_, entity)| entity).collect()
}

const FOCUS_KEYS: [KeyCode; 3] = [KeyCode::Tab, KeyCode::ArrowUp, KeyCode::ArrowDown];

/// Keeps [`UiFocus`] on the current screen: its first stop when the screen opens (Settings
/// restores its last row this session, and the title opens on Start, so Enter and Space start the
/// round and the mode picker above it takes a key to reach), the next or previous stop on Tab, Shift+Tab, Up, or
/// Down. Navigation keys show the focus ring; a mouse press hides it.
#[allow(clippy::too_many_arguments)]
pub fn navigate_focus(
    initialization: Res<Initialization>,
    mut overlay: ResMut<SettingsOverlay>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut focus: ResMut<UiFocus>,
    stops: Query<(Entity, &FocusScope, &FocusOrder)>,
    focusables: Query<&Focusable>,
    layout: Query<(&Node, Option<&ChildOf>)>,
) {
    let screen = ui_screen(initialization.state(), &overlay);
    let order = focus_order(
        screen,
        stops
            .iter()
            .filter(|(entity, ..)| stop_displayed(*entity, &layout))
            .map(|(entity, scope, order)| (entity, *scope, *order)),
    );
    if focus.screen != Some(screen) {
        let opens_on = match screen {
            // Where focus was left this visit if that stop shows, else the shown tab's button.
            UiScreen::Settings => order.get(overlay.focused_row).or_else(|| {
                order.iter().find(|stop| {
                    focusables
                        .get(**stop)
                        .is_ok_and(|stop| stop.action == UiAction::ShowTab(overlay.tab))
                })
            }),
            UiScreen::Title => order.iter().find(|stop| {
                focusables
                    .get(**stop)
                    .is_ok_and(|stop| stop.action == UiAction::Start)
            }),
            _ => None,
        };
        focus.focused = opens_on.or(order.first()).copied();
        focus.screen = Some(screen);
    } else if focus.focused.is_some_and(|entity| !order.contains(&entity)) {
        focus.focused = order.first().copied();
    }

    if mouse.just_pressed(MouseButton::Left) && focus.visible {
        focus.visible = false;
    }
    if focus_moves_on(screen) {
        let shift = keyboard.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
        for key in FOCUS_KEYS {
            if keyboard.just_pressed(key)
                && let Some(step) = focus_step(key, shift)
            {
                focus.focused = moved_focus(&order, focus.focused, step);
                focus.visible = true;
            }
        }
        let on_a_setting = focus
            .focused
            .and_then(|stop| focusables.get(stop).ok())
            .is_some_and(|stop| stop.setting.is_some());
        if (screen == UiScreen::Settings || on_a_setting)
            && keyboard.any_just_pressed([KeyCode::ArrowLeft, KeyCode::ArrowRight])
            && !focus.visible
        {
            focus.visible = true;
        }
    }

    if screen == UiScreen::Settings
        && let Some(index) = focus
            .focused
            .and_then(|entity| order.iter().position(|stop| *stop == entity))
        && overlay.focused_row != index
    {
        overlay.focused_row = index;
    }
}

/// Screens where M, V, C, and H work.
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
        UiAction::Mute
        | UiAction::ToggleReducedMotion
        | UiAction::ToggleCamera
        | UiAction::NextCameraHeight => shortcut_screen(screen),
        UiAction::OpenSettings => matches!(screen, S::Title | S::Paused),
        // The mode is picked on the title only, so it cannot change during a round.
        UiAction::StepSetting(SettingRow::Difficulty, _) => screen == S::Title,
        UiAction::CloseSettings
        | UiAction::StepSetting(..)
        | UiAction::ToggleSetting(_)
        | UiAction::RestoreDefaults
        | UiAction::ShowTab(_) => screen == S::Settings,
    }
}

pub fn map_ui_keys(
    initialization: Res<Initialization>,
    overlay: Res<SettingsOverlay>,
    keyboard: Res<ButtonInput<KeyCode>>,
    focus: Res<UiFocus>,
    stops: Query<&Focusable>,
    mut actions: MessageWriter<UiActionRequested>,
) {
    let screen = ui_screen(initialization.state(), &overlay);
    let focused = focus
        .focused
        .and_then(|entity| stops.get(entity).ok())
        .copied();
    for key in MAPPED_KEYS {
        if keyboard.just_pressed(key)
            && let Some(action) = action_for_key(screen, key, focused)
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
    mode: Option<Res<InputMode>>,
    mut settings: ResMut<PlayerSettings>,
    mut overlay: ResMut<SettingsOverlay>,
    mut actions: MessageReader<UiActionRequested>,
    mut writers: RoundRequestWriters,
) {
    let state = initialization.state();
    let prefers_reduced_motion = system_motion.is_some_and(|pref| pref.prefers_reduced_motion);
    let touch_ui = mode.is_some_and(|mode| mode.touch_controls());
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
            UiAction::ToggleCamera => settings.camera_view = settings.camera_view.next(),
            UiAction::NextCameraHeight => {
                // Read first, so that a press in the side view does not count as a change to save.
                if settings.camera_view == CameraView::Plate {
                    settings.camera_height = settings.camera_height.next();
                }
            }
            UiAction::OpenSettings => {
                overlay.open_from(screen);
            }
            UiAction::CloseSettings => {
                overlay.close();
                // Closing consumes this frame's round request so it cannot fall through to pause.
                round_request_sent = true;
            }
            UiAction::StepSetting(row, step) => apply_step(&mut settings, row, step, touch_ui),
            UiAction::ToggleSetting(row) => apply_toggle(&mut settings, row),
            UiAction::RestoreDefaults => settings.restore_defaults(),
            UiAction::ShowTab(tab) => overlay.tab = tab,
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::input::keyboard::KeyCode;
    use bevy::prelude::*;

    use super::{
        UiAction, UiActionRequested, action_allowed, action_for_key, dispatch_ui_actions,
        focus_order, focus_step, map_ui_keys, moved_focus, navigate_focus,
    };
    use crate::app::{AssetsReady, GameRulesSet, Initialization, build_app};
    use crate::game::state::RoundState;
    use crate::game::{PauseRequested, StartRound, SwingRequested};
    use crate::platform::persistence::PlayerSettings;
    use crate::presentation::input::GameplayInputPlugin;
    use crate::presentation::ui::screens::{assign_focus_order, spawn_screens};
    use crate::presentation::ui::settings::{SettingRow, SettingsTab, Step, spawn_settings};
    use crate::presentation::ui::widgets::{FocusOrder, FocusScope, Focusable, UiFocus};
    use crate::presentation::ui::{ReturnTo, SettingsOverlay, UiScreen};

    fn stepper(row: SettingRow) -> Focusable {
        Focusable {
            action: UiAction::StepSetting(row, Step::Next),
            setting: Some(row),
        }
    }

    fn toggle(row: SettingRow) -> Focusable {
        Focusable {
            action: UiAction::ToggleSetting(row),
            setting: Some(row),
        }
    }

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
    fn c_toggles_the_camera_everywhere_but_loading_and_failure() {
        assert!(super::MAPPED_KEYS.contains(&KeyCode::KeyC));
        for screen in ALL_SCREENS {
            let works = !matches!(screen, UiScreen::Loading | UiScreen::LoadFailure);
            assert_eq!(
                key(screen, KeyCode::KeyC),
                works.then_some(UiAction::ToggleCamera),
                "{screen:?}"
            );
            assert_eq!(
                action_allowed(screen, UiAction::ToggleCamera),
                works,
                "{screen:?}"
            );
        }
    }

    #[test]
    fn toggle_camera_flips_and_changes_the_saved_settings() {
        use crate::platform::persistence::CameraView;

        /// Frames on which the persistence plugin's save condition held.
        #[derive(Resource, Default)]
        struct Saves(usize);
        fn count_saves(settings: Res<PlayerSettings>, mut saves: ResMut<Saves>) {
            if settings.is_changed() && !settings.is_added() {
                saves.0 += 1;
            }
        }

        let mut app = settings_app(ReturnTo::Title);
        app.world_mut()
            .write_message(UiActionRequested(UiAction::CloseSettings));
        app.update();
        app.init_resource::<Saves>()
            .add_systems(Update, count_saves.after(dispatch_ui_actions));
        app.update();
        let quiet = app.world().resource::<Saves>().0;
        for (presses, expected) in [(1, CameraView::Side), (2, CameraView::Plate)] {
            app.world_mut()
                .write_message(UiActionRequested(UiAction::ToggleCamera));
            app.update();
            assert_eq!(
                app.world().resource::<PlayerSettings>().camera_view,
                expected
            );
            assert_eq!(
                app.world().resource::<Saves>().0,
                quiet + presses,
                "each press is saved"
            );
        }
    }

    #[test]
    fn c_during_a_pitch_with_the_load_held_only_changes_the_view() {
        use crate::platform::persistence::CameraView;
        use crate::presentation::input::LoadControl;

        let mut app = focus_app();
        tap(&mut app, &[KeyCode::Enter]);
        assert_eq!(state(&app), RoundState::Ready);
        run_fixed_until(&mut app, RoundState::PitchInFlight);

        // Hold the load, then press C twice while it is held.
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::ShiftLeft);
        app.update();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .clear();
        let load = *app.world().resource::<LoadControl>();
        assert!(load.started_step().is_some(), "the load is held");

        for expected in [CameraView::Side, CameraView::Plate] {
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(KeyCode::KeyC);
            app.update();
            let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            input.release(KeyCode::KeyC);
            input.clear();
            app.update();

            assert_eq!(
                app.world().resource::<PlayerSettings>().camera_view,
                expected
            );
            assert_eq!(swings(&app), 0, "C is never a swing");
            assert_eq!(
                *app.world().resource::<LoadControl>(),
                load,
                "C leaves the load as it was"
            );
            assert_eq!(state(&app), RoundState::PitchInFlight);
        }
    }

    // --- Spec 009 T018: H steps the camera height (contracts/camera-height.md `The H key`) ---

    use crate::platform::persistence::{CameraHeight, CameraView};

    #[test]
    fn h_steps_the_camera_height_everywhere_but_loading_and_failure() {
        assert!(super::MAPPED_KEYS.contains(&KeyCode::KeyH));
        for screen in ALL_SCREENS {
            let works = !matches!(screen, UiScreen::Loading | UiScreen::LoadFailure);
            assert_eq!(
                key(screen, KeyCode::KeyH),
                works.then_some(UiAction::NextCameraHeight),
                "{screen:?}"
            );
            assert_eq!(
                action_allowed(screen, UiAction::NextCameraHeight),
                works,
                "{screen:?}"
            );
        }
    }

    /// On every screen where C works: H steps and saves in the plate view, and does nothing, not
    /// even a save, in the side view. C, V, M and the height leave each other alone.
    #[test]
    fn h_steps_and_saves_in_the_plate_view_on_every_screen_and_does_nothing_in_the_side_view() {
        #[derive(Resource, Default)]
        struct Saves(usize);
        // The persistence plugin's own save condition.
        fn count_saves(settings: Res<PlayerSettings>, mut saves: ResMut<Saves>) {
            if settings.is_changed() && !settings.is_added() {
                saves.0 += 1;
            }
        }

        let mut app = focus_app();
        app.init_resource::<Saves>()
            .add_systems(Update, count_saves.after(dispatch_ui_actions));
        let screen = |app: &App| {
            crate::presentation::ui::ui_screen(
                state(app),
                app.world().resource::<SettingsOverlay>(),
            )
        };
        let settings = |app: &App| *app.world().resource::<PlayerSettings>();
        let saves = |app: &App| app.world().resource::<Saves>().0;
        let check = |app: &mut App, expected: UiScreen| {
            assert_eq!(screen(app), expected);
            app.update();
            let before = settings(app);
            assert_eq!(before.camera_view, CameraView::Plate);
            for presses in 1..=3 {
                let (height, saved) = (settings(app).camera_height, saves(app));
                tap(app, &[KeyCode::KeyH]);
                let after = settings(app);
                assert_eq!(after.camera_height, height.next(), "{expected:?} {presses}");
                assert_eq!(saves(app), saved + 1, "{expected:?}: saved");
            }
            assert_eq!(
                settings(app),
                before,
                "{expected:?}: round to where it began"
            );

            tap(app, &[KeyCode::KeyC]);
            let side = settings(app);
            assert_eq!(side.camera_view, CameraView::Side);
            assert_eq!(side.camera_height, before.camera_height, "C keeps it");
            let saved = saves(app);
            tap(app, &[KeyCode::KeyH]);
            assert_eq!(
                settings(app),
                side,
                "{expected:?}: nothing in the side view"
            );
            assert_eq!(saves(app), saved, "{expected:?}: and nothing to save");
            tap(app, &[KeyCode::KeyC]);
            for other in [KeyCode::KeyV, KeyCode::KeyM] {
                tap(app, &[other]);
                assert_eq!(settings(app).camera_height, before.camera_height);
                tap(app, &[other]);
            }
            assert_eq!(settings(app).camera_view, CameraView::Plate);
            assert_eq!(screen(app), expected, "no key here leaves the screen");
            assert_eq!(swings(app), 0);
        };

        check(&mut app, UiScreen::Title);
        click(&mut app, UiAction::OpenSettings);
        check(&mut app, UiScreen::Settings);
        click(&mut app, UiAction::CloseSettings);
        tap(&mut app, &[KeyCode::Enter]);
        check(&mut app, UiScreen::InRound);
        tap(&mut app, &[KeyCode::Escape]);
        check(&mut app, UiScreen::Paused);
        tap(&mut app, &[KeyCode::Escape]);
        for _ in 0..10 {
            run_fixed_until(&mut app, RoundState::PitchInFlight);
            let fixed_step = app.world().resource::<crate::app::RuleClock>().step();
            app.world_mut().write_message(SwingRequested {
                fixed_step,
                load_started_step: None,
            });
            app.update();
            while matches!(state(&app), RoundState::PitchInFlight | RoundState::Result) {
                app.world_mut().run_schedule(FixedUpdate);
                app.update();
            }
        }
        app.world_mut().resource_mut::<SwingCount>().0 = 0;
        check(&mut app, UiScreen::Results);
    }

    /// H in the windup, on the pitch, with the load held and during a hit changes the picture only.
    #[test]
    fn h_during_a_round_is_never_a_swing_or_a_load() {
        use crate::app::{PresentationSnapshot, RuleClock};
        use crate::presentation::input::LoadControl;

        let mut app = focus_app();
        tap(&mut app, &[KeyCode::Enter]);
        assert_eq!(state(&app), RoundState::Ready);
        let press_h = |app: &mut App, moment: &str| {
            let facts = |app: &App| {
                let snapshot = app.world().resource::<PresentationSnapshot>();
                (
                    state(app),
                    snapshot.swing_number,
                    snapshot.score,
                    app.world().resource::<RuleClock>().step(),
                    *app.world().resource::<LoadControl>(),
                    swings(app),
                )
            };
            let before = facts(app);
            let height = app.world().resource::<PlayerSettings>().camera_height;
            // Not `tap`, which would let go of a held load.
            let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            input.press(KeyCode::KeyH);
            app.update();
            let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            input.release(KeyCode::KeyH);
            input.clear();
            app.update();
            assert_eq!(facts(app), before, "{moment}");
            let now = app.world().resource::<PlayerSettings>().camera_height;
            assert_eq!(now, height.next(), "{moment}");
        };
        for _ in 0..40 {
            app.world_mut().run_schedule(FixedUpdate);
        }
        app.update();
        press_h(&mut app, "the windup");
        run_fixed_until(&mut app, RoundState::PitchInFlight);
        press_h(&mut app, "a pitch");
        assert!(
            app.world()
                .resource::<LoadControl>()
                .started_step()
                .is_none()
        );

        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::ShiftLeft);
        app.update();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .clear();
        let load = *app.world().resource::<LoadControl>();
        assert!(load.started_step().is_some(), "the load is held");
        press_h(&mut app, "a held load");

        for _ in 0..crate::app::PITCH_IDEAL_CONTACT_STEP {
            app.world_mut().run_schedule(FixedUpdate);
        }
        let fixed_step = app.world().resource::<RuleClock>().step();
        app.world_mut().write_message(SwingRequested {
            fixed_step,
            load_started_step: None,
        });
        app.update();
        run_fixed_until(&mut app, RoundState::Result);
        // The load is done with on the frame after the hit, H or not.
        app.update();
        assert!(
            app.world()
                .get_resource::<crate::app::HitFlightCue>()
                .is_some(),
            "a hit"
        );
        press_h(&mut app, "a hit");
        assert_eq!(
            app.world().resource::<PlayerSettings>().camera_height,
            CameraHeight::Middle.next(),
            "four steps on"
        );
    }

    #[test]
    fn every_mapped_key_action_is_allowed_on_its_screen() {
        let mut app = focus_app();
        for screen in ALL_SCREENS {
            // Nothing focused, or any of the screen's own stops.
            let mut stops = vec![None];
            let world = app.world_mut();
            stops.extend(
                world
                    .query::<(&FocusScope, &Focusable)>()
                    .iter(world)
                    .filter(|(scope, _)| scope.0 == screen)
                    .map(|(_, stop)| Some(*stop)),
            );
            for mapped in super::MAPPED_KEYS {
                for focused in &stops {
                    if let Some(action) = action_for_key(screen, mapped, *focused) {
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

    // -----------------------------------------------------------------------------------------
    // Focus (US5)

    #[test]
    fn enter_and_space_activate_the_focused_stop() {
        let settings = Focusable::action(UiAction::OpenSettings);
        for key_code in [KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::Space] {
            for screen in [UiScreen::Title, UiScreen::Paused] {
                assert_eq!(
                    action_for_key(screen, key_code, Some(settings)),
                    Some(UiAction::OpenSettings),
                    "{screen:?} {key_code:?}"
                );
            }
            assert_eq!(
                action_for_key(
                    UiScreen::Settings,
                    key_code,
                    Some(toggle(SettingRow::TimingMeter))
                ),
                Some(UiAction::ToggleSetting(SettingRow::TimingMeter))
            );
            assert_eq!(
                action_for_key(
                    UiScreen::Settings,
                    key_code,
                    Some(stepper(SettingRow::Volume))
                ),
                Some(UiAction::StepSetting(SettingRow::Volume, Step::Next)),
                "activating a stepper steps it forward"
            );
            assert_eq!(
                action_for_key(UiScreen::InRound, key_code, Some(settings)),
                None,
                "a stale focus never acts during play"
            );
        }
    }

    #[test]
    fn enter_with_nothing_focused_runs_the_default_but_space_does_not() {
        assert_eq!(key(UiScreen::Title, KeyCode::Enter), Some(UiAction::Start));
        assert_eq!(
            key(UiScreen::Paused, KeyCode::Enter),
            Some(UiAction::Resume)
        );
        assert_eq!(
            key(UiScreen::Results, KeyCode::Enter),
            Some(UiAction::Start)
        );
        for screen in [
            UiScreen::Title,
            UiScreen::Settings,
            UiScreen::InRound,
            UiScreen::Paused,
            UiScreen::Results,
            UiScreen::Loading,
        ] {
            assert_eq!(key(screen, KeyCode::Space), None, "{screen:?}");
        }
        assert_eq!(
            key(UiScreen::LoadFailure, KeyCode::Space),
            Some(UiAction::Retry)
        );
    }

    #[test]
    fn left_and_right_step_only_a_focused_stepper_in_settings() {
        for row in SettingRow::ALL.into_iter().filter(|row| row.is_stepper()) {
            assert_eq!(
                action_for_key(UiScreen::Settings, KeyCode::ArrowLeft, Some(stepper(row))),
                Some(UiAction::StepSetting(row, Step::Previous))
            );
            assert_eq!(
                action_for_key(UiScreen::Settings, KeyCode::ArrowRight, Some(stepper(row))),
                Some(UiAction::StepSetting(row, Step::Next))
            );
        }
        for arrow in [KeyCode::ArrowLeft, KeyCode::ArrowRight] {
            assert_eq!(key(UiScreen::Settings, arrow), None, "nothing focused");
            assert_eq!(
                action_for_key(
                    UiScreen::Settings,
                    arrow,
                    Some(toggle(SettingRow::CameraShake))
                ),
                None,
                "toggles flip on activate only"
            );
            assert_eq!(
                action_for_key(
                    UiScreen::Settings,
                    arrow,
                    Some(Focusable::action(UiAction::RestoreDefaults))
                ),
                None
            );
            for screen in [UiScreen::Title, UiScreen::Paused, UiScreen::InRound] {
                assert_eq!(
                    action_for_key(screen, arrow, Some(stepper(SettingRow::Theme))),
                    None,
                    "{screen:?}"
                );
            }
        }
    }

    #[test]
    fn tab_down_move_forward_and_shift_tab_up_move_back_with_wrap() {
        assert_eq!(focus_step(KeyCode::Tab, false), Some(Step::Next));
        assert_eq!(focus_step(KeyCode::ArrowDown, false), Some(Step::Next));
        assert_eq!(focus_step(KeyCode::Tab, true), Some(Step::Previous));
        assert_eq!(focus_step(KeyCode::ArrowUp, false), Some(Step::Previous));
        assert_eq!(focus_step(KeyCode::ArrowLeft, false), None);

        let order: Vec<Entity> = (1..=3)
            .map(Entity::from_raw_u32)
            .map(Option::unwrap)
            .collect();
        assert_eq!(
            moved_focus(&order, Some(order[0]), Step::Next),
            Some(order[1])
        );
        assert_eq!(
            moved_focus(&order, Some(order[2]), Step::Next),
            Some(order[0])
        );
        assert_eq!(
            moved_focus(&order, Some(order[0]), Step::Previous),
            Some(order[2])
        );
        assert_eq!(moved_focus(&order, None, Step::Previous), Some(order[0]));
        assert_eq!(moved_focus(&[], None, Step::Next), None);
    }

    fn focus_app() -> App {
        let mut app = build_app();
        app.init_resource::<PlayerSettings>()
            .init_resource::<SettingsOverlay>()
            .init_resource::<UiFocus>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<SwingCount>()
            .add_message::<UiActionRequested>()
            .add_plugins(GameplayInputPlugin)
            .add_systems(
                Startup,
                (spawn_screens, spawn_settings, assign_focus_order).chain(),
            )
            .add_systems(
                Update,
                (navigate_focus, map_ui_keys, dispatch_ui_actions)
                    .chain()
                    .before(GameRulesSet),
            )
            .add_systems(Update, count_swings.after(GameRulesSet));
        app.world_mut().write_message(AssetsReady);
        app.update();
        app
    }

    #[derive(Resource, Default)]
    struct SwingCount(usize);

    fn count_swings(mut swings: MessageReader<SwingRequested>, mut count: ResMut<SwingCount>) {
        count.0 += swings.read().count();
    }

    fn swings(app: &App) -> usize {
        app.world().resource::<SwingCount>().0
    }

    fn state(app: &App) -> RoundState {
        app.world().resource::<Initialization>().state()
    }

    fn tap(app: &mut App, keys: &[KeyCode]) {
        let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        for key in keys {
            input.press(*key);
        }
        app.update();
        let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        input.release_all();
        input.clear();
    }

    /// A click on a menu button: the press `update_buttons` turns into the button's action.
    fn click(app: &mut App, action: UiAction) {
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        app.world_mut().write_message(UiActionRequested(action));
        app.update();
        let mut mouse = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
        mouse.release_all();
        mouse.clear();
    }

    fn focused_action(app: &mut App) -> Option<UiAction> {
        let focused = app.world().resource::<UiFocus>().focused?;
        app.world()
            .get::<Focusable>(focused)
            .map(|stop| stop.action)
    }

    fn screen_actions(app: &mut App, screen: UiScreen) -> Vec<UiAction> {
        let world = app.world_mut();
        let stops: Vec<_> = world
            .query::<(Entity, &FocusScope, &FocusOrder)>()
            .iter(world)
            .map(|(entity, scope, order)| (entity, *scope, *order))
            .collect();
        focus_order(screen, stops)
            .into_iter()
            .map(|entity| world.get::<Focusable>(entity).unwrap().action)
            .collect()
    }

    #[test]
    fn each_menus_focus_order_matches_the_contract() {
        let mut app = focus_app();
        assert_eq!(
            screen_actions(&mut app, UiScreen::Title),
            [PICK, UiAction::Start, UiAction::OpenSettings],
            "the mode comes first (spec 008)"
        );
        assert_eq!(
            screen_actions(&mut app, UiScreen::Paused),
            [
                UiAction::Resume,
                UiAction::Restart,
                UiAction::OpenSettings,
                UiAction::Title
            ]
        );
        assert_eq!(
            screen_actions(&mut app, UiScreen::Results),
            [UiAction::Start, UiAction::Title]
        );
        assert_eq!(
            screen_actions(&mut app, UiScreen::LoadFailure),
            [UiAction::Retry]
        );
        let mut settings: Vec<UiAction> = SettingRow::ALL
            .into_iter()
            .map(|row| {
                if row.is_stepper() {
                    stepper(row).action
                } else {
                    toggle(row).action
                }
            })
            .collect();
        settings.extend([UiAction::CloseSettings, UiAction::RestoreDefaults]);
        // Spec 011: the tabs come first, then every row tab by tab (only the shown tab's rows are
        // stops; see the Settings tests).
        let mut tabbed: Vec<UiAction> = SettingsTab::ALL.map(UiAction::ShowTab).to_vec();
        tabbed.extend(settings);
        assert_eq!(screen_actions(&mut app, UiScreen::Settings), tabbed);
    }

    #[test]
    fn the_primary_action_gets_focus_and_keys_move_it() {
        let mut app = focus_app();
        app.update();
        assert_eq!(focused_action(&mut app), Some(UiAction::Start));
        assert!(
            !app.world().resource::<UiFocus>().visible,
            "no ring before a key press"
        );

        tap(&mut app, &[KeyCode::Tab]);
        assert_eq!(focused_action(&mut app), Some(UiAction::OpenSettings));
        assert!(app.world().resource::<UiFocus>().visible);
        tap(&mut app, &[KeyCode::ShiftLeft, KeyCode::Tab]);
        assert_eq!(focused_action(&mut app), Some(UiAction::Start));
        tap(&mut app, &[KeyCode::ArrowUp]);
        assert_eq!(focused_action(&mut app), Some(PICK));
        tap(&mut app, &[KeyCode::ArrowUp]);
        assert_eq!(
            focused_action(&mut app),
            Some(UiAction::OpenSettings),
            "wraps"
        );

        // Enter activates Settings, whose General tab takes focus (spec 011); Down past the other
        // tabs to Batter, then Right steps it.
        tap(&mut app, &[KeyCode::Enter]);
        assert!(app.world().resource::<SettingsOverlay>().open);
        app.update();
        assert_eq!(
            focused_action(&mut app),
            Some(UiAction::ShowTab(SettingsTab::General))
        );
        for _ in SettingsTab::ALL {
            tap(&mut app, &[KeyCode::ArrowDown]);
        }
        tap(&mut app, &[KeyCode::ArrowRight]);
        assert_eq!(
            app.world().resource::<PlayerSettings>().batter_hand,
            crate::game::pitching::Hand::Left
        );
        assert_eq!(state(&app), RoundState::Title);

        // Escape returns to Title on its primary action; reopening restores the Batter row.
        tap(&mut app, &[KeyCode::Escape]);
        app.update();
        assert_eq!(focused_action(&mut app), Some(UiAction::Start));
        click(&mut app, UiAction::OpenSettings);
        app.update();
        assert_eq!(
            focused_action(&mut app),
            Some(stepper(SettingRow::Batter).action)
        );
        assert!(
            !app.world().resource::<UiFocus>().visible,
            "a click hides the ring"
        );
    }

    fn run_fixed_until(app: &mut App, target: RoundState) {
        let mut guard = 0;
        while state(app) != target {
            app.world_mut().run_schedule(FixedUpdate);
            guard += 1;
            assert!(guard < 100_000, "never reached {target:?}");
        }
    }

    fn pause_in_flight(app: &mut App) {
        run_fixed_until(app, RoundState::PitchInFlight);
        tap(app, &[KeyCode::Escape]);
        assert_eq!(state(app), RoundState::Paused);
    }

    #[test]
    fn starting_or_resuming_by_click_or_space_never_swings() {
        let mut app = focus_app();

        // Start by Space (focused Start), then Resume by Space and by click mid-pitch.
        tap(&mut app, &[KeyCode::Space]);
        assert_eq!(state(&app), RoundState::Ready);
        pause_in_flight(&mut app);
        tap(&mut app, &[KeyCode::Space]);
        assert_eq!(state(&app), RoundState::PitchInFlight);
        pause_in_flight(&mut app);
        click(&mut app, UiAction::Resume);
        assert_eq!(state(&app), RoundState::PitchInFlight);
        assert_eq!(swings(&app), 0);

        // The counter does see a real swing.
        tap(&mut app, &[KeyCode::Space]);
        assert_eq!(swings(&app), 1);

        // Play again by Space and by click from Results.
        for play_again_by_click in [false, true] {
            while state(&app) != RoundState::Complete {
                if state(&app) == RoundState::PitchInFlight {
                    tap(&mut app, &[KeyCode::Space]);
                }
                app.world_mut().run_schedule(FixedUpdate);
            }
            app.update();
            let before = swings(&app);
            if play_again_by_click {
                click(&mut app, UiAction::Start);
            } else {
                tap(&mut app, &[KeyCode::Space]);
            }
            assert_ne!(state(&app), RoundState::Complete, "play again ran");
            assert_eq!(swings(&app), before);
        }

        // Start by click from Title.
        tap(&mut app, &[KeyCode::Escape]);
        click(&mut app, UiAction::Title);
        assert_eq!(state(&app), RoundState::Title);
        let before = swings(&app);
        click(&mut app, UiAction::Start);
        assert_eq!(state(&app), RoundState::Ready);
        assert_eq!(swings(&app), before);
    }

    // --- Spec 008 T045: the mode picker is the title's alone (FR-023) ---

    const PICK: UiAction = UiAction::StepSetting(SettingRow::Difficulty, Step::Next);

    #[test]
    fn the_mode_steps_on_the_title_only_and_no_other_row_steps_there() {
        assert!(!SettingRow::ALL.contains(&SettingRow::Difficulty));
        for screen in ALL_SCREENS {
            let on_title = screen == UiScreen::Title;
            for (arrow, step) in [
                (KeyCode::ArrowLeft, Step::Previous),
                (KeyCode::ArrowRight, Step::Next),
            ] {
                let pick = UiAction::StepSetting(SettingRow::Difficulty, step);
                assert_eq!(action_allowed(screen, pick), on_title, "{screen:?}");
                assert_eq!(
                    action_for_key(screen, arrow, Some(stepper(SettingRow::Difficulty))),
                    on_title.then_some(pick),
                    "{screen:?}"
                );
            }
        }
        for row in SettingRow::ALL {
            for action in [
                UiAction::StepSetting(row, Step::Next),
                UiAction::ToggleSetting(row),
            ] {
                assert!(!action_allowed(UiScreen::Title, action), "{row:?}");
            }
            assert_eq!(
                action_for_key(UiScreen::Title, KeyCode::ArrowRight, Some(stepper(row))),
                None,
                "{row:?}"
            );
        }
    }

    #[test]
    fn the_picker_changes_the_mode_on_the_title_and_not_during_a_round() {
        use crate::game::pitching::Difficulty;

        let mut app = focus_app();
        let picked = |app: &App| app.world().resource::<PlayerSettings>().difficulty;
        tap(&mut app, &[KeyCode::ArrowRight]);
        assert_eq!(picked(&app), Difficulty::Starter, "Start has focus");
        tap(&mut app, &[KeyCode::ArrowUp]);
        tap(&mut app, &[KeyCode::ArrowRight]);
        assert_eq!(picked(&app), Difficulty::Medium);
        assert!(app.world().resource::<UiFocus>().visible);
        tap(&mut app, &[KeyCode::ArrowLeft]);
        assert_eq!(picked(&app), Difficulty::Starter);
        tap(&mut app, &[KeyCode::Enter]);
        assert_eq!(picked(&app), Difficulty::Medium, "Enter steps the picker");
        assert_eq!(state(&app), RoundState::Title);
        tap(&mut app, &[KeyCode::ArrowDown]);
        tap(&mut app, &[KeyCode::Enter]);
        assert_eq!(state(&app), RoundState::Ready, "and starts from Start");

        app.world_mut().write_message(UiActionRequested(PICK));
        app.update();
        assert_eq!(picked(&app), Difficulty::Medium, "refused in a round");
    }

    #[test]
    fn the_title_opens_on_start_so_enter_and_space_start_the_round() {
        for start in [KeyCode::Enter, KeyCode::Space] {
            let mut app = focus_app();
            tap(&mut app, &[start]);
            assert_eq!(state(&app), RoundState::Ready, "{start:?}");
        }
    }
}
