//! How a finger becomes a load, a swing, or a control press (spec 006, research R1 and R2).
//!
//! Touches reach the game only as Bevy `Touches`, never as mouse events, so nothing here is counted
//! twice. Each touch is classified once, from where it **started**, as a control touch (the pause
//! control), a load-zone touch, or a swing-zone touch, and keeps that class until it ends, wherever
//! the finger slides. The zone line is the middle of the window and the saved `TouchZones` setting
//! picks which half loads.
//!
//! The pure `TouchGestures` state machine turns each frame's touches into the same two signals the
//! keyboard and mouse give: the load buttons (just pressed, held) and a swing press. The existing
//! load control and swing request then apply every rule to touch unchanged.

use std::collections::HashMap;

use bevy::ecs::system::SystemParam;
use bevy::input::InputSystems;
use bevy::input::touch::Touches;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::platform::device;
use crate::platform::persistence::{PlayerSettings, TouchZones};
use crate::presentation::ui::widgets::is_hit;

/// Inserts the input mode and keeps `touch_seen` current.
pub struct TouchPlugin;

impl Plugin for TouchPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(InputMode::new(device::touch_primary()))
            // In `PreUpdate` right after Bevy reads the touches, so the gameplay input and the
            // buttons (both in `Update`) already treat a laptop's first touch as touch.
            .add_systems(PreUpdate, note_first_touch.after(InputSystems));
    }
}

/// Whether touch-only UI shows (data-model.md `InputMode`). Not saved.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct InputMode {
    /// A phone or tablet, from the startup media query; false on native builds.
    pub touch_primary: bool,
    /// A touch has happened this visit; never turns off.
    pub touch_seen: bool,
}

impl InputMode {
    pub fn new(touch_primary: bool) -> Self {
        Self {
            touch_primary,
            touch_seen: false,
        }
    }

    /// Touch controls show on phones and tablets from the start, elsewhere after the first touch.
    pub fn touch_controls(&self) -> bool {
        self.touch_primary || self.touch_seen
    }

    /// A phone or tablet held upright (the rotate overlay shows). A desktop window of any shape
    /// is never portrait.
    pub fn portrait(&self, window_size: Vec2) -> bool {
        self.touch_primary && window_size.y > window_size.x
    }

    /// Records a touch; touch controls then stay on for the rest of the visit.
    pub fn record_touch(&mut self) {
        self.touch_seen = true;
    }
}

fn note_first_touch(touches: Res<Touches>, mut mode: ResMut<InputMode>) {
    // Only written once, so change detection fires once.
    if !mode.touch_seen && touches.any_just_pressed() {
        mode.record_touch();
    }
}

/// What a touch does, fixed for its whole life from where it started (data-model.md `TouchClass`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TouchClass {
    /// Started on an in-round touch control, or while touch controls were off: gameplay ignores it.
    Control,
    /// Started in the load zone.
    Load,
    /// Started in the swing zone.
    Swing,
}

/// What classifying a starting touch needs to know about the screen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ZoneLayout {
    /// Which half loads.
    pub zones: TouchZones,
    /// Window width in logical pixels; the zone line is its middle.
    pub window_width: f32,
    /// Touch controls show and the rotate overlay is not up; otherwise every touch is `Control`.
    pub touch_controls: bool,
}

/// Classifies a touch from its start: on a control, or with touch controls off, it is `Control`;
/// otherwise the half it started in decides. A touch exactly on the middle line is in the swing
/// zone whichever side loads (data-model.md `TouchClass`).
pub fn classify(start_x: f32, on_control: bool, layout: ZoneLayout) -> TouchClass {
    if on_control || !layout.touch_controls {
        return TouchClass::Control;
    }
    let middle = layout.window_width / 2.0;
    let load_side = match layout.zones {
        TouchZones::LeftLoads => start_x < middle,
        TouchZones::RightLoads => start_x > middle,
    };
    if load_side {
        TouchClass::Load
    } else {
        TouchClass::Swing
    }
}

/// A touch that began this frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TouchStart {
    pub id: u64,
    /// Start position in logical pixels.
    pub position: Vec2,
    /// Started inside a visible in-round touch control.
    pub on_control: bool,
}

/// One frame of touch events (data-model.md `TouchFrame`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TouchFrame {
    pub started: Vec<TouchStart>,
    /// Ids released this frame.
    pub ended: Vec<u64>,
    /// Ids canceled this frame.
    pub canceled: Vec<u64>,
}

impl TouchFrame {
    /// Reads this frame's starts, releases and cancels from Bevy's touches, sorted by id so the
    /// result never depends on hash order. `on_control` tells whether a start position lies
    /// inside a visible touch control.
    pub fn from_touches(touches: &Touches, on_control: impl Fn(Vec2) -> bool) -> Self {
        let mut started: Vec<TouchStart> = touches
            .iter_just_pressed()
            .map(|touch| TouchStart {
                id: touch.id(),
                position: touch.start_position(),
                on_control: on_control(touch.start_position()),
            })
            .collect();
        started.sort_by_key(|start| start.id);
        let sorted_ids = |ids: &mut dyn Iterator<Item = u64>| {
            let mut ids: Vec<u64> = ids.collect();
            ids.sort_unstable();
            ids
        };
        Self {
            started,
            ended: sorted_ids(&mut touches.iter_just_released().map(|touch| touch.id())),
            canceled: sorted_ids(&mut touches.iter_just_canceled().map(|touch| touch.id())),
        }
    }
}

/// This frame's touch part of the load buttons and the swing request (data-model.md
/// `TouchSignals`).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct TouchSignals {
    /// A load touch started this frame.
    pub load_just_pressed: bool,
    /// A load touch is still down after this frame.
    pub load_held: bool,
    /// A swing touch started this frame.
    pub swing_pressed: bool,
}

/// The touches still down and their classes (contracts/touch-input.md `Signals, frame by frame`).
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct TouchGestures {
    pub classes: HashMap<u64, TouchClass>,
}

impl TouchGestures {
    /// Classifies this frame's new touches, forgets released and canceled ones, and returns the
    /// signals. A canceled touch never loads or swings, even if it started this frame.
    pub fn step(&mut self, frame: &TouchFrame, layout: ZoneLayout) -> TouchSignals {
        let mut signals = TouchSignals::default();
        for start in &frame.started {
            let class = classify(start.position.x, start.on_control, layout);
            self.classes.insert(start.id, class);
            if frame.canceled.contains(&start.id) {
                continue;
            }
            match class {
                TouchClass::Load => signals.load_just_pressed = true,
                TouchClass::Swing => signals.swing_pressed = true,
                TouchClass::Control => {}
            }
        }
        for id in frame.ended.iter().chain(&frame.canceled) {
            self.classes.remove(id);
        }
        signals.load_held = self
            .classes
            .values()
            .any(|class| *class == TouchClass::Load);
        signals
    }
}

/// An in-round touch control (the pause control): a touch that starts on it never loads or
/// swings.
#[derive(Component, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct TouchControl;

/// This frame's touch input for gameplay.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct GameplayTouch {
    pub signals: TouchSignals,
    /// The rotate overlay is up: gameplay ignores touch, mouse and keyboard alike.
    pub blocked: bool,
    /// The mouse cursor is over a visible touch control, so a click there presses the control
    /// and is not a swing (FR-006), as a touch on it is not.
    pub cursor_on_control: bool,
}

/// Everything `map_swing_input` needs to turn Bevy's touches into gameplay signals.
#[derive(SystemParam)]
pub struct TouchGameplayInput<'w, 's> {
    touches: Option<Res<'w, Touches>>,
    mode: Option<Res<'w, InputMode>>,
    settings: Option<Res<'w, PlayerSettings>>,
    windows: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
    controls: Query<
        'w,
        's,
        (
            &'static ComputedNode,
            &'static UiGlobalTransform,
            &'static InheritedVisibility,
        ),
        With<TouchControl>,
    >,
    gestures: ResMut<'w, TouchGestures>,
}

impl TouchGameplayInput<'_, '_> {
    /// Builds this frame's `TouchFrame` (a start inside a visible `TouchControl` is on a control),
    /// steps the gestures, and reports whether the rotate overlay blocks gameplay.
    pub fn read(&mut self) -> GameplayTouch {
        let Ok(window) = self.windows.single() else {
            return GameplayTouch::default();
        };
        let mode = self.mode.as_deref().copied().unwrap_or_default();
        let blocked = mode.portrait(window.size());
        let controls = &self.controls;
        let on_control = |point: Option<Vec2>| {
            controls.iter().any(|(computed, transform, visibility)| {
                is_hit(computed, transform, visibility, point)
            })
        };
        // A hidden control (no touch UI) is never hit, so desktop clicks are unchanged.
        let cursor_on_control = on_control(window.physical_cursor_position());
        let Some(touches) = self.touches.as_deref() else {
            return GameplayTouch {
                blocked,
                cursor_on_control,
                ..default()
            };
        };
        // Touches are logical pixels; nodes are hit-tested in physical pixels, as for the mouse.
        let scale = window.scale_factor();
        let frame = TouchFrame::from_touches(touches, |start| on_control(Some(start * scale)));
        let layout = ZoneLayout {
            zones: self
                .settings
                .as_deref()
                .map_or(TouchZones::default(), |settings| settings.touch_zones),
            window_width: window.width(),
            // `touch_seen` is set in PreUpdate; the fresh press also counts in apps without it.
            touch_controls: (mode.touch_controls() || touches.any_just_pressed()) && !blocked,
        };
        GameplayTouch {
            signals: self.gestures.step(&frame, layout),
            blocked,
            cursor_on_control,
        }
    }
}

/// Test-only touch input for app tests: Bevy's `Touches` resource and its update system, plus
/// `TouchInput` messages at logical positions, as the browser sends them.
#[cfg(test)]
pub(crate) mod test_input {
    use bevy::input::InputSystems;
    use bevy::input::touch::{TouchInput, TouchPhase, Touches, touch_screen_input_system};
    use bevy::prelude::*;

    /// Adds `Touches` and the system that fills it from `TouchInput` messages (as `InputPlugin`
    /// does in the real app), so a headless app sees touches the way the browser build does.
    pub fn add_touch_input(app: &mut App) {
        app.init_resource::<Touches>()
            .add_message::<TouchInput>()
            .add_systems(PreUpdate, touch_screen_input_system.in_set(InputSystems));
    }

    fn send(app: &mut App, phase: TouchPhase, id: u64, position: Vec2) {
        app.world_mut().write_message(TouchInput {
            phase,
            position,
            window: Entity::PLACEHOLDER,
            force: None,
            id,
        });
    }

    /// A finger goes down at `position` (logical pixels).
    pub fn start(app: &mut App, id: u64, position: Vec2) {
        send(app, TouchPhase::Started, id, position);
    }

    /// The finger slides to `position`.
    pub fn move_to(app: &mut App, id: u64, position: Vec2) {
        send(app, TouchPhase::Moved, id, position);
    }

    /// The finger lifts at `position`.
    pub fn end(app: &mut App, id: u64, position: Vec2) {
        send(app, TouchPhase::Ended, id, position);
    }

    /// The browser cancels the touch (`pointercancel`) at `position`.
    pub fn cancel(app: &mut App, id: u64, position: Vec2) {
        send(app, TouchPhase::Canceled, id, position);
    }
}

#[cfg(test)]
mod tests {
    use bevy::input::touch::Touches;
    use bevy::prelude::*;

    use super::{
        InputMode, TouchClass, TouchFrame, TouchGestures, TouchPlugin, TouchSignals, TouchStart,
        ZoneLayout, classify, test_input,
    };
    use crate::platform::persistence::TouchZones;

    const WIDTH: f32 = 800.0;
    const LEFT: Vec2 = Vec2::new(100.0, 200.0);
    const RIGHT: Vec2 = Vec2::new(700.0, 200.0);

    fn layout(zones: TouchZones) -> ZoneLayout {
        ZoneLayout {
            zones,
            window_width: WIDTH,
            touch_controls: true,
        }
    }

    const ON: ZoneLayout = ZoneLayout {
        zones: TouchZones::LeftLoads,
        window_width: WIDTH,
        touch_controls: true,
    };

    fn started(id: u64, position: Vec2) -> TouchStart {
        TouchStart {
            id,
            position,
            on_control: false,
        }
    }

    fn starts(touches: &[(u64, Vec2)]) -> TouchFrame {
        TouchFrame {
            started: touches.iter().map(|&(id, at)| started(id, at)).collect(),
            ..TouchFrame::default()
        }
    }

    fn ends(ids: &[u64]) -> TouchFrame {
        TouchFrame {
            ended: ids.to_vec(),
            ..TouchFrame::default()
        }
    }

    fn cancels(ids: &[u64]) -> TouchFrame {
        TouchFrame {
            canceled: ids.to_vec(),
            ..TouchFrame::default()
        }
    }

    const NOTHING: TouchSignals = TouchSignals {
        load_just_pressed: false,
        load_held: false,
        swing_pressed: false,
    };
    const LOAD_PRESS: TouchSignals = TouchSignals {
        load_just_pressed: true,
        load_held: true,
        swing_pressed: false,
    };
    const LOAD_HOLD: TouchSignals = TouchSignals {
        load_just_pressed: false,
        load_held: true,
        swing_pressed: false,
    };
    const SWING: TouchSignals = TouchSignals {
        load_just_pressed: false,
        load_held: false,
        swing_pressed: true,
    };

    // --- Input mode (contracts/touch-ui.md `Input mode`) ---

    #[test]
    fn a_phone_or_tablet_shows_touch_controls_from_the_start() {
        let mode = InputMode::new(true);
        assert!(mode.touch_controls());
        assert!(!mode.touch_seen);
    }

    #[test]
    fn a_touchscreen_laptop_shows_touch_controls_after_its_first_touch() {
        let mut mode = InputMode::new(false);
        assert!(!mode.touch_controls());
        mode.record_touch();
        assert!(mode.touch_seen);
        assert!(mode.touch_controls());
    }

    #[test]
    fn a_keyboard_and_mouse_computer_never_shows_touch_controls() {
        let mode = InputMode::new(false);
        assert!(!mode.touch_controls());
        assert_eq!(mode, InputMode::default());
    }

    #[test]
    fn portrait_is_only_a_touch_primary_window_taller_than_wide() {
        let phone = InputMode::new(true);
        assert!(phone.portrait(Vec2::new(390.0, 844.0)));
        assert!(!phone.portrait(Vec2::new(844.0, 390.0)));
        assert!(
            !phone.portrait(Vec2::new(600.0, 600.0)),
            "square is not portrait"
        );

        let mut laptop = InputMode::new(false);
        laptop.record_touch();
        assert!(
            !laptop.portrait(Vec2::new(500.0, 1000.0)),
            "a tall desktop window is never portrait"
        );
    }

    fn touch_app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, TouchPlugin));
        test_input::add_touch_input(&mut app);
        app.update();
        app
    }

    fn mode(app: &App) -> InputMode {
        *app.world().resource::<InputMode>()
    }

    #[test]
    fn the_first_touch_turns_touch_seen_on_and_it_never_turns_off() {
        let mut app = touch_app();
        assert_eq!(
            mode(&app),
            InputMode::new(false),
            "native is not touch-primary"
        );
        app.update();
        assert!(!mode(&app).touch_seen, "no touch yet");

        test_input::start(&mut app, 1, LEFT);
        app.update();
        assert!(mode(&app).touch_seen, "seen on the frame the touch starts");
        assert!(mode(&app).touch_controls());

        test_input::end(&mut app, 1, LEFT);
        app.update();
        app.update();
        assert!(mode(&app).touch_seen, "lifting the finger keeps it on");

        test_input::start(&mut app, 2, RIGHT);
        test_input::cancel(&mut app, 2, RIGHT);
        app.update();
        app.update();
        assert!(mode(&app).touch_seen, "still on for the rest of the visit");
    }

    #[test]
    fn touch_seen_is_set_before_update_systems_run() {
        #[derive(Resource, Default)]
        struct SeenInUpdate(bool);

        let mut app = touch_app();
        app.init_resource::<SeenInUpdate>().add_systems(
            Update,
            |mode: Res<InputMode>, touches: Res<Touches>, mut seen: ResMut<SeenInUpdate>| {
                if touches.any_just_pressed() {
                    seen.0 = mode.touch_seen;
                }
            },
        );
        test_input::start(&mut app, 7, RIGHT);
        app.update();
        assert!(
            app.world().resource::<SeenInUpdate>().0,
            "the gameplay and button systems already see the first touch as touch"
        );
    }

    // --- Classification (contracts/touch-input.md `Classification`) ---

    #[test]
    fn left_loads_puts_the_load_on_the_left_and_the_swing_on_the_right() {
        let left_loads = layout(TouchZones::LeftLoads);
        assert_eq!(classify(LEFT.x, false, left_loads), TouchClass::Load);
        assert_eq!(classify(RIGHT.x, false, left_loads), TouchClass::Swing);
        assert_eq!(classify(0.0, false, left_loads), TouchClass::Load);
        assert_eq!(classify(WIDTH, false, left_loads), TouchClass::Swing);
    }

    #[test]
    fn right_loads_swaps_the_sides() {
        let right_loads = layout(TouchZones::RightLoads);
        assert_eq!(classify(LEFT.x, false, right_loads), TouchClass::Swing);
        assert_eq!(classify(RIGHT.x, false, right_loads), TouchClass::Load);
    }

    #[test]
    fn the_exact_middle_is_the_swing_zone() {
        let middle = WIDTH / 2.0;
        assert_eq!(
            classify(middle, false, layout(TouchZones::LeftLoads)),
            TouchClass::Swing
        );
        assert_eq!(
            classify(middle, false, layout(TouchZones::RightLoads)),
            TouchClass::Swing
        );
        assert_eq!(
            classify(middle - 0.01, false, layout(TouchZones::LeftLoads)),
            TouchClass::Load
        );
        assert_eq!(
            classify(middle - 0.01, false, layout(TouchZones::RightLoads)),
            TouchClass::Swing
        );
    }

    #[test]
    fn a_touch_on_a_control_is_a_control_touch_in_either_half() {
        for zones in [TouchZones::LeftLoads, TouchZones::RightLoads] {
            for x in [LEFT.x, WIDTH / 2.0, RIGHT.x] {
                assert_eq!(classify(x, true, layout(zones)), TouchClass::Control);
            }
        }
    }

    #[test]
    fn with_touch_controls_off_every_touch_is_a_control_touch() {
        for zones in [TouchZones::LeftLoads, TouchZones::RightLoads] {
            let off = ZoneLayout {
                touch_controls: false,
                ..layout(zones)
            };
            for x in [LEFT.x, WIDTH / 2.0, RIGHT.x] {
                assert_eq!(
                    classify(x, false, off),
                    TouchClass::Control,
                    "{zones:?} {x}"
                );
            }
        }
    }

    // --- Gestures (contracts/touch-input.md `Signals, frame by frame`) ---

    #[test]
    fn a_load_touch_presses_holds_and_releases_the_load() {
        let mut gestures = TouchGestures::default();
        assert_eq!(gestures.step(&starts(&[(1, LEFT)]), ON), LOAD_PRESS);
        assert_eq!(gestures.step(&TouchFrame::default(), ON), LOAD_HOLD);
        assert_eq!(gestures.step(&ends(&[1]), ON), NOTHING);
        assert_eq!(gestures.step(&TouchFrame::default(), ON), NOTHING);
    }

    #[test]
    fn a_swing_touch_swings_once_on_the_frame_it_starts() {
        let mut gestures = TouchGestures::default();
        assert_eq!(gestures.step(&starts(&[(1, RIGHT)]), ON), SWING);
        assert_eq!(gestures.step(&TouchFrame::default(), ON), NOTHING, "held");
        assert_eq!(gestures.step(&ends(&[1]), ON), NOTHING, "released");
    }

    #[test]
    fn a_swing_touch_leaves_the_held_load_unchanged() {
        let mut gestures = TouchGestures::default();
        gestures.step(&starts(&[(1, LEFT)]), ON);
        assert_eq!(
            gestures.step(&starts(&[(2, RIGHT)]), ON),
            TouchSignals {
                load_held: true,
                ..SWING
            }
        );
        assert_eq!(gestures.step(&ends(&[2]), ON), LOAD_HOLD);
    }

    #[test]
    fn a_load_touch_sliding_into_the_swing_half_never_swings() {
        // Sliding sends only move events, so the frame carries no start, end or cancel.
        let mut gestures = TouchGestures::default();
        gestures.step(&starts(&[(1, LEFT)]), ON);
        for _ in 0..5 {
            assert_eq!(gestures.step(&TouchFrame::default(), ON), LOAD_HOLD);
        }
        assert_eq!(
            gestures.step(&ends(&[1]), ON),
            NOTHING,
            "lifted in the swing half"
        );
    }

    #[test]
    fn a_swing_touch_sliding_into_the_load_half_never_loads() {
        let mut gestures = TouchGestures::default();
        gestures.step(&starts(&[(1, RIGHT)]), ON);
        for _ in 0..5 {
            assert_eq!(gestures.step(&TouchFrame::default(), ON), NOTHING);
        }
    }

    #[test]
    fn a_class_is_kept_even_when_the_zones_change_mid_touch() {
        let mut gestures = TouchGestures::default();
        gestures.step(&starts(&[(1, LEFT)]), ON);
        let swapped = layout(TouchZones::RightLoads);
        assert_eq!(gestures.step(&TouchFrame::default(), swapped), LOAD_HOLD);
        assert_eq!(gestures.classes.get(&1), Some(&TouchClass::Load));
    }

    #[test]
    fn two_load_touches_keep_the_load_until_both_lift() {
        let mut gestures = TouchGestures::default();
        gestures.step(&starts(&[(1, LEFT)]), ON);
        assert_eq!(
            gestures.step(&starts(&[(2, LEFT + Vec2::X * 50.0)]), ON),
            LOAD_PRESS,
            "a second load finger is a fresh press; the load control ignores it while held"
        );
        assert_eq!(gestures.step(&ends(&[1]), ON), LOAD_HOLD, "one released");
        assert_eq!(gestures.step(&ends(&[2]), ON), NOTHING, "both released");
    }

    #[test]
    fn a_canceled_load_touch_ends_the_load_and_never_swings() {
        let mut gestures = TouchGestures::default();
        gestures.step(&starts(&[(1, LEFT)]), ON);
        assert_eq!(gestures.step(&cancels(&[1]), ON), NOTHING);
        assert!(gestures.classes.is_empty());
    }

    #[test]
    fn a_canceled_swing_touch_never_swings() {
        let mut gestures = TouchGestures::default();
        let start_and_cancel = TouchFrame {
            canceled: vec![1],
            ..starts(&[(1, RIGHT)])
        };
        assert_eq!(gestures.step(&start_and_cancel, ON), NOTHING, "same frame");

        gestures.step(&starts(&[(2, RIGHT)]), ON);
        assert_eq!(gestures.step(&cancels(&[2]), ON), NOTHING, "a later frame");
        assert!(gestures.classes.is_empty());
    }

    #[test]
    fn a_tap_within_one_frame_still_swings() {
        let mut gestures = TouchGestures::default();
        let tap = TouchFrame {
            ended: vec![1],
            ..starts(&[(1, RIGHT)])
        };
        assert_eq!(gestures.step(&tap, ON), SWING);
        assert!(gestures.classes.is_empty());
    }

    #[test]
    fn load_and_swing_touches_starting_together_give_both_signals() {
        // The load control reads the load first, so the swing that follows is unloaded.
        let mut gestures = TouchGestures::default();
        assert_eq!(
            gestures.step(&starts(&[(1, LEFT), (2, RIGHT)]), ON),
            TouchSignals {
                swing_pressed: true,
                ..LOAD_PRESS
            }
        );
    }

    #[test]
    fn several_swing_touches_in_one_frame_are_one_swing_press() {
        let mut gestures = TouchGestures::default();
        let three = starts(&[
            (1, RIGHT),
            (2, RIGHT + Vec2::Y * 40.0),
            (3, RIGHT - Vec2::X),
        ]);
        assert_eq!(gestures.step(&three, ON), SWING);
    }

    #[test]
    fn a_control_touch_never_loads_or_swings() {
        let mut gestures = TouchGestures::default();
        for position in [LEFT, RIGHT] {
            let on_control = TouchFrame {
                started: vec![TouchStart {
                    id: 9,
                    position,
                    on_control: true,
                }],
                ..TouchFrame::default()
            };
            assert_eq!(gestures.step(&on_control, ON), NOTHING);
            assert_eq!(gestures.step(&TouchFrame::default(), ON), NOTHING);
            assert_eq!(gestures.step(&ends(&[9]), ON), NOTHING);
        }
    }

    #[test]
    fn with_touch_controls_off_touches_do_nothing() {
        let off = ZoneLayout {
            touch_controls: false,
            ..ON
        };
        let mut gestures = TouchGestures::default();
        assert_eq!(
            gestures.step(&starts(&[(1, LEFT), (2, RIGHT)]), off),
            NOTHING
        );
        assert_eq!(gestures.step(&TouchFrame::default(), off), NOTHING);
    }

    #[test]
    fn an_end_or_cancel_for_an_unknown_touch_is_ignored() {
        let mut gestures = TouchGestures::default();
        gestures.step(&starts(&[(1, LEFT)]), ON);
        let stray = TouchFrame {
            ended: vec![5],
            canceled: vec![6],
            ..TouchFrame::default()
        };
        assert_eq!(gestures.step(&stray, ON), LOAD_HOLD);
    }

    // --- TouchFrame from Bevy's touches (helper app) ---

    #[test]
    fn a_frame_is_built_from_bevy_touches() {
        let mut app = touch_app();
        test_input::start(&mut app, 2, RIGHT);
        test_input::start(&mut app, 1, LEFT);
        app.update();
        let frame = TouchFrame::from_touches(app.world().resource::<Touches>(), |at| at == RIGHT);
        assert_eq!(
            frame.started,
            vec![
                started(1, LEFT),
                TouchStart {
                    on_control: true,
                    ..started(2, RIGHT)
                },
            ],
            "sorted by id; on_control from the start position"
        );
        assert!(frame.ended.is_empty() && frame.canceled.is_empty());

        test_input::move_to(&mut app, 1, RIGHT);
        app.update();
        let frame = TouchFrame::from_touches(app.world().resource::<Touches>(), |_| false);
        assert_eq!(frame, TouchFrame::default(), "a move is not a start");

        test_input::end(&mut app, 1, RIGHT);
        test_input::cancel(&mut app, 2, RIGHT);
        app.update();
        let frame = TouchFrame::from_touches(app.world().resource::<Touches>(), |_| false);
        assert_eq!(frame.ended, vec![1]);
        assert_eq!(frame.canceled, vec![2]);
        assert!(frame.started.is_empty());
    }
}
