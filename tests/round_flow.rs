use bevy::math::Vec3;
use derby::game::Feet;
use derby::game::NormalizedDirection;
use derby::game::pitch::Pitch;
use derby::game::state::{Round, RoundState};
use derby::game::swing::{SwingResult, TimingClass};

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
