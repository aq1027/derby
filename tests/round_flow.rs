use bevy::app::FixedUpdate;
use bevy::math::Vec3;
use derby::app::{
    AssetsReady, BallPresentation, Initialization, PITCH_IDEAL_CONTACT_STEP, PITCH_WINDOW_END,
    PresentationSnapshot, READY_DWELL_STEPS, RuleClock, build_app,
};
use derby::game::Feet;
use derby::game::pitch::Pitch;
use derby::game::state::{Round, RoundState};
use derby::game::swing::{SwingResult, TimingClass};
use derby::game::{
    NormalizedDirection, PauseRequested, RestartRound, StartRound, SuspendRequested, SwingRequested,
};
use derby::platform::persistence::LocalBest;

fn pitch() -> Pitch {
    Pitch::new(
        1,
        Vec3::new(0.0, 2.0, 18.0),
        Vec3::new(0.0, -0.2, -20.0),
        60,
        45..=75,
    )
    .expect("valid pitch")
}

fn result(timing_class: TimingClass, distance: f32, home_run: bool, points: u32) -> SwingResult {
    SwingResult::new(
        timing_class,
        0,
        1.0,
        NormalizedDirection::try_from_vec(Vec3::Z).expect("non-zero direction"),
        Feet::from_value(distance),
        home_run,
        points,
    )
}

#[test]
fn a_pitch_accepts_only_one_swing() {
    let mut pitch = pitch();

    assert!(pitch.try_swing(60));
    assert!(!pitch.try_swing(61));
}

#[test]
fn swings_outside_the_window_are_rejected() {
    let mut pitch = pitch();

    assert!(!pitch.try_swing(44));
    assert!(!pitch.try_swing(76));
    assert!(pitch.try_swing(45));
}

#[test]
fn identical_pitch_inputs_are_deterministic() {
    let first = SwingResult::resolve(1, 58, 60, 45..=75);
    let second = SwingResult::resolve(1, 58, 60, 45..=75);

    assert_eq!(first, second);
}

#[test]
fn round_completes_after_exactly_ten_results() {
    let mut round = Round::new();
    round.start();

    for index in 1..=10 {
        assert_eq!(round.swings_taken(), index - 1);
        round.set_active_pitch(u64::from(index));
        assert!(round.record_result(result(TimingClass::Ideal, 320.0, true, 100)));
        assert_eq!(round.state(), RoundState::Result);
        assert!(round.advance_after_result());
    }

    assert_eq!(round.swings_taken(), 10);
    assert_eq!(round.home_runs(), 10);
    assert_eq!(round.score(), 1_000);
    assert_eq!(round.longest_hit().value(), 320.0);
    assert_eq!(round.state(), RoundState::Complete);
    assert!(!round.record_result(result(TimingClass::Ideal, 400.0, true, 100)));
}

#[test]
fn repeated_results_cannot_reuse_the_same_pitch() {
    let mut round = Round::new();
    round.start();
    round.set_active_pitch(1);

    assert!(round.record_result(result(TimingClass::Early, 180.0, false, 25)));
    assert!(!round.record_result(result(TimingClass::Ideal, 360.0, true, 100)));
}

fn state(app: &bevy::app::App) -> RoundState {
    app.world().resource::<Initialization>().state()
}

fn rule_step(app: &bevy::app::App) -> u64 {
    app.world().resource::<RuleClock>().step()
}

fn run_fixed_steps(app: &mut bevy::app::App, steps: u64) {
    for _ in 0..steps {
        app.world_mut().run_schedule(FixedUpdate);
    }
}

/// Starts a round and advances the Ready dwell; returns the pitch launch step.
fn app_with_pitch_in_flight() -> (bevy::app::App, u64) {
    let mut app = build_app();
    app.world_mut().write_message(AssetsReady);
    app.update();
    app.world_mut().write_message(StartRound);
    app.update();
    assert_eq!(state(&app), RoundState::Ready);

    run_fixed_steps(&mut app, READY_DWELL_STEPS - 1);
    assert_eq!(state(&app), RoundState::Ready);
    run_fixed_steps(&mut app, 1);
    assert_eq!(state(&app), RoundState::PitchInFlight);
    let launch_step = rule_step(&app);
    (app, launch_step)
}

fn swing_and_snapshot(app: &mut bevy::app::App, fixed_step: u64) -> PresentationSnapshot {
    app.world_mut().write_message(SwingRequested { fixed_step });
    app.update();
    assert_eq!(state(app), RoundState::Result);
    app.world().resource::<PresentationSnapshot>().clone()
}

#[test]
fn snapshot_reports_rule_owned_contact_result() {
    let (mut app, launch_step) = app_with_pitch_in_flight();
    let expected = SwingResult::resolve(
        1,
        PITCH_IDEAL_CONTACT_STEP,
        PITCH_IDEAL_CONTACT_STEP,
        57..=87,
    );

    let snapshot = swing_and_snapshot(&mut app, launch_step + PITCH_IDEAL_CONTACT_STEP);

    assert_eq!(snapshot.swing_number, 1);
    assert_eq!(snapshot.timing_label, "Ideal");
    assert_eq!(snapshot.score, expected.points());
    assert_eq!(snapshot.result_points, expected.points());
    assert_eq!(snapshot.home_runs, u32::from(expected.is_home_run()));
    assert_eq!(snapshot.is_home_run, expected.is_home_run());
    assert_eq!(
        snapshot.distance_feet,
        expected.distance().value().round() as u32
    );
    assert_eq!(snapshot.longest_hit_feet, snapshot.distance_feet);
}

#[test]
fn snapshot_reports_rule_owned_miss_result() {
    let (mut app, launch_step) = app_with_pitch_in_flight();

    let snapshot = swing_and_snapshot(&mut app, launch_step + 30);

    assert_eq!(snapshot.swing_number, 1);
    assert_eq!(snapshot.timing_label, "Miss");
    assert_eq!(snapshot.score, 0);
    assert_eq!(snapshot.home_runs, 0);
    assert_eq!(snapshot.distance_feet, 0);
    assert!(!snapshot.is_home_run);
}

#[test]
fn unswung_pitch_expires_as_a_single_miss() {
    let (mut app, _) = app_with_pitch_in_flight();

    run_fixed_steps(&mut app, PITCH_WINDOW_END);
    assert_eq!(state(&app), RoundState::PitchInFlight);
    run_fixed_steps(&mut app, 1);

    assert_eq!(state(&app), RoundState::Result);
    let snapshot = app.world().resource::<PresentationSnapshot>();
    assert_eq!(snapshot.swing_number, 1);
    assert_eq!(snapshot.timing_label, "Miss");
}

#[test]
fn result_dwell_advances_to_the_next_pitch_until_the_round_completes() {
    let (mut app, _) = app_with_pitch_in_flight();

    for swing in 1..=10 {
        let mut guard = 0;
        while state(&app) != RoundState::PitchInFlight {
            run_fixed_steps(&mut app, 1);
            guard += 1;
            assert!(guard < 2_000, "pitch {swing} never launched");
        }
        let contact = rule_step(&app) + PITCH_IDEAL_CONTACT_STEP;
        while rule_step(&app) < contact {
            run_fixed_steps(&mut app, 1);
        }
        app.world_mut().write_message(SwingRequested {
            fixed_step: contact,
        });
        app.update();
        let snapshot = app.world().resource::<PresentationSnapshot>();
        assert_eq!(snapshot.swing_number, swing);
        assert_eq!(snapshot.timing_label, "Ideal");
    }

    assert_eq!(state(&app), RoundState::Result);
    run_fixed_steps(&mut app, 1);
    let flight = *app.world().resource::<BallPresentation>();
    assert!(matches!(flight, BallPresentation::Flight { .. }));
    app.world_mut().write_message(PauseRequested);
    app.update();
    assert_eq!(state(&app), RoundState::Paused);
    run_fixed_steps(&mut app, 500);
    assert_eq!(*app.world().resource::<BallPresentation>(), flight);
    app.world_mut().write_message(PauseRequested);
    app.update();
    assert_eq!(state(&app), RoundState::Result);
    run_fixed_steps(&mut app, 1);
    assert_eq!(state(&app), RoundState::Result);
    run_fixed_steps(&mut app, 1_000);
    assert_eq!(state(&app), RoundState::Complete);
}

fn run_until_complete(app: &mut bevy::app::App) -> PresentationSnapshot {
    let mut guard = 0;
    while state(app) != RoundState::Complete {
        run_fixed_steps(app, 1);
        guard += 1;
        assert!(guard < 10_000, "round never completed");
        let snapshot = app.world().resource::<PresentationSnapshot>();
        assert!(
            state(app) == RoundState::Complete || !snapshot.is_new_local_record,
            "record shown before completion"
        );
    }
    app.world().resource::<PresentationSnapshot>().clone()
}

#[test]
fn local_best_is_judged_once_per_completed_round() {
    let (mut app, _) = app_with_pitch_in_flight();
    assert_eq!(app.world().resource::<LocalBest>().record(), None);

    let first = run_until_complete(&mut app);
    assert!(first.is_new_local_record);
    assert_eq!(first.local_best_score, Some(0));
    run_fixed_steps(&mut app, 10);
    assert!(
        app.world()
            .resource::<PresentationSnapshot>()
            .is_new_local_record,
        "new-best flag stays stable while results are shown"
    );

    app.world_mut().write_message(RestartRound);
    app.update();
    assert!(
        !app.world()
            .resource::<PresentationSnapshot>()
            .is_new_local_record
    );
    let second = run_until_complete(&mut app);
    assert!(
        !second.is_new_local_record,
        "an equal round is not a new best"
    );
    assert_eq!(second.local_best_score, Some(0));
}

#[test]
fn pause_freezes_the_rule_clock_and_pitch() {
    let (mut app, _) = app_with_pitch_in_flight();
    run_fixed_steps(&mut app, 20);
    let step = rule_step(&app);
    let ball = *app.world().resource::<BallPresentation>();

    app.world_mut().write_message(PauseRequested);
    app.update();
    assert_eq!(state(&app), RoundState::Paused);
    run_fixed_steps(&mut app, 500);
    assert_eq!(rule_step(&app), step);
    assert_eq!(*app.world().resource::<BallPresentation>(), ball);

    app.world_mut().write_message(PauseRequested);
    app.update();
    assert_eq!(state(&app), RoundState::PitchInFlight);
    run_fixed_steps(&mut app, 1);
    assert_eq!(rule_step(&app), step + 1);
}

#[test]
fn suspend_pauses_but_never_resumes() {
    let (mut app, _) = app_with_pitch_in_flight();

    app.world_mut().write_message(SuspendRequested);
    app.update();
    assert_eq!(state(&app), RoundState::Paused);
    app.world_mut().write_message(SuspendRequested);
    app.update();
    assert_eq!(state(&app), RoundState::Paused);
}
