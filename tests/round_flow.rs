use bevy::app::FixedUpdate;
use bevy::math::Vec3;
use derby::app::{
    AssetsReady, BallPresentation, FixedRoundSeed, Initialization, Outcome,
    PITCH_IDEAL_CONTACT_STEP, PITCH_LET_GO_STEP, PitchScript, PresentationSnapshot,
    READY_DWELL_STEPS, RuleClock, SwingLogEntry, build_app,
};
use derby::game::Feet;
use derby::game::hitting::{HitRng, Launch, LoadState};
use derby::game::pitch::Pitch;
use derby::game::pitching::{
    Difficulty, Location, PitchPlan, PitchType, PitcherRead, choose, pitch_rng,
};
use derby::game::state::{Round, RoundState};
use derby::game::swing::{SwingResult, TimingClass};
use derby::game::{
    NormalizedDirection, PauseRequested, RestartRound, ReturnToTitle, StartRound, SuspendRequested,
    SwingRequested,
};
use derby::platform::persistence::{CameraView, LocalBest, PlayerSettings, ThemeId, UiSize};

fn pitch() -> Pitch {
    Pitch::new(1, Difficulty::Starter, PitchPlan::MIDDLE_FASTBALL)
}

fn result(timing_class: TimingClass, distance: f32, home_run: bool, points: u32) -> SwingResult {
    SwingResult::new(
        timing_class,
        0,
        Launch::from_direction(
            1.0,
            NormalizedDirection::try_from_vec(Vec3::Z).expect("non-zero direction"),
        ),
        Feet::from_value(distance),
        home_run,
        points,
    )
}

/// The steps a middle Starter fastball can be hit at.
const WINDOW: std::ops::RangeInclusive<u64> =
    PITCH_IDEAL_CONTACT_STEP - 15..=PITCH_IDEAL_CONTACT_STEP + 15;

#[test]
fn a_pitch_accepts_only_one_swing() {
    let mut pitch = pitch();

    assert!(pitch.try_swing(PITCH_IDEAL_CONTACT_STEP));
    assert!(!pitch.try_swing(PITCH_IDEAL_CONTACT_STEP + 1));
}

#[test]
fn swings_outside_the_window_are_rejected() {
    let mut pitch = pitch();

    assert!(!pitch.try_swing(PITCH_IDEAL_CONTACT_STEP - 16));
    assert!(!pitch.try_swing(PITCH_IDEAL_CONTACT_STEP + 16));
    assert!(pitch.try_swing(PITCH_IDEAL_CONTACT_STEP - 15));
}

#[test]
fn identical_pitch_inputs_are_deterministic() {
    let first = SwingResult::resolve(1, 58, 60, 45..=75, 0);
    let second = SwingResult::resolve(1, 58, 60, 45..=75, 0);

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
/// Round seed fixed in app tests so a rule-resolved swing can be compared with the app's.
const TEST_SEED: u64 = 0x5EED;

fn app_with_pitch_in_flight() -> (bevy::app::App, u64) {
    let mut app = build_app();
    app.insert_resource(FixedRoundSeed(TEST_SEED));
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

/// Runs to the next pitch's release, or stays in the pitch already in flight.
fn run_until_pitch(app: &mut bevy::app::App) {
    let mut guard = 0;
    while state(app) != RoundState::PitchInFlight {
        run_fixed_steps(app, 1);
        guard += 1;
        assert!(guard < 2_000, "pitch never launched");
    }
}

fn swing_and_snapshot(app: &mut bevy::app::App, fixed_step: u64) -> PresentationSnapshot {
    app.world_mut().write_message(SwingRequested {
        fixed_step,
        load_started_step: None,
    });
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
        WINDOW,
        TEST_SEED,
    );

    let snapshot = swing_and_snapshot(&mut app, launch_step + PITCH_IDEAL_CONTACT_STEP);

    let last = snapshot.last_result.expect("contact result");
    assert_eq!(snapshot.swing_number, 1);
    assert_eq!(last.timing, TimingClass::Ideal);
    assert!(expected.points() > 0, "an ideal swing scores");
    assert_eq!(last.zone, expected.zone());
    assert_eq!(last.landing, expected.landing());
    assert_eq!(snapshot.score, expected.points());
    assert_eq!(last.points, expected.points());
    assert_eq!(snapshot.home_runs, u32::from(expected.is_home_run()));
    assert_eq!(last.outcome == Outcome::HomeRun, expected.is_home_run());
    assert_eq!(
        last.distance_feet,
        expected.distance().value().round() as u32
    );
    assert_eq!(snapshot.longest_hit_feet, last.distance_feet);
}

#[test]
fn snapshot_reports_rule_owned_miss_result() {
    let (mut app, launch_step) = app_with_pitch_in_flight();

    let snapshot = swing_and_snapshot(&mut app, launch_step + 30);

    let last = snapshot.last_result.expect("miss result");
    assert_eq!(snapshot.swing_number, 1);
    assert_eq!(last.timing, TimingClass::Miss);
    assert_eq!(last.outcome, Outcome::Miss);
    assert_eq!(
        snapshot.swing_log.len(),
        1,
        "outside the window, still a swing"
    );
    assert_eq!(snapshot.score, 0);
    assert_eq!(snapshot.home_runs, 0);
    assert_eq!(last.distance_feet, 0);
}

#[test]
fn a_pitch_let_go_uses_no_swing_and_another_follows() {
    let (mut app, _) = app_with_pitch_in_flight();
    for pitch in 0..12 {
        run_until_pitch(&mut app);
        run_fixed_steps(&mut app, PITCH_LET_GO_STEP);
        assert_eq!(state(&app), RoundState::PitchInFlight, "pitch {pitch}");
        run_fixed_steps(&mut app, 1);

        assert_eq!(state(&app), RoundState::Result, "pitch {pitch}");
        let snapshot = app.world().resource::<PresentationSnapshot>();
        assert_eq!(snapshot.swing_number, 1, "still the first swing");
        assert_eq!(snapshot.last_result, None);
        assert!(snapshot.swing_log.is_empty());
        assert_eq!((snapshot.score, snapshot.home_runs), (0, 0));
        assert_eq!(snapshot.last_pitch.expect("a review").swing, None);
    }
}

/// Late swings (FR-003): after the window closes a swing still counts, as a miss, up to 30 steps
/// after the ideal moment. One step later the pitch was let go and a press does nothing.
#[test]
fn a_late_swing_is_a_miss_until_the_pitch_is_let_go() {
    let plate = PITCH_IDEAL_CONTACT_STEP;
    for (u, ideal, window_end) in [
        (0.5, plate - 2, plate + 13),
        (0.0, plate, plate + 15),
        (-0.5, plate + 2, plate + 15),
    ] {
        let plan = PitchPlan {
            kind: PitchType::FourSeam,
            location: Location::new(u, 0.0).expect("finite"),
        };
        let pitch = Pitch::new(1, Difficulty::Starter, plan);
        assert_eq!(pitch.ideal_contact_step(), ideal);
        assert_eq!(*pitch.valid_window().end(), window_end);
        let swing_at = |contact_step: u64| {
            let (mut app, _) = app_with_pitch_in_flight();
            app.insert_resource(PitchScript(vec![plan]));
            // The pitch in flight was scripted as the middle fastball: let it go first.
            run_fixed_steps(&mut app, PITCH_LET_GO_STEP + 1);
            run_until_pitch(&mut app);
            let press = rule_step(&app) + contact_step;
            while rule_step(&app) < press {
                run_fixed_steps(&mut app, 1);
            }
            swing_and_snapshot(&mut app, press)
        };
        let context = |step: u64| format!("u {u}, step {step}");

        let in_time = swing_at(window_end);
        let swing = in_time.last_result.expect("a swing");
        assert_ne!(swing.outcome, Outcome::Miss, "{}", context(window_end));
        assert!(!in_time.last_pitch.expect("a review").too_late);

        for step in [window_end + 1, ideal + 30] {
            let snapshot = swing_at(step);
            assert_eq!(snapshot.swing_log.len(), 1, "{}", context(step));
            let swing = snapshot.last_result.expect("a swing");
            assert_eq!(swing.outcome, Outcome::Miss, "{}", context(step));
            assert_eq!(swing.contact_offset, step as i64 - ideal as i64);
            let review = snapshot.last_pitch.expect("a review");
            assert!(review.too_late, "{}", context(step));
            assert_eq!(review.swing, Some(swing));
        }

        let snapshot = swing_at(ideal + 31);
        assert!(snapshot.swing_log.is_empty(), "the press does nothing");
        assert_eq!(snapshot.last_result, None);
        let review = snapshot.last_pitch.expect("a review");
        assert_eq!((review.swing, review.too_late), (None, false));
    }
}

/// However many pitches are let go, and wherever, a round is 10 swings and 10 rows (SC-001).
#[test]
fn a_round_is_ten_swings_whatever_is_let_go() {
    for pattern in 0..24_u64 {
        let mut draws = HitRng::for_pitch(pattern, 0);
        let mut app = build_app();
        app.insert_resource(FixedRoundSeed(pattern));
        app.world_mut().remove_resource::<PitchScript>();
        let difficulty = Difficulty::ALL[pattern as usize % Difficulty::ALL.len()];
        app.world_mut().resource_mut::<PlayerSettings>().difficulty = difficulty;
        app.world_mut().write_message(AssetsReady);
        app.update();
        app.world_mut().write_message(StartRound);
        app.update();

        // Pattern 0 lets nothing go; the others let 0 to 4 pitches go before each swing.
        let most_let_go = (pattern % 5) as f32;
        let (mut swings, mut let_go) = (0, 0);
        while swings < 10 {
            for _ in 0..(draws.uniform() * (most_let_go + 1.0)) as u32 {
                run_until_pitch(&mut app);
                while state(&app) == RoundState::PitchInFlight {
                    run_fixed_steps(&mut app, 1);
                }
                let_go += 1;
                let snapshot = app.world().resource::<PresentationSnapshot>();
                assert_eq!(snapshot.swing_log.len(), swings, "pattern {pattern}");
            }
            run_until_pitch(&mut app);
            let press = rule_step(&app) + 50 + (draws.uniform() * 52.0) as u64;
            while rule_step(&app) < press && state(&app) == RoundState::PitchInFlight {
                run_fixed_steps(&mut app, 1);
            }
            if state(&app) != RoundState::PitchInFlight {
                let_go += 1;
                continue;
            }
            let snapshot = swing_and_snapshot(&mut app, press);
            swings += 1;
            assert_eq!(snapshot.swing_log.len(), swings, "pattern {pattern}");
            assert_eq!(snapshot.swing_number as usize, swings);
        }
        let done = run_until_complete(&mut app);
        assert_eq!(
            done.swing_log.len(),
            10,
            "pattern {pattern}: {let_go} let go"
        );
        let numbers: Vec<_> = done.swing_log.iter().map(|row| row.swing_number).collect();
        assert_eq!(numbers, (1..=10).collect::<Vec<_>>());
        assert_eq!(
            done.score,
            done.swing_log.iter().map(|row| row.points).sum::<u32>()
        );
    }
}

/// Pitches let go never change a later swing's draws (FR-022).
#[test]
fn letting_pitches_go_does_not_change_the_swings_that_follow() {
    let play = |let_go_before_each: usize| {
        let (mut app, _) = app_with_pitch_in_flight();
        for _ in 0..10 {
            for _ in 0..let_go_before_each {
                run_until_pitch(&mut app);
                run_fixed_steps(&mut app, PITCH_LET_GO_STEP + 1);
            }
            run_until_pitch(&mut app);
            let press = rule_step(&app) + PITCH_IDEAL_CONTACT_STEP + 3;
            while rule_step(&app) < press {
                run_fixed_steps(&mut app, 1);
            }
            swing_and_snapshot(&mut app, press);
        }
        run_until_complete(&mut app).swing_log
    };
    let straight = play(0);
    assert_eq!(straight, play(1));
    assert_eq!(straight, play(3));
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
            load_started_step: None,
        });
        app.update();
        let snapshot = app.world().resource::<PresentationSnapshot>();
        assert_eq!(snapshot.swing_number, swing);
        assert_eq!(
            snapshot.last_result.map(|last| last.timing),
            Some(TimingClass::Ideal)
        );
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

// --- Spec 008 T057: the modes against each other, and Hard's read of the player ---

/// The score of one round by a human-like player: it swings at four strikes in five and a third of
/// the pitches outside the zone, with the load from about the release, and its timing is off by a
/// normal error of 5 steps (42 ms) around no habit.
fn human_like_round(difficulty: Difficulty, seed: u64) -> u32 {
    let (mut read, mut thrown, mut swings, mut score) = (PitcherRead::default(), 0, 0, 0);
    while swings < 10 {
        let plan = choose(difficulty, &read, &mut pitch_rng(seed, thrown));
        let pitch = Pitch::new(1, difficulty, plan);
        let mut player = HitRng::for_pitch(!seed, u64::from(thrown));
        let chance = if plan.location.is_strike() { 0.8 } else { 0.35 };
        let swung = player.uniform() < chance;
        let error = (5.0 * player.normal()).round() as i64;
        let load_started = 100_u64.saturating_add_signed((4.0 * player.normal()).round() as i64);
        thrown += 1;
        if !swung {
            read.record(plan, None);
            continue;
        }
        let step = pitch.ideal_contact_step().saturating_add_signed(error);
        let load = LoadState::at(100 + step, Some(load_started), difficulty.load_parts());
        swings += 1;
        let result = SwingResult::resolve_pitch(swings, step, load, &pitch, seed);
        read.record(plan, Some(result.contact_offset()));
        score += result.points();
    }
    score
}

#[test]
fn the_same_player_scores_less_in_each_harder_mode() {
    let average = Difficulty::ALL.map(|difficulty| {
        let total: u32 = (0..1_000)
            .map(|seed| human_like_round(difficulty, seed))
            .sum();
        total as f32 / 1_000.0
    });
    for pair in average.windows(2) {
        assert!(pair[0] > 1.05 * pair[1], "clearly harder: {average:?}");
    }
    assert!(average[2] > 0.4 * average[0], "still playable: {average:?}");
}

/// FR-027: a pitch over the middle hit the same way scores the same, however fast it came.
#[test]
fn the_same_hit_scores_the_same_in_every_mode() {
    for seed in 0..200 {
        for offset in -15..=11 {
            for load in [LoadState::None, LoadState::Perfect, LoadState::Over] {
                let results = Difficulty::ALL.map(|difficulty| {
                    let pitch = Pitch::new(1, difficulty, PitchPlan::MIDDLE_FASTBALL);
                    let step = pitch.ideal_contact_step().saturating_add_signed(offset);
                    SwingResult::resolve_pitch(4, step, load, &pitch, seed)
                });
                assert_eq!(results[0], results[1], "offset {offset}, seed {seed}");
                assert_eq!(results[0], results[2], "offset {offset}, seed {seed}");
            }
        }
    }
}

/// Plays 14 pitches of a Hard round, swinging 10 steps early at some and letting the rest go, and
/// checks that each is the pitcher's choice for what came before it in this round.
fn check_hard_pitches(app: &mut bevy::app::App) {
    let mut read = PitcherRead::default();
    let mut swings = 0;
    for thrown in 0..14 {
        let expected = choose(Difficulty::Hard, &read, &mut pitch_rng(TEST_SEED, thrown));
        run_until_pitch(app);
        let pitch = Pitch::new(1, Difficulty::Hard, expected);
        let swung = thrown % 3 != 2 && swings < 8;
        if swung {
            let press = rule_step(app) + pitch.ideal_contact_step() - 10;
            while rule_step(app) < press {
                run_fixed_steps(app, 1);
            }
            let entry = swing_and_snapshot(app, press).last_result.expect("a swing");
            assert_eq!(entry.contact_offset, -10, "pitch {thrown}");
            swings += 1;
        } else {
            while state(app) == RoundState::PitchInFlight {
                run_fixed_steps(app, 1);
            }
        }
        let review = app.world().resource::<PresentationSnapshot>().last_pitch;
        assert_eq!(
            review.expect("a review").path.plan(),
            expected,
            "pitch {thrown}"
        );
        read.record(expected, swung.then_some(-10));
        while state(app) == RoundState::Result {
            run_fixed_steps(app, 1);
        }
    }
    assert_ne!(read, PitcherRead::default());
}

#[test]
fn the_hard_pitcher_reads_this_round_only() {
    let mut app = build_app();
    app.insert_resource(FixedRoundSeed(TEST_SEED));
    app.world_mut().remove_resource::<PitchScript>();
    app.world_mut().resource_mut::<PlayerSettings>().difficulty = Difficulty::Hard;
    app.world_mut().write_message(AssetsReady);
    app.update();
    app.world_mut().write_message(StartRound);
    app.update();
    check_hard_pitches(&mut app);

    // A restart forgets the last round, so the same seed opens the same way.
    app.world_mut().write_message(PauseRequested);
    app.update();
    app.world_mut().write_message(RestartRound);
    app.update();
    check_hard_pitches(&mut app);

    // And so does leaving for the title and starting again.
    app.world_mut().write_message(PauseRequested);
    app.update();
    app.world_mut().write_message(ReturnToTitle);
    app.update();
    app.world_mut().write_message(StartRound);
    app.update();
    check_hard_pitches(&mut app);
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

/// Finishes the round with swinging misses: a round never ends by not swinging (FR-001).
fn miss_until_complete(app: &mut bevy::app::App) -> PresentationSnapshot {
    while app
        .world()
        .resource::<PresentationSnapshot>()
        .swing_log
        .len()
        < 10
    {
        run_until_pitch(app);
        let press = rule_step(app);
        swing_and_snapshot(app, press);
    }
    run_until_complete(app)
}

#[test]
fn a_round_without_swings_never_ends_and_saves_no_best() {
    let (mut app, _) = app_with_pitch_in_flight();
    run_fixed_steps(&mut app, 20_000);
    assert_ne!(state(&app), RoundState::Complete);
    let snapshot = app.world().resource::<PresentationSnapshot>();
    assert!(snapshot.swing_log.is_empty());
    assert_eq!(snapshot.local_best_score, None);
}

#[test]
fn local_best_is_judged_once_per_completed_round() {
    let (mut app, _) = app_with_pitch_in_flight();
    assert_eq!(
        app.world()
            .resource::<LocalBest>()
            .record(Difficulty::Starter),
        None
    );

    let first = miss_until_complete(&mut app);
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
    let second = miss_until_complete(&mut app);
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

/// Contact offsets from the ideal step; `None` lets the pitch go, and so does a press 40 steps
/// late, which comes after the pitch was let go (spec 008 FR-003). The last two swings finish the
/// round those two used to be part of.
const SC008_SWINGS: [Option<i64>; 12] = [
    Some(0),
    Some(-20),
    Some(-15),
    Some(-9),
    Some(-3),
    Some(4),
    Some(11),
    Some(15),
    None,
    Some(40),
    Some(2),
    Some(-7),
];

fn play_scripted_round(settings: PlayerSettings) -> PresentationSnapshot {
    let mut app = build_app();
    // Hits are random per round; one seed isolates the effect of the settings.
    app.insert_resource(FixedRoundSeed(TEST_SEED));
    app.insert_resource(settings);
    app.world_mut().write_message(AssetsReady);
    app.update();
    app.world_mut().write_message(StartRound);
    app.update();

    for offset in SC008_SWINGS {
        let mut guard = 0;
        while state(&app) != RoundState::PitchInFlight {
            run_fixed_steps(&mut app, 1);
            guard += 1;
            assert!(guard < 2_000, "pitch never launched");
        }
        match offset {
            Some(offset) => {
                let contact = (rule_step(&app) as i64 + PITCH_IDEAL_CONTACT_STEP as i64 + offset)
                    .max(rule_step(&app) as i64) as u64;
                while rule_step(&app) < contact {
                    run_fixed_steps(&mut app, 1);
                }
                app.world_mut().write_message(SwingRequested {
                    fixed_step: contact,
                    load_started_step: None,
                });
                app.update();
            }
            None => run_fixed_steps(&mut app, PITCH_LET_GO_STEP + 1),
        }
        assert_eq!(state(&app), RoundState::Result);
    }
    run_until_complete(&mut app)
}

#[test]
fn settings_never_change_results_or_scores() {
    let baseline = play_scripted_round(PlayerSettings::default());
    assert_eq!(baseline.swing_log.len(), 10);

    let mut variants = Vec::new();
    for theme in ThemeId::ALL {
        variants.push(PlayerSettings {
            theme,
            ..PlayerSettings::default()
        });
    }
    for ui_size in UiSize::ALL {
        variants.push(PlayerSettings {
            ui_size,
            ..PlayerSettings::default()
        });
    }
    for volume_percent in [0, 10, 100] {
        variants.push(PlayerSettings {
            volume_percent,
            ..PlayerSettings::default()
        });
    }
    for reduced_motion in [Some(true), Some(false)] {
        variants.push(PlayerSettings {
            reduced_motion,
            ..PlayerSettings::default()
        });
    }
    for camera_view in [CameraView::Plate, CameraView::Side] {
        variants.push(PlayerSettings {
            camera_view,
            ..PlayerSettings::default()
        });
    }
    variants.push(PlayerSettings {
        sound_enabled: false,
        camera_shake: false,
        timing_meter: false,
        ..PlayerSettings::default()
    });

    for settings in variants {
        let played = play_scripted_round(settings);
        assert_eq!(played.swing_log, baseline.swing_log, "{settings:?}");
        assert_eq!(played.score, baseline.score, "{settings:?}");
        assert_eq!(played.home_runs, baseline.home_runs, "{settings:?}");
        assert_eq!(
            played.longest_hit_feet, baseline.longest_hit_feet,
            "{settings:?}"
        );
    }
}

/// Advances one rule step and records the ball's flight offset, if it is in flight.
fn step_and_trace(app: &mut bevy::app::App, trace: &mut Vec<Vec3>) {
    run_fixed_steps(app, 1);
    if let BallPresentation::Flight { offset_feet, .. } =
        *app.world().resource::<BallPresentation>()
    {
        trace.push(offset_feet);
    }
}

/// Plays the scripted round from `seed`, returning the final snapshot and every flight position
/// shown along the way.
fn play_traced_round(seed: u64) -> (PresentationSnapshot, Vec<Vec3>) {
    play_traced_round_in(seed, PlayerSettings::default())
}

/// `play_traced_round` with the given settings, such as a camera view.
fn play_traced_round_in(seed: u64, settings: PlayerSettings) -> (PresentationSnapshot, Vec<Vec3>) {
    let mut app = build_app();
    app.insert_resource(FixedRoundSeed(seed));
    app.insert_resource(settings);
    app.world_mut().write_message(AssetsReady);
    app.update();
    app.world_mut().write_message(StartRound);
    app.update();
    let mut trace = Vec::new();

    for offset in SC008_SWINGS {
        while state(&app) != RoundState::PitchInFlight {
            step_and_trace(&mut app, &mut trace);
            assert!(trace.len() < 100_000, "pitch never launched");
        }
        match offset {
            Some(offset) => {
                let contact = (rule_step(&app) as i64 + PITCH_IDEAL_CONTACT_STEP as i64 + offset)
                    .max(rule_step(&app) as i64) as u64;
                while rule_step(&app) < contact {
                    step_and_trace(&mut app, &mut trace);
                }
                app.world_mut().write_message(SwingRequested {
                    fixed_step: contact,
                    load_started_step: None,
                });
                app.update();
            }
            None => {
                for _ in 0..=PITCH_LET_GO_STEP {
                    step_and_trace(&mut app, &mut trace);
                }
            }
        }
        assert_eq!(state(&app), RoundState::Result);
    }
    let mut guard = 0;
    while state(&app) != RoundState::Complete {
        step_and_trace(&mut app, &mut trace);
        guard += 1;
        assert!(guard < 10_000, "round never completed");
    }
    (
        app.world().resource::<PresentationSnapshot>().clone(),
        trace,
    )
}

#[test]
fn one_seed_replays_the_same_round_hits_and_flights() {
    let (first, first_trace) = play_traced_round(0xC0FFEE);
    let (second, second_trace) = play_traced_round(0xC0FFEE);

    assert_eq!(first.swing_log.len(), 10);
    assert_eq!(first.swing_log, second.swing_log);
    assert_eq!(first.score, second.score);
    assert_eq!(first.home_runs, second.home_runs);
    assert_eq!(first.longest_hit_feet, second.longest_hit_feet);
    assert!(!first_trace.is_empty(), "some balls were hit into play");
    assert_eq!(
        first_trace, second_trace,
        "every flight path replays exactly"
    );

    let (other, _) = play_traced_round(0xBEEF);
    assert_ne!(
        other.swing_log, first.swing_log,
        "a different seed gives different hits"
    );
}

// --- Spec 004 SC-005: golden round recorded from spec 003's code before any spec 004 change ---

const GOLDEN_SEED: u64 = 0xC0FFEE;

/// FNV-1a over raw bytes, so the checksum is the same on every platform.
fn fnv1a(hash: &mut u64, bytes: &[u8]) {
    for byte in bytes {
        *hash ^= u64::from(*byte);
        *hash = hash.wrapping_mul(0x0100_0000_01B3);
    }
}

/// Checksum of the logged fields that spec 008 must not change, named one by one so that the
/// entry's other fields can (spec 008 research R10). Landing points are hashed by their bits.
fn swing_log_hash(log: &[SwingLogEntry]) -> u64 {
    let mut hash = 0xCBF2_9CE4_8422_2325;
    for entry in log {
        fnv1a(&mut hash, format!("{:?}", entry.timing).as_bytes());
        fnv1a(&mut hash, format!("{:?}", entry.outcome).as_bytes());
        fnv1a(&mut hash, &entry.distance_feet.to_le_bytes());
        fnv1a(&mut hash, &entry.points.to_le_bytes());
        fnv1a(&mut hash, &entry.contact_offset.to_le_bytes());
        fnv1a(&mut hash, format!("{:?}", entry.hit_type).as_bytes());
        fnv1a(&mut hash, format!("{:?}", entry.zone).as_bytes());
        match entry.landing {
            Some(landing) => {
                for value in landing.to_array() {
                    fnv1a(&mut hash, &value.to_bits().to_le_bytes());
                }
            }
            None => fnv1a(&mut hash, b"no landing"),
        }
        fnv1a(&mut hash, format!("{:?}", entry.load_timing).as_bytes());
        fnv1a(&mut hash, &[u8::from(entry.sweet_spot)]);
    }
    hash
}

/// The golden round's swings: spec 003's last two pitches are let go, so they are no longer
/// entries, and the two swings after them are spec 008's own (spec 008 research R10).
const GOLDEN_SWINGS: usize = 8;

/// Checksum of the rules' flight path for the golden round's swings, flown from the same contact
/// steps the scripted round swings at. These are the rules' paths, not the shown ball, which
/// spec 004 blends from the contact point (FR-010a).
fn golden_flight_checksum() -> (u64, usize) {
    use derby::game::ball_flight::simulate_flight;
    let mut hash = 0xCBF2_9CE4_8422_2325;
    let mut points = 0;
    for (index, offset) in SC008_SWINGS.iter().take(GOLDEN_SWINGS).enumerate() {
        let offset = offset.expect("the golden round's first eight pitches are swung at");
        let contact_step = (PITCH_IDEAL_CONTACT_STEP as i64 + offset).max(0) as u64;
        let result = SwingResult::resolve(
            index as u64 + 1,
            contact_step,
            PITCH_IDEAL_CONTACT_STEP,
            WINDOW,
            GOLDEN_SEED,
        );
        let path = simulate_flight(&result.launch())
            .map(|flight| flight.path)
            .unwrap_or_default();
        points += path.len();
        for point in path {
            for value in point.to_array() {
                fnv1a(&mut hash, &value.to_bits().to_le_bytes());
            }
        }
    }
    (hash, points)
}

/// Recorded again for spec 014's real fence: three hard hits go further. The rest is spec 003's.
#[test]
fn spec_003_golden_round_is_unchanged() {
    let (snapshot, _) = play_traced_round(GOLDEN_SEED);
    let swings = &snapshot.swing_log[..GOLDEN_SWINGS];
    let log: Vec<_> = swings
        .iter()
        .map(|entry| {
            (
                entry.timing,
                entry.outcome,
                entry.distance_feet,
                entry.points,
                entry.contact_offset,
            )
        })
        .collect();
    let (path_hash, path_points) = golden_flight_checksum();
    use Outcome::{Foul, HomeRun, InPlay, Miss as Missed};
    use TimingClass::{Early, Foul as FoulTiming, Ideal, Late, Miss};
    assert_eq!(
        log,
        [
            (Ideal, HomeRun, 468, 216, 0),
            (Miss, Missed, 0, 0, -20),
            (FoulTiming, Foul, 141, 0, -15),
            (Early, InPlay, 247, 61, -9),
            (Ideal, HomeRun, 421, 205, -3),
            (Ideal, InPlay, 320, 80, 4),
            (Late, InPlay, 204, 50, 11),
            (Late, InPlay, 135, 33, 15),
        ]
    );
    assert_eq!(
        (
            swings.iter().map(|entry| entry.points).sum::<u32>(),
            swings
                .iter()
                .filter(|entry| entry.outcome == HomeRun)
                .count(),
            swings.iter().map(|entry| entry.distance_feet).max()
        ),
        (645, 2, Some(468))
    );
    assert_eq!(
        swing_log_hash(swings),
        0x8121_bc3d_69ca_9d19,
        "swing log changed"
    );
    assert_eq!(
        (path_hash, path_points),
        (0x79a3_d948_75b7_dbd5, 4452),
        "a rule flight path changed"
    );
}

/// Spec 005 SC-007: the golden round and the seeded replay are the same in either camera view.
/// The golden expectations above are checked in the default plate view; the side view must give
/// exactly the same round, hits, and flights.
#[test]
fn the_golden_round_and_replay_are_the_same_in_both_views() {
    assert_eq!(PlayerSettings::default().camera_view, CameraView::Plate);
    for seed in [GOLDEN_SEED, 0xC0FFEE] {
        let plate = play_traced_round_in(seed, PlayerSettings::default());
        let side = play_traced_round_in(
            seed,
            PlayerSettings {
                camera_view: CameraView::Side,
                ..PlayerSettings::default()
            },
        );
        assert_eq!(plate.0, side.0, "seed {seed:#x}: the round");
        assert_eq!(plate.1, side.1, "seed {seed:#x}: the flights");
    }
}

// --- Spec 007: a golden round with every load kind (FR-010, FR-015, research R6) -------------

/// Seed of the loaded golden round, chosen so that pitch 5's well-timed overswing crushes.
const LOADED_SEED: u64 = 11;

/// Steps held that are worth what `held` was with v0.7.0's 72-step pitch: the load's parts follow
/// the pitch's time (spec 014 T030).
fn for_the_pitch(held: u64) -> u64 {
    (held * PITCH_IDEAL_CONTACT_STEP).div_ceil(72)
}

/// The loaded round's swings: (offset from the ideal step, steps the load was held in v0.7.0).
const LOADED_SWINGS: [(i64, Option<u64>); 10] = [
    (0, None),        // none
    (0, Some(20)),    // tap
    (0, Some(60)),    // perfect: a sweet spot
    (2, Some(100)),   // over
    (0, Some(90)),    // over: a crush
    (7, Some(20)),    // a late tap, still in the tap's ideal band
    (-10, Some(110)), // an over outside the band
    (-5, Some(30)),   // tap
    (9, Some(50)),    // a late perfect load, no sweet spot
    (4, Some(120)),   // over
];

/// Plays the loaded round, swinging at the scripted steps with the load held as scripted. The
/// load may start before the pitch is released, as a player loading in the windup would.
fn play_loaded_round() -> PresentationSnapshot {
    let mut app = build_app();
    app.insert_resource(FixedRoundSeed(LOADED_SEED));
    app.world_mut().write_message(AssetsReady);
    app.update();
    app.world_mut().write_message(StartRound);
    app.update();

    for (offset, held) in LOADED_SWINGS {
        let mut guard = 0;
        while state(&app) != RoundState::PitchInFlight {
            run_fixed_steps(&mut app, 1);
            guard += 1;
            assert!(guard < 2_000, "pitch never launched");
        }
        let contact = (rule_step(&app) as i64 + PITCH_IDEAL_CONTACT_STEP as i64 + offset) as u64;
        while rule_step(&app) < contact {
            run_fixed_steps(&mut app, 1);
        }
        app.world_mut().write_message(SwingRequested {
            fixed_step: contact,
            load_started_step: held.map(|held| contact - for_the_pitch(held)),
        });
        app.update();
        assert_eq!(state(&app), RoundState::Result);
    }
    run_until_complete(&mut app)
}

/// Checksum of the rules' flight path for every loaded swing.
fn loaded_flight_checksum() -> (u64, usize) {
    use derby::game::ball_flight::simulate_flight;
    use derby::game::hitting::LoadState;
    let mut hash = 0xCBF2_9CE4_8422_2325;
    let mut points = 0;
    for (index, (offset, held)) in LOADED_SWINGS.iter().enumerate() {
        let result = SwingResult::resolve_loaded(
            index as u64 + 1,
            (PITCH_IDEAL_CONTACT_STEP as i64 + offset) as u64,
            held.map_or(LoadState::None, |held| {
                LoadState::from_held(for_the_pitch(held), Difficulty::Starter.load_parts())
            }),
            PITCH_IDEAL_CONTACT_STEP,
            WINDOW,
            LOADED_SEED,
        );
        let path = simulate_flight(&result.launch())
            .map(|flight| flight.path)
            .unwrap_or_default();
        points += path.len();
        for point in path {
            for value in point.to_array() {
                fnv1a(&mut hash, &value.to_bits().to_le_bytes());
            }
        }
    }
    (hash, points)
}

/// Recorded again for spec 014's real fence: the hits go further, with the same results.
#[test]
fn spec_007_loaded_round_is_unchanged() {
    use derby::game::hitting::LoadTiming::{Crush, None as Unloaded, Over, Perfect, Tap};
    let snapshot = play_loaded_round();
    assert_eq!(
        play_loaded_round(),
        snapshot,
        "the loaded round replays exactly"
    );

    let loads: Vec<_> = snapshot
        .swing_log
        .iter()
        .map(|entry| (entry.load_timing, entry.sweet_spot))
        .collect();
    assert_eq!(
        loads,
        [
            (Unloaded, false),
            (Tap, false),
            (Perfect, true),
            (Over, false),
            (Crush, false),
            (Tap, false),
            (Over, false),
            (Tap, false),
            (Perfect, false),
            (Over, false),
        ]
    );
    use Outcome::{HomeRun, InPlay};
    use TimingClass::{Early, Ideal, Late};
    let log: Vec<_> = snapshot
        .swing_log
        .iter()
        .map(|entry| {
            (
                entry.timing,
                entry.outcome,
                entry.distance_feet,
                entry.points,
                entry.contact_offset,
            )
        })
        .collect();
    assert_eq!(
        log,
        [
            (Ideal, HomeRun, 445, 211, 0),
            (Ideal, HomeRun, 491, 222, 0),
            (Ideal, HomeRun, 458, 214, 0),
            (Ideal, InPlay, 156, 38, 2),
            // The crush: the longest hit of the round.
            (Ideal, HomeRun, 522, 230, 0),
            // A +7 tap: labelled late, but inside the tap's band.
            (Late, HomeRun, 413, 203, 7),
            (Early, InPlay, 226, 56, -10),
            (Ideal, HomeRun, 421, 205, -5),
            (Late, InPlay, 338, 84, 9),
            (Ideal, InPlay, 157, 39, 4),
        ]
    );
    assert_eq!(
        (
            snapshot.score,
            snapshot.home_runs,
            snapshot.longest_hit_feet
        ),
        (1502, 6, 522)
    );
    let late_tap = &snapshot.swing_log[5];
    assert_eq!(
        late_tap.timing,
        TimingClass::Late,
        "the label keeps the real timing"
    );

    assert_eq!(
        swing_log_hash(&snapshot.swing_log),
        0x1d61_d53d_af5e_1d22,
        "loaded swing log changed"
    );
    assert_eq!(
        loaded_flight_checksum(),
        (0x3e1f_421d_0c7e_7167, 5860),
        "a loaded rule flight path changed"
    );
}

// --- Spec 006 US1: a round played by touch (T013) --------------------------------------------
//
// The crate's touch test helper is test-only and not visible here, so these tests add Bevy's
// `Touches` and its update system and write `TouchInput` messages directly.

mod touch_round {
    use bevy::app::{App, PreUpdate, Update};
    use bevy::input::touch::{TouchInput, TouchPhase, Touches, touch_screen_input_system};
    use bevy::input::{ButtonInput, InputSystems, keyboard::KeyCode, mouse::MouseButton};
    use bevy::math::Vec2;
    use bevy::prelude::*;
    use bevy::window::{PrimaryWindow, WindowResolution};
    use derby::app::{
        AssetsReady, FixedRoundSeed, GameRulesSet, PITCH_IDEAL_CONTACT_STEP, PresentationSnapshot,
        build_app,
    };
    use derby::game::state::RoundState;
    use derby::game::{PauseRequested, StartRound, SwingRequested};
    use derby::platform::persistence::PlayerSettings;
    use derby::presentation::input::GameplayInputPlugin;
    use derby::presentation::touch::TouchPlugin;

    use super::{TEST_SEED, rule_step, run_fixed_steps, run_until_complete, state};

    /// A phone held sideways, in logical pixels; the middle line is at x = 422.
    const WINDOW: (u32, u32) = (844, 390);
    const SWING_HALF: Vec2 = Vec2::new(700.0, 200.0);
    /// Where the Start, Resume and Play again buttons would be: the middle of the screen, which
    /// is in the swing half, so the tap would swing if the guard failed.
    const MENU_BUTTON: Vec2 = Vec2::new(430.0, 300.0);
    /// Swing moments relative to each pitch's ideal contact step, all inside the pitch window.
    const OFFSETS: [i64; 10] = [0, -14, -12, -6, -3, 3, 6, 12, 14, -1];

    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    enum Input {
        Space,
        Touch,
    }

    #[derive(Resource, Default)]
    struct SwingCount(usize);

    fn count_swings(mut swings: MessageReader<SwingRequested>, mut count: ResMut<SwingCount>) {
        count.0 += swings.read().count();
    }

    fn app() -> App {
        let mut app = build_app();
        app.insert_resource(FixedRoundSeed(TEST_SEED))
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<PlayerSettings>()
            .init_resource::<Touches>()
            .init_resource::<SwingCount>()
            .add_message::<TouchInput>()
            .add_systems(PreUpdate, touch_screen_input_system.in_set(InputSystems))
            .add_plugins((GameplayInputPlugin, TouchPlugin))
            .add_systems(Update, count_swings.after(GameRulesSet));
        app.world_mut().spawn((
            Window {
                resolution: WindowResolution::new(WINDOW.0, WINDOW.1),
                ..default()
            },
            PrimaryWindow,
        ));
        app.world_mut().write_message(AssetsReady);
        app.update();
        app
    }

    fn swings(app: &App) -> usize {
        app.world().resource::<SwingCount>().0
    }

    fn touch(app: &mut App, phase: TouchPhase, id: u64, position: Vec2) {
        app.world_mut().write_message(TouchInput {
            phase,
            position,
            window: Entity::PLACEHOLDER,
            force: None,
            id,
        });
    }

    /// A finger taps `at` on this frame, alongside `also` (what the tapped button would request).
    fn tap_with(app: &mut App, id: u64, at: Vec2, also: impl FnOnce(&mut App)) {
        touch(app, TouchPhase::Started, id, at);
        touch(app, TouchPhase::Ended, id, at);
        also(app);
        app.update();
    }

    fn press_space(app: &mut App) {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Space);
        app.update();
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.release_all();
        keys.clear();
    }

    fn launch(app: &mut App) {
        let mut guard = 0;
        while state(app) != RoundState::PitchInFlight {
            run_fixed_steps(app, 1);
            app.update();
            guard += 1;
            assert!(guard < 2_000, "pitch never launched");
        }
    }

    /// Plays a full round, swinging at `OFFSETS` by Space or by a swing-half touch. The round is
    /// started, paused and resumed by taps in the swing half (as the menu buttons would be).
    fn play(input: Input) -> PresentationSnapshot {
        let mut app = app();
        tap_with(&mut app, 100, MENU_BUTTON, |app| {
            app.world_mut().write_message(StartRound);
        });
        assert_eq!(state(&app), RoundState::Ready);
        assert_eq!(swings(&app), 0, "the tap on Start does not swing");

        for (pitch, offset) in OFFSETS.into_iter().enumerate() {
            launch(&mut app);
            if pitch == 2 {
                app.world_mut().write_message(PauseRequested);
                app.update();
                assert_eq!(state(&app), RoundState::Paused);
                tap_with(&mut app, 200, MENU_BUTTON, |app| {
                    app.world_mut().write_message(PauseRequested);
                });
                assert_eq!(state(&app), RoundState::PitchInFlight);
                assert_eq!(swings(&app), pitch, "a tap on Resume does not swing");
            }
            let contact = (rule_step(&app) as i64 + PITCH_IDEAL_CONTACT_STEP as i64 + offset)
                .max(rule_step(&app) as i64) as u64;
            while rule_step(&app) < contact {
                run_fixed_steps(&mut app, 1);
            }
            match input {
                Input::Space => press_space(&mut app),
                Input::Touch => {
                    let id = pitch as u64;
                    touch(&mut app, TouchPhase::Started, id, SWING_HALF);
                    app.update();
                    touch(&mut app, TouchPhase::Ended, id, SWING_HALF);
                    app.update();
                }
            }
            assert_eq!(state(&app), RoundState::Result, "pitch {pitch}");
            assert_eq!(swings(&app), pitch + 1, "pitch {pitch}");
        }
        let snapshot = run_until_complete(&mut app);
        tap_with(&mut app, 300, MENU_BUTTON, |app| {
            app.world_mut().write_message(StartRound);
        });
        assert_eq!(state(&app), RoundState::Ready, "play again");
        assert_eq!(
            swings(&app),
            OFFSETS.len(),
            "the tap on Play again does not swing"
        );
        snapshot
    }

    #[test]
    fn a_full_touch_round_matches_the_same_swings_by_space() {
        let by_touch = play(Input::Touch);
        let by_space = play(Input::Space);
        assert_eq!(by_touch.swing_log.len(), 10);
        assert_eq!(by_touch.swing_log, by_space.swing_log);
        assert_eq!(by_touch.score, by_space.score);
        assert_eq!(by_touch.home_runs, by_space.home_runs);
    }
}
