pub mod hud;
pub mod input_map;
#[cfg(test)]
pub(crate) mod layout_support;
pub mod roles;
pub mod screens;
pub mod settings;
pub mod widgets;

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::app::{GameRulesSet, Initialization, Outcome};
use crate::game::SuspendRequested;
use crate::game::hitting::{FieldZone, HitType, LoadTiming};
use crate::game::state::RoundState;
use crate::game::swing::TimingClass;
use crate::platform::persistence::{PlayerSettings, UiSize};
use crate::presentation::input::LoadControl;
use crate::presentation::theme::{
    ActiveTheme, GameFonts, MAX_VIEWPORT_SCALE, MIN_VIEWPORT_SCALE, REFERENCE_HEIGHT,
    sync_active_theme,
};
use crate::presentation::touch::InputMode;
use input_map::{UiActionRequested, dispatch_ui_actions, map_ui_keys, navigate_focus};
use roles::restyle;
use widgets::{UiFocus, update_buttons};

/// The screen the player sees, derived each frame from `RoundState` and [`SettingsOverlay`]
/// (`contracts/ui-screens.md` state table).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UiScreen {
    Loading,
    LoadFailure,
    Title,
    Settings,
    /// Ready, PitchInFlight, and Result.
    InRound,
    Paused,
    Results,
}

/// Where Back or Escape returns from Settings.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum ReturnTo {
    #[default]
    Title,
    Paused,
}

/// UI-only settings overlay; never a `RoundState`, so a paused round stays frozen beneath it.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SettingsOverlay {
    pub open: bool,
    pub return_to: ReturnTo,
    /// Focused position in the Settings focus order; restored when reopened this session.
    pub focused_row: usize,
    /// The Settings tab shown; General until the player picks another this visit (spec 011).
    pub tab: settings::SettingsTab,
}

impl SettingsOverlay {
    /// Opens from Title or Paused; returns whether it opened.
    pub fn open_from(&mut self, screen: UiScreen) -> bool {
        let return_to = match screen {
            UiScreen::Title => ReturnTo::Title,
            UiScreen::Paused => ReturnTo::Paused,
            _ => return false,
        };
        self.open = true;
        self.return_to = return_to;
        true
    }

    pub fn close(&mut self) {
        self.open = false;
    }
}

pub fn ui_screen(state: RoundState, overlay: &SettingsOverlay) -> UiScreen {
    let can_show_settings = matches!(
        (state, overlay.return_to),
        (RoundState::Title, ReturnTo::Title) | (RoundState::Paused, ReturnTo::Paused)
    );
    if overlay.open && can_show_settings {
        return UiScreen::Settings;
    }
    match state {
        RoundState::Loading => UiScreen::Loading,
        RoundState::LoadFailure => UiScreen::LoadFailure,
        RoundState::Title => UiScreen::Title,
        RoundState::Ready | RoundState::PitchInFlight | RoundState::Result => UiScreen::InRound,
        RoundState::Paused => UiScreen::Paused,
        RoundState::Complete => UiScreen::Results,
    }
}

/// Closes Settings if the round left the screen it was opened from (for example, a load retry).
fn close_settings_outside_menus(
    initialization: Res<Initialization>,
    mut overlay: ResMut<SettingsOverlay>,
) {
    if overlay.open && ui_screen(initialization.state(), &overlay) != UiScreen::Settings {
        overlay.close();
    }
}

/// `UiScale` for a logical window height and interface size (research R7).
pub fn ui_scale_for(window_logical_height: f32, size: UiSize) -> f32 {
    let viewport =
        (window_logical_height / REFERENCE_HEIGHT).clamp(MIN_VIEWPORT_SCALE, MAX_VIEWPORT_SCALE);
    viewport * size.factor()
}

fn update_ui_scale(
    windows: Query<&Window, With<PrimaryWindow>>,
    settings: Res<PlayerSettings>,
    mut ui_scale: ResMut<UiScale>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    if window.height() <= 0.0 {
        return;
    }
    let scale = ui_scale_for(window.height(), settings.ui_size);
    if (ui_scale.0 - scale).abs() > f32::EPSILON {
        ui_scale.0 = scale;
    }
}

/// Menus switch to their compact arrangement below this logical window height. Supported desktop
/// windows start at 540, so desktop layouts never change (research R7).
pub const COMPACT_BELOW_HEIGHT: f32 = 540.0;

/// Whether a window `logical_height` pixels tall uses the compact menu arrangement.
pub fn compact(logical_height: f32) -> bool {
    logical_height < COMPACT_BELOW_HEIGHT
}

/// Whether the rotate overlay shows: a phone or tablet held upright (`InputMode::portrait`).
pub fn overlay_shown(
    mode: Option<&InputMode>,
    windows: &Query<&Window, With<PrimaryWindow>>,
) -> bool {
    mode.is_some_and(|mode| {
        windows
            .single()
            .is_ok_and(|window| mode.portrait(window.size()))
    })
}

/// Run condition: menu input runs only while the rotate overlay is hidden.
fn overlay_hidden(
    mode: Option<Res<InputMode>>,
    windows: Query<&Window, With<PrimaryWindow>>,
) -> bool {
    !overlay_shown(mode.as_deref(), &windows)
}

/// Pauses the round once on entering portrait; any load ends with the pause.
fn suspend_on_entering_portrait(
    mode: Option<Res<InputMode>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut was_shown: Local<bool>,
    mut suspend: MessageWriter<SuspendRequested>,
) {
    let shown = overlay_shown(mode.as_deref(), &windows);
    if shown && !*was_shown {
        suspend.write(SuspendRequested);
    }
    *was_shown = shown;
}

pub struct GameplayUiPlugin;

impl Plugin for GameplayUiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SettingsOverlay>();
        app.init_resource::<ActiveTheme>();
        app.init_resource::<GameFonts>();
        app.init_resource::<UiFocus>();
        app.init_resource::<hud::ResultFeedback>();
        app.init_resource::<hud::ZoneLabelFade>();
        app.init_resource::<LoadControl>();
        app.init_resource::<PlayerSettings>();
        app.add_message::<UiActionRequested>();
        app.add_systems(
            Startup,
            (
                hud::spawn_hud,
                hud::spawn_result_feedback,
                hud::spawn_load_gauge,
                hud::spawn_zone_labels,
                hud::spawn_pause_control,
                screens::spawn_screens,
                settings::spawn_settings,
                screens::assign_focus_order,
            )
                .chain(),
        );
        app.add_systems(
            Update,
            (
                navigate_focus,
                map_ui_keys,
                update_buttons,
                dispatch_ui_actions,
            )
                .chain()
                .run_if(overlay_hidden)
                .before(GameRulesSet),
        );
        app.add_systems(Update, suspend_on_entering_portrait.before(GameRulesSet));
        app.add_systems(
            Update,
            (
                // The HUD and menus (a tuple holds at most 20 systems, so two run in order).
                (
                    close_settings_outside_menus,
                    sync_active_theme,
                    update_ui_scale,
                    hud::apply_hud_layout,
                    hud::update_hud,
                    hud::update_controls_reminder,
                    hud::update_pause_control,
                    hud::track_result_entrance,
                    hud::update_result_feedback,
                    hud::update_load_gauge,
                    screens::update_screens,
                    screens::update_results_table,
                    screens::update_controls_lists,
                    screens::scroll_menus,
                    screens::apply_compact_layout,
                    screens::update_rotate_overlay,
                    settings::update_settings_panel,
                    settings::apply_compact_settings,
                    settings::show_preview_where_it_fits,
                    settings::apply_compact_settings_frame,
                )
                    .chain(),
                // Styling, and the two pictures, which no theme changes.
                (
                    settings::show_pictures_on_their_tab,
                    settings::update_bat_picture,
                    settings::update_batter_picture,
                    widgets::update_focus_ring,
                    restyle,
                    // After restyle, which writes the theme's gaps.
                    widgets::apply_touch_target_size,
                    // After restyle, which paints the muted tone at full opacity.
                    hud::update_zone_labels,
                )
                    .chain(),
            )
                .chain()
                .after(GameRulesSet),
        );
    }
}

/// Player-facing timing label.
pub fn timing_text(timing: TimingClass) -> &'static str {
    match timing {
        TimingClass::Early => "Early",
        TimingClass::Ideal => "Ideal",
        TimingClass::Late => "Late",
        TimingClass::Foul => "Foul",
        TimingClass::Miss => "Miss",
    }
}

/// Hit type in sentence case, for tables; the callout shows it in capitals.
pub fn hit_type_text(hit: HitType) -> &'static str {
    match hit {
        HitType::Grounder => "Grounder",
        HitType::LineDrive => "Line drive",
        HitType::FlyBall => "Fly ball",
        HitType::PopUp => "Pop-up",
    }
}

/// Field direction names (contracts/hit-readout.md).
pub fn zone_text(zone: FieldZone) -> &'static str {
    match zone {
        FieldZone::LeftLine => "Left line",
        FieldZone::LeftCenter => "Left-center",
        FieldZone::Center => "Center",
        FieldZone::RightCenter => "Right-center",
        FieldZone::RightLine => "Right line",
    }
}

pub fn load_timing_text(load: LoadTiming) -> &'static str {
    match load {
        LoadTiming::None => "None",
        LoadTiming::Tap => "Tap",
        LoadTiming::Perfect => "Perfect",
        LoadTiming::Over => "Over",
        LoadTiming::Crush => "Crush",
    }
}

pub fn outcome_text(outcome: Outcome) -> &'static str {
    match outcome {
        Outcome::InPlay => "In play",
        Outcome::HomeRun => "Home run",
        Outcome::Foul => "Foul",
        Outcome::Miss => "Miss",
    }
}

/// Shared by the PC guard tests (spec 006 US4, T023): the whole UI on a keyboard-and-mouse
/// device, so every touch-only piece added later must stay out of sight in it.
#[cfg(test)]
pub(crate) mod test_support {
    use bevy::prelude::*;
    use bevy::window::{PrimaryWindow, WindowResolution};

    use super::GameplayUiPlugin;
    use crate::app::{AssetsReady, build_app};
    use crate::presentation::animation::PlaySound;
    use crate::presentation::touch::InputMode;

    /// The headless round with the whole UI in a `width`x`height` desktop window, touch UI off,
    /// on the title screen.
    pub fn desktop_ui_app(width: u32, height: u32) -> App {
        ui_app(width, height, false)
    }

    /// The same on a phone or tablet (touch-primary, so touch UI shows from the start).
    pub fn touch_ui_app(width: u32, height: u32) -> App {
        ui_app(width, height, true)
    }

    fn ui_app(width: u32, height: u32, touch_primary: bool) -> App {
        let mut app = build_app();
        app.init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<UiScale>()
            .add_message::<PlaySound>()
            .add_plugins(GameplayUiPlugin)
            .insert_resource(InputMode::new(touch_primary));
        app.world_mut().spawn((
            Window {
                resolution: WindowResolution::new(width, height),
                ..default()
            },
            PrimaryWindow,
        ));
        app.world_mut().write_message(AssetsReady);
        app.update();
        app.update();
        app
    }

    /// Whether `entity` would be drawn: neither it nor any ancestor is hidden or `Display::None`.
    pub fn shown(world: &World, entity: Entity) -> bool {
        let mut current = Some(entity);
        while let Some(entity) = current {
            if world.get::<Visibility>(entity) == Some(&Visibility::Hidden)
                || world
                    .get::<Node>(entity)
                    .is_some_and(|node| node.display == Display::None)
            {
                return false;
            }
            current = world.get::<ChildOf>(entity).map(ChildOf::parent);
        }
        true
    }

    /// The texts of every shown `Text` entity.
    pub fn shown_texts(app: &mut App) -> Vec<String> {
        let world = app.world_mut();
        let texts: Vec<(Entity, String)> = world
            .query::<(Entity, &Text)>()
            .iter(world)
            .map(|(entity, text)| (entity, text.0.clone()))
            .collect();
        texts
            .into_iter()
            .filter(|(entity, _)| shown(world, *entity))
            .map(|(_, text)| text)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::{ReturnTo, SettingsOverlay, UiScreen, ui_scale_for, ui_screen};
    use crate::game::state::RoundState;
    use crate::platform::persistence::UiSize;

    #[test]
    fn screen_follows_the_state_table() {
        let closed = SettingsOverlay::default();
        for (state, screen) in [
            (RoundState::Loading, UiScreen::Loading),
            (RoundState::LoadFailure, UiScreen::LoadFailure),
            (RoundState::Title, UiScreen::Title),
            (RoundState::Ready, UiScreen::InRound),
            (RoundState::PitchInFlight, UiScreen::InRound),
            (RoundState::Result, UiScreen::InRound),
            (RoundState::Paused, UiScreen::Paused),
            (RoundState::Complete, UiScreen::Results),
        ] {
            assert_eq!(ui_screen(state, &closed), screen, "{state:?}");
        }

        let mut overlay = SettingsOverlay::default();
        assert!(overlay.open_from(UiScreen::Title));
        assert_eq!(ui_screen(RoundState::Title, &overlay), UiScreen::Settings);
        assert!(overlay.open_from(UiScreen::Paused));
        assert_eq!(overlay.return_to, ReturnTo::Paused);
        assert_eq!(ui_screen(RoundState::Paused, &overlay), UiScreen::Settings);
        // Settings never shows outside the screen it was opened from.
        for state in [
            RoundState::Ready,
            RoundState::PitchInFlight,
            RoundState::Result,
            RoundState::Complete,
            RoundState::LoadFailure,
            RoundState::Title,
        ] {
            assert_ne!(ui_screen(state, &overlay), UiScreen::Settings, "{state:?}");
        }

        let mut refused = SettingsOverlay::default();
        for screen in [UiScreen::InRound, UiScreen::Results, UiScreen::LoadFailure] {
            assert!(!refused.open_from(screen));
        }
        assert!(!refused.open);
    }

    #[test]
    fn ui_scale_tracks_height_and_size() {
        assert!((ui_scale_for(720.0, UiSize::Medium) - 1.0).abs() < 1e-6);
        assert!((ui_scale_for(1440.0, UiSize::Medium) - 2.0).abs() < 1e-6);
        assert!((ui_scale_for(540.0, UiSize::Medium) - 0.75).abs() < 1e-6);
        assert!(
            (ui_scale_for(300.0, UiSize::Medium) - 0.75).abs() < 1e-6,
            "clamped low"
        );
        assert!(
            (ui_scale_for(4000.0, UiSize::Medium) - 2.0).abs() < 1e-6,
            "clamped high"
        );
        assert!((ui_scale_for(720.0, UiSize::Small) - 0.85).abs() < 1e-6);
        assert!((ui_scale_for(720.0, UiSize::Large) - 1.2).abs() < 1e-6);
        assert!((ui_scale_for(1080.0, UiSize::Large) - 1.8).abs() < 1e-6);
    }
}
