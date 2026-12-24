use std::ops::RangeInclusive;

use bevy::math::Vec3;

use super::Feet;
use super::ball_flight::{Flight, simulate_flight};
use super::hitting::{self, Contact, FieldZone, HitRng, HitType, Launch, LoadState, LoadTiming};
use super::pitch::Pitch;
use super::pitching::{Hand, Location, spot_rng};
use super::scoring::calculate_points;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimingClass {
    Early,
    Ideal,
    Late,
    Foul,
    Miss,
}

/// Everything a resolved pitch produced. Invariants: a miss has no launch, distance, points, hit
/// type, zone, or landing; a foul is never a home run and has no zone.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SwingResult {
    timing_class: TimingClass,
    contact_offset: i64,
    launch: Launch,
    distance: Feet,
    is_home_run: bool,
    points: u32,
    hit_type: Option<HitType>,
    zone: Option<FieldZone>,
    fair: bool,
    load_timing: LoadTiming,
    landing: Option<Vec3>,
}

impl SwingResult {
    pub fn new(
        timing_class: TimingClass,
        contact_offset: i64,
        launch: Launch,
        distance: Feet,
        is_home_run: bool,
        points: u32,
    ) -> Self {
        let is_contact = timing_class != TimingClass::Miss;
        let fair = is_contact && timing_class != TimingClass::Foul;

        Self {
            timing_class,
            contact_offset,
            launch: if is_contact { launch } else { Launch::NONE },
            distance: if is_contact { distance } else { Feet::ZERO },
            is_home_run: fair && is_home_run,
            points: if fair { points } else { 0 },
            hit_type: is_contact.then(|| HitType::from_launch_deg(launch.launch_deg())),
            zone: None,
            fair,
            load_timing: LoadTiming::None,
            landing: None,
        }
    }

    /// Records how the ball flew: a ball judged outside the lines is foul, with no zone, home
    /// run, or points. The marker point is where a grounder stops, or where anything else is
    /// judged (first landing, or the fence). Ignored for a miss.
    pub fn with_flight(mut self, flight: &Flight) -> Self {
        if self.timing_class == TimingClass::Miss {
            return self;
        }
        let grounder = self.hit_type == Some(HitType::Grounder);
        self.landing = Some(if grounder {
            flight.rest
        } else {
            flight.landing
        });
        self.fair = self.fair && flight.fair;
        self.zone = if self.fair {
            FieldZone::from_spray_deg(flight.landing_spray_deg)
        } else {
            None
        };
        if !self.fair {
            self.is_home_run = false;
            self.points = 0;
        }
        self
    }

    pub fn with_load_timing(mut self, load_timing: LoadTiming) -> Self {
        self.load_timing = load_timing;
        self
    }

    /// Resolves a swing at `pitch` `contact_step` steps after its release: the pitch gives the
    /// ideal moment, the window and the location in the batter's terms (spec 011). `swing_number` (1 to 10 within the round) and
    /// the round `seed` choose the swing's random stream, so the same inputs always give the same
    /// result, however many pitches were let go before it.
    pub fn resolve_pitch(
        swing_number: u64,
        contact_step: u64,
        load: LoadState,
        pitch: &Pitch,
        seed: u64,
    ) -> Self {
        Self::resolve_at(
            swing_number,
            contact_step,
            load,
            pitch.ideal_contact_step(),
            pitch.valid_window(),
            pitch.batter_location(),
            pitch.match_up().batter,
            seed,
        )
    }

    /// Resolves an unloaded swing at a pitch over the middle; see `resolve_loaded`.
    pub fn resolve(
        swing_number: u64,
        contact_step: u64,
        ideal_contact_step: u64,
        valid_window: RangeInclusive<u64>,
        seed: u64,
    ) -> Self {
        Self::resolve_loaded(
            swing_number,
            contact_step,
            LoadState::None,
            ideal_contact_step,
            valid_window,
            seed,
        )
    }

    /// Resolves a swing at a pitch over the middle, with the load state it carried; see
    /// `resolve_pitch`.
    pub fn resolve_loaded(
        swing_number: u64,
        contact_step: u64,
        load: LoadState,
        ideal_contact_step: u64,
        valid_window: RangeInclusive<u64>,
        seed: u64,
    ) -> Self {
        Self::resolve_at(
            swing_number,
            contact_step,
            load,
            ideal_contact_step,
            valid_window,
            Location::MIDDLE,
            Hand::Right,
            seed,
        )
    }

    /// `location` is in the batter's terms; the launch is worked out in them and mirrored into the
    /// world for a left-handed `batter` (spec 011 research R1).
    #[allow(clippy::too_many_arguments)]
    fn resolve_at(
        swing_number: u64,
        contact_step: u64,
        load: LoadState,
        ideal_contact_step: u64,
        valid_window: RangeInclusive<u64>,
        location: Location,
        batter: Hand,
        seed: u64,
    ) -> Self {
        // The chase roll comes first on every swing, so a location never moves a later draw.
        let mut spot_rng = spot_rng(seed, swing_number);
        let chase_missed = hitting::chase_misses(location, spot_rng.uniform());
        let Some(contact) = Contact::new(
            contact_step,
            ideal_contact_step,
            &valid_window,
            load.extra_ideal_steps(),
        )
        .filter(|_| !chase_missed) else {
            return Self::new(
                TimingClass::Miss,
                contact_step as i64 - ideal_contact_step as i64,
                Launch::NONE,
                Feet::ZERO,
                false,
                0,
            )
            .with_load_timing(load.timing());
        };

        let contact_offset = contact.offset;
        // The label comes from the raw offset: a tap's wider band helps the hit, not the label.
        let timing_class = if contact.forced_foul {
            TimingClass::Foul
        } else if contact_offset.abs() <= hitting::IDEAL_BAND_STEPS {
            TimingClass::Ideal
        } else if contact_offset < 0 {
            TimingClass::Early
        } else {
            TimingClass::Late
        };

        let mut rng = HitRng::for_pitch(seed, swing_number);
        let launch = hitting::launch(&contact, load, location, &mut rng, &mut spot_rng);
        let launch = match batter {
            Hand::Right => launch,
            Hand::Left => launch.mirrored(),
        };
        let Some(flight) = simulate_flight(&launch) else {
            return Self::new(timing_class, contact_offset, launch, Feet::ZERO, false, 0)
                .with_load_timing(load.timing());
        };
        let distance = flight.scored_distance;
        let points = calculate_points(distance, flight.crossed_fence);

        Self::new(
            timing_class,
            contact_offset,
            launch,
            distance,
            flight.crossed_fence,
            points,
        )
        .with_flight(&flight)
        .with_load_timing(load.timing())
    }

    pub fn timing_class(&self) -> TimingClass {
        self.timing_class
    }

    pub fn contact_offset(&self) -> i64 {
        self.contact_offset
    }

    pub fn launch(&self) -> Launch {
        self.launch
    }

    pub fn distance(&self) -> Feet {
        self.distance
    }

    pub fn is_home_run(&self) -> bool {
        self.is_home_run
    }

    pub fn points(&self) -> u32 {
        self.points
    }

    /// `None` for a miss.
    pub fn hit_type(&self) -> Option<HitType> {
        self.hit_type
    }

    /// `None` for a miss or a foul.
    pub fn zone(&self) -> Option<FieldZone> {
        self.zone
    }

    /// `false` for a miss or a foul.
    pub fn fair(&self) -> bool {
        self.fair
    }

    /// The load timing; `Crush` when the launch crushed.
    pub fn load_timing(&self) -> LoadTiming {
        if self.launch.crush() {
            LoadTiming::Crush
        } else {
            self.load_timing
        }
    }

    pub fn sweet_spot(&self) -> bool {
        self.launch.sweet_spot()
    }

    /// First ground contact in the flight frame (feet), for the landing marker.
    pub fn landing(&self) -> Option<Vec3> {
        self.landing
    }
}

#[cfg(test)]
mod tests {
    use super::{SwingResult, TimingClass};
    use crate::game::ball_flight::fence_feet;
    use crate::game::hitting::{EXIT_SPEED_MAX, FieldZone, LoadTiming, spray_deg_of};
    use bevy::math::Vec3Swizzles;

    #[test]
    fn classifies_early_ideal_and_late_contact() {
        assert_eq!(
            SwingResult::resolve(1, 50, 60, 45..=75, 0).timing_class(),
            TimingClass::Early
        );
        assert_eq!(
            SwingResult::resolve(2, 60, 60, 45..=75, 0).timing_class(),
            TimingClass::Ideal
        );
        assert_eq!(
            SwingResult::resolve(3, 70, 60, 45..=75, 0).timing_class(),
            TimingClass::Late
        );
    }

    #[test]
    fn maps_ideal_edge_and_miss_timing_bands() {
        let ideal_early_edge = SwingResult::resolve(1, 54, 60, 45..=75, 0);
        let ideal_late_edge = SwingResult::resolve(1, 66, 60, 45..=75, 0);
        let early_contact = SwingResult::resolve(1, 53, 60, 45..=75, 0);
        let late_contact = SwingResult::resolve(1, 67, 60, 45..=75, 0);
        let early_miss = SwingResult::resolve(1, 44, 60, 45..=75, 0);
        let late_miss = SwingResult::resolve(1, 76, 60, 45..=75, 0);

        assert_eq!(ideal_early_edge.timing_class(), TimingClass::Ideal);
        assert_eq!(ideal_late_edge.timing_class(), TimingClass::Ideal);
        assert_eq!(early_contact.timing_class(), TimingClass::Early);
        assert_eq!(late_contact.timing_class(), TimingClass::Late);
        assert!(early_contact.distance().value() > 0.0);
        assert!(late_contact.distance().value() > 0.0);
        assert_eq!(early_miss.timing_class(), TimingClass::Miss);
        assert_eq!(late_miss.timing_class(), TimingClass::Miss);
        assert_eq!(early_miss.distance().value(), 0.0);
        assert_eq!(late_miss.distance().value(), 0.0);
        assert_eq!(early_miss.points(), 0);
        assert_eq!(late_miss.points(), 0);
    }

    #[test]
    fn resolves_fouls_and_misses_without_home_runs() {
        let foul = SwingResult::resolve(4, 45, 60, 45..=75, 0);
        let miss = SwingResult::resolve(5, 44, 60, 45..=75, 0);

        assert_eq!(foul.timing_class(), TimingClass::Foul);
        assert!(!foul.is_home_run());
        assert!(!foul.fair());
        assert_eq!(foul.zone(), None);
        assert!(foul.landing().is_some());
        assert_eq!(miss.timing_class(), TimingClass::Miss);
        assert_eq!(miss.distance().value(), 0.0);
        assert_eq!(miss.hit_type(), None);
        assert_eq!(miss.zone(), None);
        assert_eq!(miss.landing(), None);
        assert!(!miss.fair());
    }

    #[test]
    fn a_fair_hit_records_its_type_zone_and_landing() {
        let ideal = SwingResult::resolve(1, 60, 60, 45..=75, 0);

        assert!(ideal.fair());
        assert!(ideal.hit_type().is_some());
        assert_eq!(ideal.zone(), Some(FieldZone::Center));
        assert_eq!(ideal.load_timing(), LoadTiming::None);
        assert!(!ideal.sweet_spot());
        let landing = ideal.landing().expect("a hit lands");
        assert!(ideal.is_home_run());
        assert!(
            (landing.length() - fence_feet(landing.xz())).abs() < 0.01,
            "a home run is judged where it crosses the fence"
        );

        let single = SwingResult::resolve(1, 67, 60, 45..=75, 0);
        let landing = single.landing().expect("a hit lands");
        assert!(!single.is_home_run());
        assert_eq!(landing.y, 0.0);
        assert!(
            (landing.length() - single.distance().value()).abs() < 0.01,
            "a ball in the park is judged where it first lands"
        );
    }

    #[test]
    fn bounds_result_distance_and_launch_speed() {
        let result = SwingResult::resolve(6, 60, 60, 45..=75, 0);

        assert!(result.distance().value() <= 600.0);
        assert!(result.launch().exit_speed() <= EXIT_SPEED_MAX);
    }

    #[test]
    fn flight_outcome_rewards_ideal_timing() {
        let ideal = SwingResult::resolve(1, 60, 60, 45..=75, 0);
        let early = SwingResult::resolve(1, 53, 60, 45..=75, 0);
        let late = SwingResult::resolve(1, 67, 60, 45..=75, 0);

        assert!(ideal.is_home_run());
        assert!(ideal.points() > early.points().max(late.points()));
        assert!(!early.is_home_run());
        assert!(!late.is_home_run());
        assert!(ideal.distance() > early.distance());
        assert!(ideal.distance() > late.distance());
    }

    #[test]
    fn early_contact_is_pulled_left_and_late_contact_pushed_right() {
        for seed in 0..10 {
            let spray = |step| {
                spray_deg_of(
                    SwingResult::resolve(1, step, 60, 45..=75, seed)
                        .landing()
                        .unwrap(),
                )
            };
            let (early, ideal, late) = (spray(52), spray(60), spray(68));
            assert!(
                early > 9.0,
                "seed {seed}: early lands left of center, got {early}"
            );
            assert!(
                ideal.abs() < 27.0,
                "seed {seed}: ideal stays between the gaps, got {ideal}"
            );
            assert!(
                late < -9.0,
                "seed {seed}: late lands right of center, got {late}"
            );
        }
    }

    #[test]
    fn a_tap_keeps_the_real_timing_label() {
        use crate::game::hitting::LoadState;
        let tap = LoadState::from_held(20, crate::game::pitching::Difficulty::Starter.load_parts());
        for (step, class) in [
            (66, TimingClass::Ideal),
            (67, TimingClass::Late),
            (68, TimingClass::Late),
            (53, TimingClass::Early),
        ] {
            let result = SwingResult::resolve_loaded(1, step, tap, 60, 45..=75, 0);
            assert_eq!(result.timing_class(), class, "step {step}");
        }
    }

    #[test]
    fn a_ball_landing_foul_scores_nothing() {
        // Late contact near the window end is aimed at the right-field line; some seeds land foul.
        let foul = (0..200)
            .map(|seed| SwingResult::resolve(1, 75, 60, 45..=75, seed))
            .find(|result| !result.fair())
            .expect("some late swings slice foul");
        assert_eq!(foul.timing_class(), TimingClass::Late);
        assert_eq!(foul.points(), 0);
        assert_eq!(foul.zone(), None);
        assert!(!foul.is_home_run());
        assert!(spray_deg_of(foul.landing().unwrap()) < -45.0);
    }

    // --- Spec 011 T006: a left-handed batter's hit is the mirror (contracts/mirror-rules.md) ---

    use crate::game::hitting::LoadState;
    use crate::game::pitch::Pitch;
    use crate::game::pitching::{Difficulty, Hand, Location, MatchUp, PitchPlan, PitchType};
    use bevy::math::Vec3;

    /// The zone in fair territory across center field from `zone`.
    fn mirrored_zone(zone: FieldZone) -> FieldZone {
        match zone {
            FieldZone::LeftLine => FieldZone::RightLine,
            FieldZone::LeftCenter => FieldZone::RightCenter,
            FieldZone::Center => FieldZone::Center,
            FieldZone::RightCenter => FieldZone::LeftCenter,
            FieldZone::RightLine => FieldZone::LeftLine,
        }
    }

    /// Places every difficulty chooses: Starter's three spots, Medium's and Hard's zone in quarters
    /// of a half zone, and where Hard misses it.
    fn every_location() -> Vec<Location> {
        let quarters = (-4..=4).flat_map(|u| {
            (-4..=4).map(move |v| Location::new(u as f32 / 4.0, v as f32 / 4.0).expect("finite"))
        });
        let misses = [
            (1.3, 0.0),
            (1.3, 0.9),
            (-1.5, 0.0),
            (-1.7, -0.5),
            (0.5, -1.5),
            (0.0, 1.5),
        ]
        .map(|(u, v)| Location::new(u, v).expect("finite"));
        quarters.chain(misses).collect()
    }

    /// A right-handed batter's result against `location`, and a left-handed batter's against the
    /// same pitch mirrored, from each pitcher's hand that throws it there.
    fn mirrored_swings(
        location: Location,
        step: u64,
        load: LoadState,
        seed: u64,
    ) -> Vec<(SwingResult, SwingResult, String)> {
        let kind = PitchType::FourSeam;
        let right = Pitch::new(1, Difficulty::Hard, PitchPlan { kind, location });
        let lefties = [
            // A right-handed pitcher throws it to the mirrored spot.
            (Hand::Right, location.mirrored()),
            // A left-handed pitcher's plan stays in his terms; the pitch itself is mirrored.
            (Hand::Left, location),
        ];
        let swing_number = 1 + seed % 10;
        let resolve =
            |pitch: &Pitch| SwingResult::resolve_pitch(swing_number, step, load, pitch, seed);
        lefties
            .into_iter()
            .map(|(pitcher, planned)| {
                let match_up = MatchUp {
                    batter: Hand::Left,
                    pitcher,
                };
                let plan = PitchPlan {
                    kind,
                    location: planned,
                };
                let left = Pitch::for_match_up(1, Difficulty::Hard, plan, match_up);
                assert_eq!(left.ideal_contact_step(), right.ideal_contact_step());
                assert_eq!(left.valid_window(), right.valid_window());
                let context = format!("{location:?} step {step} {load:?} seed {seed} {pitcher:?}");
                (resolve(&right), resolve(&left), context)
            })
            .collect()
    }

    #[test]
    fn a_left_handed_batters_hit_is_the_mirror_of_a_right_handers() {
        let parts = Difficulty::Hard.load_parts();
        let loads = [
            LoadState::None,
            LoadState::from_held(parts.perfect_from() / 2, parts),
            LoadState::from_held(parts.perfect_from(), parts),
            LoadState::from_held(parts.over_from(), parts),
        ];
        let (mut hits, mut pulled_right) = (0, 0);
        for location in every_location() {
            let window = Pitch::new(
                1,
                Difficulty::Hard,
                PitchPlan {
                    kind: PitchType::FourSeam,
                    location,
                },
            )
            .valid_window();
            for step in *window.start() - 1..=*window.end() + 1 {
                for load in loads {
                    for seed in (0..50).filter(|seed| (seed + step) % 5 == 0 || location.u() == 0.0)
                    {
                        for (right, left, context) in mirrored_swings(location, step, load, seed) {
                            assert_eq!(left.timing_class(), right.timing_class(), "{context}");
                            assert_eq!(left.contact_offset(), right.contact_offset(), "{context}");
                            assert_eq!(left.points(), right.points(), "{context}");
                            assert_eq!(left.fair(), right.fair(), "{context}");
                            assert_eq!(left.is_home_run(), right.is_home_run(), "{context}");
                            assert_eq!(left.hit_type(), right.hit_type(), "{context}");
                            assert_eq!(left.load_timing(), right.load_timing(), "{context}");
                            let feet = (left.distance().value() - right.distance().value()).abs();
                            assert!(feet <= 1.0, "{context}: {feet} feet apart");
                            assert_eq!(left.zone(), right.zone().map(mirrored_zone), "{context}");
                            match (right.landing(), left.landing()) {
                                (Some(right), Some(left)) => {
                                    let mirror = Vec3::new(-right.x, right.y, right.z);
                                    let apart = left.distance(mirror);
                                    assert!(apart <= 1.0, "{context}: lands {apart} feet off");
                                    hits += 1;
                                    pulled_right += usize::from(left.x < 0.0 && right.x > 0.0);
                                }
                                (None, None) => {}
                                other => panic!("{context}: {other:?}"),
                            }
                        }
                    }
                }
            }
        }
        assert!(hits > 10_000, "{hits} hits compared");
        assert!(
            pulled_right > hits / 5,
            "{pulled_right} of {hits} pulled to right field"
        );
    }

    #[test]
    fn inside_is_the_batters_side_of_the_plate() {
        // On time, an inside pitch is pulled: to left field by a right-hander, to right field by a
        // left-hander, and the inside is on the first-base side (-X) for a left-hander.
        let at = |u| Location::new(u, 0.0).expect("finite");
        let pitch = |batter, u| {
            let match_up = MatchUp {
                batter,
                pitcher: Hand::Right,
            };
            let plan = PitchPlan {
                kind: PitchType::FourSeam,
                location: at(u),
            };
            Pitch::for_match_up(1, Difficulty::Starter, plan, match_up)
        };
        let landing_spray = |pitch: &Pitch, seed| {
            let result = SwingResult::resolve_pitch(
                1,
                pitch.ideal_contact_step(),
                LoadState::None,
                pitch,
                seed,
            );
            spray_deg_of(result.landing().expect("an on-time swing lands"))
        };
        let righty_inside = pitch(Hand::Right, 1.0);
        let lefty_inside = pitch(Hand::Left, -1.0);
        assert!(lefty_inside.ideal_contact_step() < pitch(Hand::Left, 0.0).ideal_contact_step());
        assert!(lefty_inside.ideal_contact_step() < pitch(Hand::Left, 1.0).ideal_contact_step());
        assert_eq!(
            lefty_inside.ideal_contact_step(),
            righty_inside.ideal_contact_step()
        );
        let (mut righty_pull, mut lefty_pull) = (0.0, 0.0);
        for seed in 0..50 {
            let middle = landing_spray(&pitch(Hand::Right, 0.0), seed);
            righty_pull += landing_spray(&righty_inside, seed) - middle;
            let middle = landing_spray(&pitch(Hand::Left, 0.0), seed);
            lefty_pull += landing_spray(&lefty_inside, seed) - middle;
        }
        assert!(
            righty_pull > 50.0,
            "a right-hander pulls an inside pitch to left: {righty_pull}"
        );
        assert!(
            lefty_pull < -50.0,
            "a left-hander pulls it to right: {lefty_pull}"
        );
        assert!(
            (righty_pull + lefty_pull).abs() < 1.0,
            "{righty_pull} and {lefty_pull}"
        );
    }
}
