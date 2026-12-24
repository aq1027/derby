//! Ball flight after contact (spec 003, research R5).
//!
//! A fixed 120 Hz semi-implicit Euler step with gravity, air drag, and spin (Magnus) force. The
//! fence is 330 feet away down the lines and 400 in center, 8 feet high (spec 014): a fair ball crossing above it is a home run, judged at
//! the crossing; one reaching it lower stops at the wall and drops. Every ball bounces and rolls
//! to rest for display; grounders are scored where they stop (at most 180 feet), other hits where
//! they first land. The path is computed once by the rules and replayed by the presentation, so
//! the ball on screen lands where it was scored (FR-013).

use bevy::math::{Vec2, Vec3, Vec3Swizzles};

use super::Feet;
use super::hitting::{
    GROUND_KEEP, GROUND_RESTITUTION, GROUNDER_MAX_FEET, HitType, K_DRAG, K_MAGNUS, Launch,
    MIN_BOUNCE_SPEED, ROLL_DECEL, SPIN_DECAY_SECONDS, is_fair_spray, spray_deg_of,
};

pub const GRAVITY_FEET_PER_SECOND_SQUARED: f32 = 32.174;
/// The fence's distance from home down both foul lines, and in dead center.
pub const FENCE_LINE_FEET: f32 = 330.0;
pub const FENCE_CENTER_FEET: f32 = 400.0;
pub const FIXED_STEP_SECONDS: f32 = 1.0 / 120.0;
/// Safety limit: a flight ends after this many steps (about 16.7 s) wherever the ball is.
pub const MAX_FLIGHT_STEPS: u32 = 2_000;
/// Safety limit: a flight ends once the ball is this far from the plate.
pub const MAX_FLIGHT_FEET: f32 = 600.0;
pub const HOME_RUN_HEIGHT_FEET: f32 = 8.0;
pub const CONTACT_ORIGIN_FEET: Vec3 = Vec3::new(0.0, 3.0, 0.0);

/// The fence's distance from home in feet, toward `direction` (across to left field, and out to
/// center) of any length. The rules judge by it and the field is drawn from it. Between the lines
/// it is the line's distance plus the rest times the cosine of twice the angle from center, so it
/// has no corner; past them it stays the line's.
pub fn fence_feet(direction: Vec2) -> f32 {
    let (across, out) = (direction.x * direction.x, direction.y * direction.y);
    if direction.y <= 0.0 || across >= out {
        return FENCE_LINE_FEET;
    }
    FENCE_LINE_FEET + (FENCE_CENTER_FEET - FENCE_LINE_FEET) * (out - across) / (out + across)
}

/// Where the ball is in its flight (data-model.md `Flight` state transitions).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlightPhase {
    /// In the air: before its first landing, between bounces, or dropping at the wall.
    Airborne,
    Rolling,
    AtRest,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BallFlight {
    position: Vec3,
    velocity: Vec3,
    /// Spin as an axis scaled by revolutions per minute; zero after the first ground contact.
    spin_rpm: Vec3,
    grounder: bool,
    phase: FlightPhase,
    elapsed_steps: u32,
    crossed_fence: bool,
    /// Stopped by the wall or by the grounder limit: the ball only drops from here.
    stopped: bool,
    /// Where the ball is judged: its first ground contact, or the fence point (at ground level)
    /// for a ball leaving the field or stopped at the wall.
    landing: Option<Vec3>,
    first_ground: Option<Vec3>,
    peak_height: f32,
}

impl BallFlight {
    /// A ball leaving `origin` as `launch` describes; `None` for a launch with no speed.
    pub fn new(origin: Vec3, launch: &Launch) -> Option<Self> {
        let speed = launch.exit_speed();
        if !origin.is_finite() || !speed.is_finite() || speed <= 0.0 {
            return None;
        }

        let spray = launch.spray_deg().to_radians();
        let outward = Vec3::new(spray.sin(), 0.0, spray.cos());
        // Backspin turns about the horizontal axis across the launch (lifting a ball moving
        // outward); sidespin about the vertical, positive curving toward left field (+X).
        let spin_rpm =
            outward.cross(Vec3::Y) * launch.backspin_rpm() + Vec3::Y * launch.sidespin_rpm();
        Some(Self {
            position: origin,
            velocity: launch.direction().value() * speed,
            spin_rpm,
            grounder: HitType::from_launch_deg(launch.launch_deg()) == HitType::Grounder,
            phase: FlightPhase::Airborne,
            elapsed_steps: 0,
            crossed_fence: false,
            stopped: false,
            landing: None,
            first_ground: None,
            peak_height: origin.y,
        })
    }

    pub fn position(&self) -> Vec3 {
        self.position
    }

    pub fn phase(&self) -> FlightPhase {
        self.phase
    }

    pub fn is_complete(&self) -> bool {
        self.phase == FlightPhase::AtRest
    }

    pub fn is_home_run(&self) -> bool {
        self.crossed_fence
    }

    pub fn elapsed_steps(&self) -> u32 {
        self.elapsed_steps
    }

    /// Where the ball is judged: its first ground contact, or where it crossed or met the fence
    /// (FR-009, FR-010). `None` until then.
    pub fn landing(&self) -> Option<Vec3> {
        self.landing
    }

    /// Spray angle of the landing point (of the ball now, before it lands), in degrees.
    pub fn landing_spray_deg(&self) -> f32 {
        spray_deg_of(self.landing.unwrap_or(self.position))
    }

    /// Whether the landing point is in fair territory; on the line is fair.
    pub fn fair(&self) -> bool {
        is_fair_spray(self.landing_spray_deg())
    }

    pub fn peak_height(&self) -> f32 {
        self.peak_height
    }

    /// The scored distance (data-model.md `Flight.scored_distance`): where a grounder stops,
    /// the first landing of a home run beyond the fence, the fence for a ball stopped at the
    /// wall, and the first landing of anything else.
    pub fn scored_distance(&self) -> Feet {
        let point = if self.grounder {
            self.position
        } else if self.crossed_fence {
            self.first_ground.unwrap_or(self.position)
        } else {
            self.landing.unwrap_or(self.position)
        };
        Feet::from_value(point.xz().length().min(MAX_FLIGHT_FEET))
    }

    /// Advances one fixed step; returns `false` once the ball is at rest.
    pub fn advance(&mut self) -> bool {
        if self.phase == FlightPhase::AtRest {
            return false;
        }

        let before = self.position;
        match self.phase {
            FlightPhase::Airborne => {
                let drag = -K_DRAG * self.velocity.length() * self.velocity;
                let magnus = K_MAGNUS / 1_000.0 * self.spin_rpm.cross(self.velocity);
                let gravity = Vec3::NEG_Y * GRAVITY_FEET_PER_SECOND_SQUARED;
                self.velocity += (gravity + drag + magnus) * FIXED_STEP_SECONDS;
                self.position += self.velocity * FIXED_STEP_SECONDS;
                self.spin_rpm *= (-FIXED_STEP_SECONDS / SPIN_DECAY_SECONDS).exp();
            }
            FlightPhase::Rolling => {
                let speed = self.velocity.xz().length();
                let slowed = (speed - ROLL_DECEL * FIXED_STEP_SECONDS).max(0.0);
                self.velocity = if speed > 0.0 {
                    self.velocity * (slowed / speed)
                } else {
                    Vec3::ZERO
                };
                self.position += self.velocity * FIXED_STEP_SECONDS;
                if slowed == 0.0 {
                    self.phase = FlightPhase::AtRest;
                }
            }
            FlightPhase::AtRest => unreachable!(),
        }
        self.elapsed_steps += 1;

        self.check_fence(before);
        self.check_grounder_limit(before);
        if self.phase == FlightPhase::Airborne && self.position.y <= 0.0 {
            self.touch_ground(before);
        }
        self.peak_height = self.peak_height.max(self.position.y);

        if self.phase != FlightPhase::AtRest
            && (self.elapsed_steps >= MAX_FLIGHT_STEPS
                || self.position.xz().length() >= MAX_FLIGHT_FEET)
        {
            self.phase = FlightPhase::AtRest;
        }
        if self.phase == FlightPhase::AtRest && self.landing.is_none() {
            self.landing = Some(ground(self.position));
        }

        true
    }

    /// The fence is judged once, where the ball reaches it.
    fn check_fence(&mut self, before: Vec3) {
        // How far short of the fence it is, in its own direction.
        let short = |point: Vec3| fence_feet(point.xz()) - point.xz().length();
        let (was, now) = (short(before), short(self.position));
        if self.crossed_fence || self.stopped || !(was > 0.0 && now <= 0.0) {
            return;
        }
        let share = was / (was - now);
        let crossing = before.lerp(self.position, share);
        if self.landing.is_none() && crossing.y >= HOME_RUN_HEIGHT_FEET {
            self.crossed_fence = true;
            self.landing = Some(ground(crossing));
        } else {
            // Below the top of the wall, or after a bounce: the wall stops it.
            self.landing.get_or_insert(ground(crossing));
            self.stop_at(crossing);
        }
    }

    /// No grounder goes past the grounder limit (clarification 2).
    fn check_grounder_limit(&mut self, before: Vec3) {
        let (was, now) = (before.xz().length(), self.position.xz().length());
        if !self.grounder || self.stopped || now < GROUNDER_MAX_FEET {
            return;
        }
        let share = ((GROUNDER_MAX_FEET - was) / (now - was)).clamp(0.0, 1.0);
        self.stop_at(before.lerp(self.position, share));
    }

    /// Takes away the ball's horizontal motion at `point`; it drops from there if in the air.
    fn stop_at(&mut self, point: Vec3) {
        self.stopped = true;
        self.position = point;
        self.velocity = Vec3::new(0.0, self.velocity.y.min(0.0), 0.0);
        self.spin_rpm = Vec3::ZERO;
        if point.y <= 0.0 {
            self.position.y = 0.0;
            self.phase = FlightPhase::AtRest;
        } else {
            self.phase = FlightPhase::Airborne;
        }
    }

    fn touch_ground(&mut self, before: Vec3) {
        // End exactly where the path meets the ground, not one step below it.
        let share = before.y / (before.y - self.position.y);
        self.position = before.lerp(self.position, share.clamp(0.0, 1.0));
        self.position.y = 0.0;
        self.first_ground.get_or_insert(self.position);
        self.landing.get_or_insert(self.position);
        self.spin_rpm = Vec3::ZERO;

        if self.crossed_fence || self.stopped {
            self.phase = FlightPhase::AtRest;
            return;
        }
        let rebound = -self.velocity.y * GROUND_RESTITUTION;
        self.velocity.x *= GROUND_KEEP;
        self.velocity.z *= GROUND_KEEP;
        if rebound < MIN_BOUNCE_SPEED {
            self.velocity.y = 0.0;
            self.phase = FlightPhase::Rolling;
        } else {
            self.velocity.y = rebound;
        }
    }
}

fn ground(point: Vec3) -> Vec3 {
    Vec3::new(point.x, 0.0, point.z)
}

/// A flown ball: its per-step path and how it is judged (data-model.md `Flight`).
#[derive(Debug, Clone, PartialEq)]
pub struct Flight {
    /// One position per rule step, from contact to rest; replayed by the presentation.
    pub path: Vec<Vec3>,
    /// First ground contact, or the fence point for a ball leaving over or stopped at the wall.
    pub landing: Vec3,
    /// Where the ball came to rest.
    pub rest: Vec3,
    pub scored_distance: Feet,
    pub landing_spray_deg: f32,
    pub peak_height: f32,
    pub crossed_fence: bool,
    pub fair: bool,
}

/// Flies `launch` from the contact point to rest; `None` for a launch with no speed.
pub fn simulate_flight(launch: &Launch) -> Option<Flight> {
    let mut flight = BallFlight::new(CONTACT_ORIGIN_FEET, launch)?;
    let mut path = vec![flight.position()];
    while flight.advance() {
        path.push(flight.position());
    }
    let landing = flight.landing().expect("a finished flight has a landing");

    Some(Flight {
        path,
        landing,
        rest: flight.position(),
        scored_distance: flight.scored_distance(),
        landing_spray_deg: flight.landing_spray_deg(),
        peak_height: flight.peak_height(),
        crossed_fence: flight.is_home_run(),
        fair: flight.fair(),
    })
}

#[cfg(test)]
mod tests {
    use bevy::math::{Vec2, Vec2Swizzles, Vec3, Vec3Swizzles};

    use super::{
        BallFlight, CONTACT_ORIGIN_FEET, FIXED_STEP_SECONDS, Flight,
        GRAVITY_FEET_PER_SECOND_SQUARED, MAX_FLIGHT_FEET, MAX_FLIGHT_STEPS, fence_feet,
        simulate_flight,
    };
    use crate::game::hitting::{
        FieldZone, GROUNDER_MAX_FEET, HitRng, HitType, Launch, spray_deg_of,
    };

    fn launch(spray_deg: f32, launch_deg: f32, speed: f32, backspin: f32, sidespin: f32) -> Launch {
        Launch::new(
            spray_deg, launch_deg, speed, backspin, sidespin, false, false,
        )
    }

    /// A spinless launch.
    fn fly(spray_deg: f32, launch_deg: f32, speed: f32) -> Flight {
        simulate_flight(&launch(spray_deg, launch_deg, speed, 0.0, 0.0)).unwrap()
    }

    #[test]
    fn completes_with_bounded_distance() {
        let mut flight =
            BallFlight::new(CONTACT_ORIGIN_FEET, &launch(0.0, 35.0, 115.0, 0.0, 0.0)).unwrap();

        for _ in 0..=MAX_FLIGHT_STEPS {
            if flight.is_complete() {
                break;
            }
            flight.advance();
        }

        assert!(flight.is_complete());
        assert!(flight.scored_distance().value() <= MAX_FLIGHT_FEET);
    }

    #[test]
    fn marks_a_high_fence_crossing_as_home_run() {
        let flight = simulate_flight(&launch(0.0, 30.0, 165.0, 2_000.0, 0.0)).unwrap();
        assert!(flight.crossed_fence);
        assert!(flight.scored_distance.value() > fence_feet(flight.landing.xz()));
    }

    #[test]
    fn simulated_path_ends_at_rest() {
        let flight = fly(0.0, 35.0, 100.0);

        assert_eq!(flight.path.last().copied(), Some(flight.rest));
        assert_eq!(flight.rest.y, 0.0);
        assert!(simulate_flight(&launch(0.0, 30.0, 0.0, 0.0, 0.0)).is_none());
    }

    // --- US1: fair or foul where the ball lands (FR-009, FR-010) ---

    #[test]
    fn a_landing_on_either_foul_line_is_fair() {
        for line in [45.0, -45.0] {
            let flight = fly(line, 30.0, 80.0);
            assert!(!flight.crossed_fence);
            assert!((flight.landing_spray_deg - line).abs() < 1e-3);
            assert!(flight.fair, "{line}° is on the line");
        }
        assert!(!fly(45.5, 30.0, 80.0).fair);
        assert!(!fly(-45.5, 30.0, 80.0).fair);
    }

    #[test]
    fn landing_zones_follow_the_landing_spray() {
        let zone = |spray| FieldZone::from_spray_deg(fly(spray, 30.0, 80.0).landing_spray_deg);
        assert_eq!(zone(45.0), Some(FieldZone::LeftLine));
        assert_eq!(zone(27.0), Some(FieldZone::LeftCenter));
        assert_eq!(zone(9.0), Some(FieldZone::Center));
        assert_eq!(zone(0.0), Some(FieldZone::Center));
        assert_eq!(zone(-9.0), Some(FieldZone::Center));
        assert_eq!(zone(-27.0), Some(FieldZone::RightCenter));
        assert_eq!(zone(-45.0), Some(FieldZone::RightLine));
        assert_eq!(zone(60.0), None);
    }

    #[test]
    fn a_ball_that_lands_records_its_first_ground_contact() {
        let flight = fly(-20.0, 30.0, 80.0);
        assert_eq!(flight.landing.y, 0.0);
        assert!((flight.scored_distance.value() - flight.landing.xz().length()).abs() < 1e-3);
        assert!((spray_deg_of(flight.landing) + 20.0).abs() < 1e-3);
    }

    #[test]
    fn a_fence_crossing_is_judged_at_the_crossing() {
        let flight = simulate_flight(&launch(30.0, 30.0, 165.0, 2_000.0, 0.0)).unwrap();
        assert!(flight.crossed_fence);
        assert!(
            (flight.landing.xz().length() - fence_feet(flight.landing.xz())).abs() < 0.01,
            "landing at the fence, not where the ball later comes down: {}",
            flight.landing
        );
        assert!(flight.scored_distance.value() > fence_feet(flight.landing.xz()));
        assert!((flight.landing_spray_deg - 30.0).abs() < 1e-3);
        assert!(flight.fair);
    }

    // --- US2: drag, spin, the fence wall, and bounces (FR-006 to FR-010, FR-013, SC-011) ---

    /// Carry of a spinless flight with gravity alone, from the contact height to the ground.
    fn carry_without_air(launch_deg: f32, speed: f32) -> f32 {
        let (vy, vh) = (
            speed * launch_deg.to_radians().sin(),
            speed * launch_deg.to_radians().cos(),
        );
        let g = GRAVITY_FEET_PER_SECOND_SQUARED;
        let time = (vy + (vy * vy + 2.0 * g * CONTACT_ORIGIN_FEET.y).sqrt()) / g;
        vh * time
    }

    #[test]
    fn drag_shortens_a_flight_compared_with_gravity_alone() {
        let flight = fly(0.0, 30.0, 110.0);
        let vacuum = carry_without_air(30.0, 110.0);
        assert!(
            flight.scored_distance.value() < vacuum * 0.9,
            "drag carry {} vs vacuum {vacuum}",
            flight.scored_distance.value()
        );
    }

    #[test]
    fn backspin_lengthens_a_fly_ball() {
        let plain = fly(0.0, 30.0, 120.0);
        let spun = simulate_flight(&launch(0.0, 30.0, 120.0, 2_250.0, 0.0)).unwrap();
        assert!(spun.scored_distance.value() > plain.scored_distance.value() + 10.0);
        assert!(spun.peak_height > plain.peak_height);
    }

    #[test]
    fn sidespin_curves_toward_its_side() {
        let toward_left = simulate_flight(&launch(0.0, 30.0, 120.0, 2_000.0, 1_400.0)).unwrap();
        let toward_right = simulate_flight(&launch(0.0, 30.0, 120.0, 2_000.0, -1_400.0)).unwrap();
        assert!(
            toward_left.landing_spray_deg > 2.0,
            "{}",
            toward_left.landing_spray_deg
        );
        assert!(
            toward_right.landing_spray_deg < -2.0,
            "{}",
            toward_right.landing_spray_deg
        );
    }

    #[test]
    fn every_seeded_flight_ends_within_its_step_and_distance_limits() {
        for index in 0..1_000u64 {
            let mut rng = HitRng::for_pitch(index, index % 10 + 1);
            let speed = 40.0 + 130.0 * rng.uniform();
            let angle = -20.0 + 100.0 * rng.uniform();
            let spray = -80.0 + 160.0 * rng.uniform();
            let backspin = -1_500.0 + 5_000.0 * rng.uniform();
            let sidespin = -2_500.0 + 5_000.0 * rng.uniform();
            let launch = launch(spray, angle, speed, backspin, sidespin);
            let flight = simulate_flight(&launch).unwrap();
            assert!(
                flight.path.len() <= MAX_FLIGHT_STEPS as usize + 1,
                "{launch:?}: {} steps",
                flight.path.len()
            );
            assert!(flight.path.iter().all(|p| p.is_finite()));
            assert!(
                flight
                    .path
                    .iter()
                    .all(|p| p.xz().length() <= MAX_FLIGHT_FEET + 2.0)
            );
            assert!(flight.scored_distance.value() <= MAX_FLIGHT_FEET);
        }
    }

    #[test]
    fn a_ball_reaching_the_fence_below_its_top_stops_there() {
        // A liner 15 feet short of the wall, reaching it under 8 feet.
        let fence = fence_feet(Vec2::Y);
        let origin = Vec3::new(0.0, 4.0, fence - 15.0);
        let mut flight = BallFlight::new(origin, &launch(0.0, 12.0, 100.0, 0.0, 0.0)).unwrap();
        let mut path = vec![flight.position()];
        while flight.advance() {
            path.push(flight.position());
        }
        assert!(!flight.is_home_run());
        let landing = flight.landing().unwrap();
        assert!((landing.xz().length() - fence).abs() < 0.01);
        assert!((flight.scored_distance().value() - fence).abs() < 0.01);
        assert!(path.iter().all(|p| p.xz().length() <= fence + 0.01));
        assert_eq!(flight.position().y, 0.0);
        assert!(
            (flight.position().xz().length() - fence).abs() < 0.01,
            "it drops at the wall"
        );
    }

    // --- Spec 014 US2: a real fence (FR-010, FR-013; contracts/field-and-fence.md) ---

    /// The fence toward `degrees` from center.
    fn fence_at(degrees: f32) -> f32 {
        fence_feet(Vec2::from_angle(degrees.to_radians()).yx() * 7.0)
    }

    #[test]
    fn the_fence_is_330_ft_down_the_lines_and_400_in_center_with_no_corner() {
        for (degrees, feet) in [(0.0, 400.0), (22.5, 379.497), (45.0, 330.0)] {
            for side in [-1.0, 1.0] {
                let fence = fence_at(side * degrees);
                assert!((fence - feet).abs() < 0.01, "{side} {degrees}: {fence}");
            }
        }
        for degrees in [45.1, 60.0, 90.0, 135.0, 180.0] {
            assert_eq!(fence_at(degrees), 330.0, "{degrees}");
            assert_eq!(fence_at(-degrees), 330.0, "-{degrees}");
        }
        // Every tenth of a degree in fair territory: no step, and no sudden turn.
        let around: Vec<f32> = (-450..=450).map(|x| fence_at(x as f32 * 0.1)).collect();
        for three in around.windows(3) {
            assert!((three[1] - three[0]).abs() < 0.25, "a step: {three:?}");
            let turn = three[2] - 2.0 * three[1] + three[0];
            assert!(turn.abs() < 0.002, "a corner: {three:?}");
        }
    }

    #[test]
    fn a_ball_is_judged_by_the_fence_where_it_first_reaches_it() {
        for degrees in [0.0, 22.5, -22.5, 44.5, -44.5] {
            let toward = Vec2::from_angle(f32::to_radians(degrees)).yx();
            let from = toward * (fence_at(degrees) - 15.0);
            let flown = |height: f32| {
                let origin = Vec3::new(from.x, height, from.y);
                let liner = launch(degrees, 12.0, 100.0, 0.0, 0.0);
                let mut flight = BallFlight::new(origin, &liner).unwrap();
                let mut crossing = None;
                while !flight.is_complete() {
                    let before = flight.position();
                    flight.advance();
                    if crossing.is_none() && flight.landing().is_some() {
                        let landing = flight.landing().unwrap();
                        let (was, now) = (before.xz().length(), flight.position().xz().length());
                        let share = (landing.xz().length() - was) / (now - was).max(1e-3);
                        crossing = Some(before.y + (flight.position().y - before.y) * share);
                    }
                }
                (flight, crossing.unwrap())
            };
            // Its height over home does not change how far it drops on the way.
            let drop = flown(50.0).1 - 50.0;
            for (clears, height) in [(true, 8.05), (false, 7.95)] {
                let (flight, _) = flown(height - drop);
                let context = format!("{degrees} deg, {height} ft up at the fence");
                assert_eq!(flight.is_home_run(), clears, "{context}");
                assert!(flight.fair(), "{context}");
                let landing = flight.landing().unwrap().xz();
                let off = landing.length() - fence_at(degrees);
                assert!(off.abs() < 0.01, "{context}: judged {off} ft off");
                let rest = flight.position().xz().length();
                assert_eq!(rest > fence_at(degrees) + 1.0, clears, "{context}: {rest}");
            }
        }
    }

    #[test]
    fn a_home_run_hooking_foul_after_the_fence_stays_a_home_run() {
        // Fair at the fence, then the hook carries it beyond the left-field line.
        let flight = simulate_flight(&launch(37.5, 32.0, 170.0, 2_000.0, 3_000.0)).unwrap();
        assert!(flight.crossed_fence);
        assert!(
            flight.fair,
            "judged at the crossing: {}",
            flight.landing_spray_deg
        );
        let comes_down = flight
            .path
            .iter()
            .rev()
            .find(|p| p.y == 0.0)
            .copied()
            .unwrap();
        assert!(
            spray_deg_of(comes_down) > 45.0,
            "it lands foul: {}",
            spray_deg_of(comes_down)
        );
    }

    #[test]
    fn a_fair_ball_curving_foul_before_landing_is_foul() {
        let flight = simulate_flight(&launch(40.0, 35.0, 110.0, 2_000.0, 3_000.0)).unwrap();
        assert!(!flight.crossed_fence);
        assert!(!flight.fair, "{}", flight.landing_spray_deg);
    }

    #[test]
    fn the_paths_first_ground_contact_is_the_scored_landing() {
        for (spray, angle, speed, back, side) in [
            (0.0, 30.0, 120.0, 2_000.0, 0.0),
            (-30.0, 18.0, 130.0, 1_800.0, -900.0),
            (25.0, 60.0, 90.0, 3_000.0, 700.0),
            (5.0, 2.0, 120.0, -1_200.0, 100.0),
        ] {
            let flight = simulate_flight(&launch(spray, angle, speed, back, side)).unwrap();
            let first = flight.path.iter().find(|p| p.y == 0.0).copied().unwrap();
            assert!(!flight.crossed_fence);
            assert!(
                (first - flight.landing).length() < 1e-3,
                "{first} vs landing {}",
                flight.landing
            );
        }
    }

    // --- US2: grounders bounce, roll, and stop (FR-008, clarification 2) ---

    #[test]
    fn grounder_bounces_lose_height_and_speed_and_the_ball_comes_to_rest() {
        let flight = simulate_flight(&launch(-10.0, 6.0, 90.0, -1_200.0, 0.0)).unwrap();
        assert_eq!(HitType::from_launch_deg(6.0), HitType::Grounder);

        // Peaks between ground contacts fall from bounce to bounce.
        let mut peaks = Vec::new();
        let mut peak: f32 = 0.0;
        let mut airborne = false;
        for point in &flight.path[1..] {
            if point.y > 0.0 {
                airborne = true;
                peak = peak.max(point.y);
            } else if airborne {
                peaks.push(peak);
                peak = 0.0;
                airborne = false;
            }
        }
        assert!(peaks.len() >= 2, "it bounces: {peaks:?}");
        assert!(peaks.windows(2).all(|pair| pair[1] < pair[0]), "{peaks:?}");

        // Each bounce covers less ground than the last, and the roll only slows.
        let contacts: Vec<f32> = flight
            .path
            .iter()
            .filter(|p| p.y == 0.0)
            .map(|p| p.xz().length())
            .collect();
        let hops: Vec<f32> = contacts.windows(2).map(|pair| pair[1] - pair[0]).collect();
        assert!(hops.iter().all(|&hop| hop >= 0.0), "never rolls backward");
        let bounces = peaks.len();
        assert!(
            hops[..bounces].windows(2).all(|pair| pair[1] < pair[0]),
            "{hops:?}"
        );
        let roll_speeds: Vec<f32> = hops[bounces..]
            .iter()
            .map(|hop| hop / FIXED_STEP_SECONDS)
            .collect();
        assert!(roll_speeds.windows(2).all(|pair| pair[1] <= pair[0] + 1e-2));
        assert_eq!(flight.rest.y, 0.0);
        let last = flight.path[flight.path.len() - 2];
        assert!((flight.rest - last).length() < 0.5, "it has come to rest");
        assert!((flight.scored_distance.value() - flight.rest.xz().length()).abs() < 1e-3);
    }

    #[test]
    fn every_seeded_grounder_is_scored_within_the_grounder_limit() {
        let mut grounders = 0;
        for index in 0..500u64 {
            let mut rng = HitRng::for_pitch(index, 1);
            let angle = -20.0 + 29.9 * rng.uniform();
            let speed = 60.0 + 110.0 * rng.uniform();
            let spray = -45.0 + 90.0 * rng.uniform();
            let launch = launch(spray, angle, speed, -1_200.0, 1_400.0 * spray / 45.0);
            let flight = simulate_flight(&launch).unwrap();
            grounders += 1;
            assert!(
                flight.scored_distance.value() <= GROUNDER_MAX_FEET + 0.01,
                "{launch:?}: {}",
                flight.scored_distance.value()
            );
            assert!(flight.rest.xz().length() <= GROUNDER_MAX_FEET + 0.01);
        }
        assert_eq!(grounders, 500);
    }
}
