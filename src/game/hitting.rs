//! Hitting model: how a swing becomes a launched ball (spec 003).
//!
//! Turns the contact step, the optional timed load, and the round seed into a launch (spray
//! angle, exit speed, launch angle, spin) that `ball_flight` then flies. Pure functions of their
//! inputs: no Bevy systems, no rendering, and no wall-clock time; the app layer chooses the seed.
//!
//! Every tuning number lives here, named, so the seeded tests and the game read the same values.
//! Changing one is a tuning change, validated by the statistical tests in
//! `specs/003-hitting-model/contracts/hitting-model.md`. Units: degrees, feet, feet per second,
//! revolutions per minute, and 120 Hz fixed rule steps.

use std::ops::RangeInclusive;

use bevy::math::{Vec2, Vec3};

use super::ball_flight::{FENCE_CENTER_FEET, fence_feet};
use super::pitching::Location;
use super::{NormalizedDirection, ball_flight};

// --- Spray direction (research R2) ---

/// Spray angle in degrees at the window edges; positive is toward left field (pull side).
pub const SPRAY_RANGE_DEG: f32 = 46.0;
/// Spray standard deviation in degrees at perfect contact; doubles to 8° at the window edges.
pub const SPRAY_JITTER_DEG: f32 = 4.0;
/// Smallest spray angle for window-start contact, always beyond the left-field line (foul).
pub const FORCED_FOUL_SPRAY_MIN_DEG: f32 = 60.0;
/// Largest spray angle for window-start contact.
pub const FORCED_FOUL_SPRAY_MAX_DEG: f32 = 75.0;
/// Degrees a pitch at the strike zone's inner edge turns the hit toward left field, and one at the
/// outer edge toward right field (spec 008 research R4).
pub const LOCATION_SPRAY_DEG: f32 = 16.0;
/// Least and most share of its exit speed a ball loses off a pitch in a corner of the strike zone
/// (spec 008 research R5).
pub const CORNER_LOSS_MIN: f32 = 0.06;
pub const CORNER_LOSS_MAX: f32 = 0.42;
/// Degrees a pitch at the top of the strike zone raises the launch angle, and one at the bottom
/// lowers it (spec 008 research R5).
pub const HEIGHT_TILT_DEG: f32 = 3.0;

// --- Pitches outside the strike zone (spec 008 research R6) ---

/// Chance that a swing in time misses a pitch just outside the zone, what each half zone farther
/// out adds, and the most it gets to.
pub const CHASE_MISS_BASE: f32 = 0.45;
pub const CHASE_MISS_PER_OUT: f32 = 0.6;
pub const CHASE_MISS_MAX: f32 = 0.95;
/// Share of its exit speed a ball keeps off a pitch outside the zone, and its most in feet per
/// second: too slow to reach the fence at any angle.
pub const CHASE_SPEED: f32 = 0.6;
pub const CHASE_SPEED_MAX: f32 = 95.0;

// --- Exit speed (research R3, R6) ---

/// Unloaded exit speed in feet per second at contact quality 0.
pub const V_FLOOR: f32 = 70.0;
/// Unloaded exit speed in feet per second at contact quality 1.
pub const V_TOP: f32 = 140.0;
/// Full-load exit speed multiplier minus 1 (a full load multiplies speed by 1.18).
pub const LOAD_POWER_GAIN: f32 = 0.18;
/// Exponent on contact quality in the exit speed curve; above 1 favours clean contact.
pub const EXIT_SPEED_CURVE: f32 = 1.3;
/// Exit speed jitter, as a fraction either way (uniform).
pub const EXIT_SPEED_JITTER: f32 = 0.03;

// --- Launch angle (research R3, R6) ---

/// Unloaded mean launch angle in degrees above horizontal.
pub const LAUNCH_MEAN_DEG: f32 = 30.0;
/// Drop in mean launch angle, in degrees, at full load power.
pub const LOAD_LAUNCH_DROP_DEG: f32 = 6.0;
/// Launch angle standard deviation in degrees at perfect contact.
pub const LAUNCH_SD_BASE_DEG: f32 = 6.0;
/// Extra launch deviation in degrees at contact quality 0, unloaded swing.
pub const LAUNCH_SD_MISHIT_UNLOADED_DEG: f32 = 18.0;
/// Extra launch deviation in degrees at contact quality 0, loaded swing.
pub const LAUNCH_SD_MISHIT_LOADED_DEG: f32 = 24.0;

// --- Sweet spot (research R6) ---

/// Mean sweet-spot launch angle in degrees.
pub const SWEET_SPOT_LAUNCH_DEG: f32 = 24.0;
/// Sweet-spot launch angle standard deviation in degrees.
pub const SWEET_SPOT_LAUNCH_SD_DEG: f32 = 3.0;
/// Lowest sweet-spot launch angle in degrees after clamping.
pub const SWEET_SPOT_LAUNCH_MIN_DEG: f32 = 15.0;
/// Highest sweet-spot launch angle in degrees after clamping.
pub const SWEET_SPOT_LAUNCH_MAX_DEG: f32 = 32.0;
/// Lowest sweet-spot exit speed as a fraction of the loaded top speed.
pub const SWEET_SPOT_SPEED_MIN_FRACTION: f32 = 0.97;
/// Highest sweet-spot exit speed as a fraction of the loaded top speed.
pub const SWEET_SPOT_SPEED_MAX_FRACTION: f32 = 1.0;

// --- Perfect band and ideal power (research R14) ---

/// Contact within this many steps of the ideal step is in the perfect band.
pub const PERFECT_BAND_STEPS: i64 = 2;
/// Power just outside the perfect band (power is 1 inside it).
pub const IDEAL_INNER_POWER: f32 = 0.86;
/// Power at the ideal band's edges.
pub const IDEAL_EDGE_POWER: f32 = 0.78;
/// Mean unloaded perfect-band launch angle in degrees.
pub const PERFECT_LAUNCH_DEG: f32 = 28.0;
/// Unloaded perfect-band launch angle standard deviation in degrees.
pub const PERFECT_LAUNCH_SD_DEG: f32 = 2.5;
/// Lowest unloaded perfect-band launch angle in degrees after clamping.
pub const PERFECT_LAUNCH_MIN_DEG: f32 = 22.0;
/// Highest unloaded perfect-band launch angle in degrees after clamping.
pub const PERFECT_LAUNCH_MAX_DEG: f32 = 34.0;
/// Lowest unloaded perfect-band exit speed as a fraction of `V_TOP`.
pub const PERFECT_SPEED_MIN_FRACTION: f32 = 0.97;
/// Highest unloaded perfect-band exit speed as a fraction of `V_TOP`.
pub const PERFECT_SPEED_MAX_FRACTION: f32 = 1.0;

// --- Load parts, in fixed rule steps at 120 Hz (spec 007 research R1, R2) ---

/// When a held load changes part, in rule steps. Each mode has its own (spec 008 research R7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LoadParts {
    perfect_from: u64,
    over_from: u64,
}

impl LoadParts {
    /// # Panics
    /// Unless `0 < perfect_from < over_from`.
    pub const fn new(perfect_from: u64, over_from: u64) -> Self {
        assert!(0 < perfect_from && perfect_from < over_from);
        Self {
            perfect_from,
            over_from,
        }
    }

    /// Steps of holding the load before it is perfect; shorter holds are taps.
    pub const fn perfect_from(self) -> u64 {
        self.perfect_from
    }

    /// Steps of holding the load before it is an overswing.
    pub const fn over_from(self) -> u64 {
        self.over_from
    }
}

/// Share of the full load's power gain a tap adds (exit speed x1.045 instead of x1.18).
pub const TAP_POWER: f32 = 0.25;
/// Steps a tap widens the ideal band by on each side (±8 instead of ±6).
pub const TAP_EXTRA_IDEAL_STEPS: i64 = 2;

// --- The overswing and the crush (spec 007 research R3, R4) ---

/// Centre of an overswing's low side, in degrees: hard grounders and choppers.
pub const OVER_LOW_DEG: f32 = 4.0;
/// Centre of an overswing's high side, in degrees: high pop flies, the hardest carrying out.
pub const OVER_HIGH_DEG: f32 = 55.0;
/// How far, in degrees per unit of the normal draw, an overswing lands from its side's centre.
pub const OVER_SD_DEG: f32 = 6.0;
/// Extra spread, in degrees per unit of the normal draw, at contact power or quality 0.
pub const OVER_MISHIT_DEG: f32 = 10.0;
/// Chance that an overswing in the raw ideal band, not forced foul, crushes the ball.
pub const CRUSH_CHANCE: f32 = 0.125;
/// Lowest crush exit speed as a fraction of the loaded top speed.
pub const CRUSH_SPEED_MIN: f32 = 1.06;
/// Highest crush exit speed as a fraction of the loaded top speed.
pub const CRUSH_SPEED_MAX: f32 = 1.10;
/// Mean crush launch angle in degrees.
pub const CRUSH_LAUNCH_DEG: f32 = 27.0;
/// Crush launch angle standard deviation in degrees.
pub const CRUSH_LAUNCH_SD_DEG: f32 = 2.5;
/// Lowest crush launch angle in degrees after clamping.
pub const CRUSH_LAUNCH_MIN_DEG: f32 = 22.0;
/// Highest crush launch angle in degrees after clamping.
pub const CRUSH_LAUNCH_MAX_DEG: f32 = 32.0;

// --- Flight forces (research R5) ---

/// Air resistance per foot: acceleration is `-K_DRAG × |v| × v`.
pub const K_DRAG: f32 = 0.0014;
/// Spin (Magnus) force per 1,000 rpm: acceleration is `K_MAGNUS × (rpm / 1000) × (axis × v)`.
pub const K_MAGNUS: f32 = 0.03;
/// Spin decay time constant in seconds.
pub const SPIN_DECAY_SECONDS: f32 = 6.0;

// --- Launch spin (research R5) ---

/// Backspin in rpm at a launch angle just above 0°.
pub const BACKSPIN_BASE_RPM: f32 = 1_200.0;
/// Extra backspin in rpm per degree of launch angle.
pub const BACKSPIN_PER_DEG: f32 = 35.0;
/// Sidespin in rpm at a 45° spray angle, signed so the ball curves toward the nearer line.
pub const SIDESPIN_AT_LINE_RPM: f32 = 1_400.0;
/// Topspin in rpm (stored as negative backspin) for grounders, pushing them down sooner.
pub const GROUNDER_TOPSPIN_RPM: f32 = 1_200.0;
/// Backspin jitter, as a standard deviation fraction of the backspin.
pub const BACKSPIN_JITTER: f32 = 0.1;
/// Sidespin jitter standard deviation in rpm, so even balls up the middle can drift.
pub const SIDESPIN_JITTER_RPM: f32 = 200.0;

// --- Grounders (research R5, clarification 2) ---

/// Vertical speed kept on each bounce.
pub const GROUND_RESTITUTION: f32 = 0.4;
/// Horizontal speed kept on each bounce.
pub const GROUND_KEEP: f32 = 0.75;
/// Rolling deceleration in feet per second squared.
pub const ROLL_DECEL: f32 = 45.0;
/// A bounce slower than this, in feet per second upward, becomes a roll.
pub const MIN_BOUNCE_SPEED: f32 = 2.0;
/// Hard stop: no grounder is scored beyond this distance in feet.
pub const GROUNDER_MAX_FEET: f32 = 180.0;

// --- Field (unchanged from spec 001) ---

/// Fence height in feet; a ball crossing above it in fair territory is a home run.
pub const FENCE_HEIGHT_FEET: f32 = ball_flight::HOME_RUN_HEIGHT_FEET;

// --- Contact (data-model.md Contact) ---

/// Contact within this many steps of the ideal step is in the ideal band (spec 001 rule).
pub const IDEAL_BAND_STEPS: i64 = 6;

/// Where in the swing window the bat met the ball.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Contact {
    /// Steps from the ideal contact step: -15 at the window start, +15 at its end.
    pub offset: i64,
    /// 1 at the ideal step, falling linearly to 0 at the window edges; sets the spray jitter.
    pub quality: f32,
    /// 1 in the perfect band; from `IDEAL_INNER_POWER` just outside it, falling gently to
    /// `IDEAL_EDGE_POWER` at the ideal band's edges, then to 0 at the window edges. Sets exit
    /// speed and launch spread (research R14).
    pub power: f32,
    pub in_ideal_band: bool,
    pub in_perfect_band: bool,
    /// Contact at the window's first step, which always goes foul.
    pub forced_foul: bool,
}

impl Contact {
    /// Contact for a swing at `contact_step`, or `None` outside the window (a miss).
    /// `extra_ideal_steps` widens the ideal band and the power curve's ideal edge (a tap); the
    /// perfect band, quality, forced foul and offset ignore it.
    pub fn new(
        contact_step: u64,
        ideal_step: u64,
        window: &RangeInclusive<u64>,
        extra_ideal_steps: i64,
    ) -> Option<Self> {
        if !window.contains(&contact_step) {
            return None;
        }
        let offset = contact_step as i64 - ideal_step as i64;
        let half_window = (ideal_step.saturating_sub(*window.start()))
            .max(window.end().saturating_sub(ideal_step))
            .max(1) as f32;
        let steps = offset.unsigned_abs() as f32;
        let ideal_band = IDEAL_BAND_STEPS + extra_ideal_steps;
        let (perfect, ideal) = (PERFECT_BAND_STEPS as f32, ideal_band as f32);
        let power = if steps <= perfect {
            1.0
        } else if steps <= ideal {
            let across = (steps - perfect - 1.0) / (ideal - perfect - 1.0).max(1.0);
            IDEAL_INNER_POWER - (IDEAL_INNER_POWER - IDEAL_EDGE_POWER) * across
        } else {
            IDEAL_EDGE_POWER * (1.0 - (steps - ideal) / (half_window - ideal).max(1.0))
        };
        Some(Self {
            offset,
            quality: (1.0 - steps / half_window).clamp(0.0, 1.0),
            power: power.clamp(0.0, 1.0),
            in_ideal_band: offset.abs() <= ideal_band,
            in_perfect_band: offset.abs() <= PERFECT_BAND_STEPS,
            forced_foul: contact_step == *window.start(),
        })
    }
}

// --- Hit types and field zones (research R2, R3) ---

/// Launch angles below this, in degrees, are grounders.
pub const GROUNDER_BELOW_DEG: f32 = 10.0;
/// Launch angles from the grounder limit up to this, in degrees, are line drives.
pub const LINE_DRIVE_BELOW_DEG: f32 = 25.0;
/// Launch angles from the line-drive limit up to this, in degrees, are fly balls; above are pop-ups.
pub const FLY_BALL_UP_TO_DEG: f32 = 50.0;
/// Fair territory: a landing spray angle up to this, in degrees, either side of center.
pub const FOUL_LINE_DEG: f32 = 45.0;
/// Outer edge of the center zone, in degrees either side of straight away.
pub const CENTER_ZONE_DEG: f32 = 9.0;
/// Outer edge of the left-center and right-center zones, in degrees.
pub const GAP_ZONE_DEG: f32 = 27.0;
/// Angles this close to a line or zone edge count as on it (float rounding, not tuning).
pub const ANGLE_TOLERANCE_DEG: f32 = 0.01;

/// On the line is fair (FR-009).
pub fn is_fair_spray(spray_deg: f32) -> bool {
    spray_deg.is_finite() && spray_deg.abs() <= FOUL_LINE_DEG + ANGLE_TOLERANCE_DEG
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HitType {
    Grounder,
    LineDrive,
    FlyBall,
    PopUp,
}

impl HitType {
    pub fn from_launch_deg(launch_deg: f32) -> Self {
        if launch_deg < GROUNDER_BELOW_DEG {
            Self::Grounder
        } else if launch_deg < LINE_DRIVE_BELOW_DEG {
            Self::LineDrive
        } else if launch_deg <= FLY_BALL_UP_TO_DEG {
            Self::FlyBall
        } else {
            Self::PopUp
        }
    }
}

/// Fair-territory zone by landing spray angle; boundaries belong to the zone nearer center,
/// except the foul lines (±45°), which belong to the line zones.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FieldZone {
    LeftLine,
    LeftCenter,
    Center,
    RightCenter,
    RightLine,
}

impl FieldZone {
    /// The zone for a landing spray angle, or `None` in foul territory.
    pub fn from_spray_deg(spray_deg: f32) -> Option<Self> {
        let magnitude = spray_deg.abs();
        let left = spray_deg > 0.0;
        if !is_fair_spray(spray_deg) {
            None
        } else if magnitude <= CENTER_ZONE_DEG + ANGLE_TOLERANCE_DEG {
            Some(Self::Center)
        } else if magnitude <= GAP_ZONE_DEG + ANGLE_TOLERANCE_DEG {
            Some(if left {
                Self::LeftCenter
            } else {
                Self::RightCenter
            })
        } else {
            Some(if left {
                Self::LeftLine
            } else {
                Self::RightLine
            })
        }
    }
}

/// Spray angle in degrees of a point in the flight frame: 0 toward center field (+Z), positive
/// toward left field (+X).
pub fn spray_deg_of(point: Vec3) -> f32 {
    point.x.atan2(point.z).to_degrees()
}

/// How the load was timed, as shown to the player (spec 007 data-model.md `LoadTiming`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum LoadTiming {
    /// No load held at the swing. The name is kept: the spec 003 golden round's log hash
    /// includes it (research R6).
    #[default]
    None,
    /// A short load: a little power and forgiving timing.
    Tap,
    Perfect,
    /// Held too long: hard contact at a bad angle.
    Over,
    /// An overswing that crushed the ball.
    Crush,
}

// --- Load state at the swing (spec 007 data-model.md LoadState, research R1) ---

/// Which part of the load the swing went off in.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum LoadState {
    /// No load held, or the load went down on the swing's own step.
    #[default]
    None,
    /// Held under `LoadParts::perfect_from`: `fraction` of the way to perfect, above 0 and
    /// below 1. Only the pose and the meter use the fraction.
    Tap {
        fraction: f32,
    },
    Perfect,
    /// Held `LoadParts::over_from` or longer. Never fades.
    Over,
}

impl LoadState {
    /// The load state for a swing at rule step `swing_step` with the load control down since
    /// `load_started_step`. A load started after the swing counts as no load.
    pub fn at(swing_step: u64, load_started_step: Option<u64>, parts: LoadParts) -> Self {
        load_started_step
            .filter(|&started| started <= swing_step)
            .map_or(Self::None, |started| {
                Self::from_held(swing_step - started, parts)
            })
    }

    /// The load state after holding the control for `held` rule steps.
    pub fn from_held(held: u64, parts: LoadParts) -> Self {
        if held < 1 {
            Self::None
        } else if held < parts.perfect_from {
            Self::Tap {
                fraction: held as f32 / parts.perfect_from as f32,
            }
        } else if held < parts.over_from {
            Self::Perfect
        } else {
            Self::Over
        }
    }

    /// Share of the full load's exit speed gain: 0 unloaded, `TAP_POWER` for a tap, else 1.
    pub fn power(&self) -> f32 {
        match self {
            Self::None => 0.0,
            Self::Tap { .. } => TAP_POWER,
            Self::Perfect | Self::Over => 1.0,
        }
    }

    /// Steps the load widens the ideal band by: `TAP_EXTRA_IDEAL_STEPS` for a tap, else 0.
    pub fn extra_ideal_steps(&self) -> i64 {
        match self {
            Self::Tap { .. } => TAP_EXTRA_IDEAL_STEPS,
            _ => 0,
        }
    }

    /// The load timing shown to the player, before any crush.
    pub fn timing(&self) -> LoadTiming {
        match self {
            Self::None => LoadTiming::None,
            Self::Tap { .. } => LoadTiming::Tap,
            Self::Perfect => LoadTiming::Perfect,
            Self::Over => LoadTiming::Over,
        }
    }
}

/// A sweet spot is an ideal-band swing with a perfect load (FR-017, spec 007 FR-005).
pub fn is_sweet_spot(contact: &Contact, load: LoadState) -> bool {
    contact.in_ideal_band && !contact.forced_foul && load == LoadState::Perfect
}

// --- Launch (data-model.md Launch) ---

/// Lowest launch angle in degrees.
pub const LAUNCH_MIN_DEG: f32 = -20.0;
/// Highest launch angle in degrees.
pub const LAUNCH_MAX_DEG: f32 = 80.0;
/// Highest exit speed in feet per second.
pub const EXIT_SPEED_MAX: f32 = 185.0;

/// The ball as it leaves the bat.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Launch {
    spray_deg: f32,
    launch_deg: f32,
    exit_speed: f32,
    backspin_rpm: f32,
    sidespin_rpm: f32,
    sweet_spot: bool,
    /// An overswing that crushed the ball (spec 007); never true with `sweet_spot`.
    crush: bool,
}

impl Launch {
    /// No launch, for a miss.
    pub const NONE: Self = Self {
        spray_deg: 0.0,
        launch_deg: 0.0,
        exit_speed: 0.0,
        backspin_rpm: 0.0,
        sidespin_rpm: 0.0,
        sweet_spot: false,
        crush: false,
    };

    /// A launch with angles and speed clamped to their ranges; non-finite values become 0.
    pub fn new(
        spray_deg: f32,
        launch_deg: f32,
        exit_speed: f32,
        backspin_rpm: f32,
        sidespin_rpm: f32,
        sweet_spot: bool,
        crush: bool,
    ) -> Self {
        let finite = |value: f32| if value.is_finite() { value } else { 0.0 };
        Self {
            spray_deg: finite(spray_deg).clamp(-180.0, 180.0),
            launch_deg: finite(launch_deg).clamp(LAUNCH_MIN_DEG, LAUNCH_MAX_DEG),
            exit_speed: finite(exit_speed).clamp(0.0, EXIT_SPEED_MAX),
            backspin_rpm: finite(backspin_rpm),
            sidespin_rpm: finite(sidespin_rpm),
            sweet_spot,
            crush,
        }
    }

    /// The same launch across center field: spray and sidespin negated; the speed, launch angle,
    /// backspin, sweet spot and crush kept (spec 011 data-model.md `Launch.mirrored`).
    pub fn mirrored(self) -> Self {
        Self {
            spray_deg: -self.spray_deg,
            sidespin_rpm: -self.sidespin_rpm,
            ..self
        }
    }

    /// A spinless launch along `direction` (spec 001 launches).
    pub fn from_direction(exit_speed: f32, direction: NormalizedDirection) -> Self {
        let vector = direction.value();
        let launch_deg = vector.y.atan2(vector.x.hypot(vector.z)).to_degrees();
        Self::new(
            spray_deg_of(vector),
            launch_deg,
            exit_speed,
            0.0,
            0.0,
            false,
            false,
        )
    }

    /// Unit launch direction in the flight frame.
    pub fn direction(&self) -> NormalizedDirection {
        let (spray, launch) = (self.spray_deg.to_radians(), self.launch_deg.to_radians());
        NormalizedDirection::try_from_vec(Vec3::new(
            launch.cos() * spray.sin(),
            launch.sin(),
            launch.cos() * spray.cos(),
        ))
        .expect("a unit vector from two angles is non-zero")
    }

    /// Horizontal angle from center field in degrees; positive toward left field.
    pub fn spray_deg(&self) -> f32 {
        self.spray_deg
    }

    /// Vertical angle above horizontal in degrees.
    pub fn launch_deg(&self) -> f32 {
        self.launch_deg
    }

    /// Feet per second.
    pub fn exit_speed(&self) -> f32 {
        self.exit_speed
    }

    /// Negative values are topspin.
    pub fn backspin_rpm(&self) -> f32 {
        self.backspin_rpm
    }

    /// Positive curves toward left field.
    pub fn sidespin_rpm(&self) -> f32 {
        self.sidespin_rpm
    }

    pub fn sweet_spot(&self) -> bool {
        self.sweet_spot
    }

    pub fn crush(&self) -> bool {
        self.crush
    }
}

// --- Spray direction (research R2) ---

/// Launch spray angle in degrees for a contact: a straight line from the pull-side edge
/// (+`SPRAY_RANGE_DEG`, early) to the opposite edge (late), plus jitter that grows for poorer
/// contact. Window-start contact is pulled beyond the left-field line. Uses one draw.
pub fn spray_deg(contact: &Contact, rng: &mut HitRng) -> f32 {
    if contact.forced_foul {
        let span = FORCED_FOUL_SPRAY_MAX_DEG - FORCED_FOUL_SPRAY_MIN_DEG;
        return FORCED_FOUL_SPRAY_MIN_DEG + span * rng.uniform();
    }
    // 1 - quality is |offset| as a share of the half window, so this is -RANGE x offset / 15.
    let aim = -SPRAY_RANGE_DEG * contact.offset.signum() as f32 * (1.0 - contact.quality);
    let deviation = SPRAY_JITTER_DEG * (2.0 - contact.quality);
    aim + deviation * rng.normal()
}

/// Degrees the pitch's location turns the hit by: toward left field off an inner pitch, toward
/// right field off an outer one, and no further past the zone's edges. A forced foul stays as it is.
pub fn location_spray_deg(contact: &Contact, location: Location) -> f32 {
    if contact.forced_foul {
        0.0
    } else {
        LOCATION_SPRAY_DEG * location.u().clamp(-1.0, 1.0)
    }
}

/// Share of its exit speed a ball keeps off a pitch at `location`: all of it over the middle and at
/// Starter's spots, and less toward a corner, by `draw` (uniform), so corners are not all or nothing.
pub fn corner_speed(location: Location, draw: f32) -> f32 {
    let loss = CORNER_LOSS_MIN + (CORNER_LOSS_MAX - CORNER_LOSS_MIN) * draw;
    1.0 - location.corner() * loss
}

/// Whether a swing in time still misses the pitch, by its `roll` (uniform): never at a strike, and
/// more often the farther outside the zone the pitch is.
pub fn chase_misses(location: Location, roll: f32) -> bool {
    let chance = CHASE_MISS_BASE + CHASE_MISS_PER_OUT * location.outside();
    !location.is_strike() && roll < chance.min(CHASE_MISS_MAX)
}

/// Degrees the pitch's height adds to the launch angle: up off a high pitch and down off a low one.
pub fn height_tilt_deg(location: Location) -> f32 {
    HEIGHT_TILT_DEG * location.v().clamp(-1.0, 1.0)
}

// --- Exit speed, launch angle, and spin (research R3, R5) ---

/// Exit speed in feet per second for a contact: from `V_FLOOR` at power 0 to `V_TOP` at power 1
/// along a `power^EXIT_SPEED_CURVE` curve, with uniform jitter; the perfect band draws from the
/// top of the range instead. The load multiplies it by `1 + LOAD_POWER_GAIN x power`. A sweet
/// spot, and an overswing in the ideal band, draw from the top of the loaded range. Uses one
/// draw.
pub fn exit_speed(contact: &Contact, load: LoadState, rng: &mut HitRng) -> f32 {
    let draw = rng.uniform();
    let load_gain = 1.0 + LOAD_POWER_GAIN * load.power();
    let hard_overswing = load == LoadState::Over && contact.in_ideal_band;
    if is_sweet_spot(contact, load) || hard_overswing {
        let span = SWEET_SPOT_SPEED_MAX_FRACTION - SWEET_SPOT_SPEED_MIN_FRACTION;
        return V_TOP * load_gain * (SWEET_SPOT_SPEED_MIN_FRACTION + span * draw);
    }
    if contact.in_perfect_band {
        let span = PERFECT_SPEED_MAX_FRACTION - PERFECT_SPEED_MIN_FRACTION;
        return V_TOP * (PERFECT_SPEED_MIN_FRACTION + span * draw) * load_gain;
    }
    let base = V_FLOOR + (V_TOP - V_FLOOR) * contact.power.powf(EXIT_SPEED_CURVE);
    base * load_gain * (1.0 + EXIT_SPEED_JITTER * (2.0 * draw - 1.0))
}

/// Launch angle in degrees: a normal draw whose spread grows as power falls, so mishits go both
/// into the ground and under the ball. Unloaded swings centre on `LAUNCH_MEAN_DEG`, and the
/// perfect band draws a tight, home-run-friendly angle; a tap takes the same unloaded angle
/// (FR-004). A perfect load lowers the mean and widens the mishit spread, and a sweet spot draws
/// a tight liner-to-deep-fly angle. An overswing goes low or high by the sign of the draw, and
/// farther from its side's centre as the draw and the mishit grow (research R3). Clamped to the
/// launch range by `launch`. Uses one normal draw.
pub fn launch_deg(contact: &Contact, load: LoadState, rng: &mut HitRng) -> f32 {
    let z = rng.normal();
    if is_sweet_spot(contact, load) {
        return (SWEET_SPOT_LAUNCH_DEG + SWEET_SPOT_LAUNCH_SD_DEG * z)
            .clamp(SWEET_SPOT_LAUNCH_MIN_DEG, SWEET_SPOT_LAUNCH_MAX_DEG);
    }
    if contact.in_perfect_band && matches!(load, LoadState::None | LoadState::Tap { .. }) {
        return (PERFECT_LAUNCH_DEG + PERFECT_LAUNCH_SD_DEG * z)
            .clamp(PERFECT_LAUNCH_MIN_DEG, PERFECT_LAUNCH_MAX_DEG);
    }
    // Inside the ideal band the spread follows power, so ideal swings stay mostly liners and fly
    // balls; outside it follows quality, so mishits spread widely into grounders and pop-ups.
    let miss = if contact.in_ideal_band {
        1.0 - contact.power
    } else {
        1.0 - contact.quality
    };
    if load == LoadState::Over {
        let spread = (OVER_SD_DEG + OVER_MISHIT_DEG * miss) * z.abs();
        return if z < 0.0 {
            OVER_LOW_DEG - spread
        } else {
            OVER_HIGH_DEG + spread
        };
    }
    if load == LoadState::Perfect {
        let mean = LAUNCH_MEAN_DEG - LOAD_LAUNCH_DROP_DEG;
        mean + (LAUNCH_SD_BASE_DEG + LAUNCH_SD_MISHIT_LOADED_DEG * miss) * z
    } else {
        LAUNCH_MEAN_DEG + (LAUNCH_SD_BASE_DEG + LAUNCH_SD_MISHIT_UNLOADED_DEG * miss) * z
    }
}

/// Launch spin in rpm as `(backspin, sidespin)`: backspin grows with the launch angle (topspin
/// for grounders); sidespin follows the spray angle so pulled balls hook toward the left-field
/// line and opposite-field balls slice toward the right-field line. Uses two normal draws.
pub fn spin_rpm(launch_deg: f32, spray_deg: f32, rng: &mut HitRng) -> (f32, f32) {
    let backspin = if HitType::from_launch_deg(launch_deg) == HitType::Grounder {
        -GROUNDER_TOPSPIN_RPM
    } else {
        BACKSPIN_BASE_RPM + BACKSPIN_PER_DEG * launch_deg
    };
    let backspin = backspin * (1.0 + BACKSPIN_JITTER * rng.normal());
    let sidespin =
        SIDESPIN_AT_LINE_RPM * spray_deg / FOUL_LINE_DEG + SIDESPIN_JITTER_RPM * rng.normal();
    (backspin, sidespin)
}

// --- Hitting to match the fence (spec 014 research R3) ---

/// The fence every direction had when the hitting was tuned, in feet.
const TUNED_FENCE_FEET: f32 = 325.0;
/// Most of its speed a hit gains, toward center.
const FENCE_BOOST: f32 = 0.15;
/// Exit speeds, in feet per second, between which the gain grows from none to all of it.
const FENCE_BOOST_FROM: f32 = 100.0;
const FENCE_BOOST_FULL: f32 = 122.0;
/// A perfect load already reaches the deepest fence: between these exit speeds its gain falls to
/// `PERFECT_BOOST_LEAST` of it.
const PERFECT_BOOST_FALLS_FROM: f32 = 142.0;
const PERFECT_BOOST_FALLS_TO: f32 = 168.0;
const PERFECT_BOOST_LEAST: f32 = 0.4;
/// Launch angles, in degrees, over which the gain goes away: a pop-up cannot reach the fence, and
/// would only go higher.
const FENCE_BOOST_GONE_FROM_DEG: f32 = 58.0;
const FENCE_BOOST_GONE_BY_DEG: f32 = 68.0;

/// `exit_speed` with what a hit toward `spray_deg` at `launch_deg` needs to homer as often as it did at
/// `TUNED_FENCE_FEET`. Weak hits and pop-ups stay as they are, and a harder swing never comes out slower.
pub fn speed_for_the_fence(
    exit_speed: f32,
    spray_deg: f32,
    launch_deg: f32,
    load: LoadState,
) -> f32 {
    let smooth = |value: f32, from: f32, to: f32| {
        let share = ((value - from) / (to - from)).clamp(0.0, 1.0);
        share * share * (3.0 - 2.0 * share)
    };
    let (across, out) = spray_deg.to_radians().sin_cos();
    let deeper = (fence_feet(Vec2::new(across, out)) - TUNED_FENCE_FEET)
        / (FENCE_CENTER_FEET - TUNED_FENCE_FEET);
    let perfect = if load == LoadState::Perfect {
        let hard = smooth(exit_speed, PERFECT_BOOST_FALLS_FROM, PERFECT_BOOST_FALLS_TO);
        1.0 - (1.0 - PERFECT_BOOST_LEAST) * hard
    } else {
        1.0
    };
    let hit = smooth(exit_speed, FENCE_BOOST_FROM, FENCE_BOOST_FULL);
    let low = 1.0
        - smooth(
            launch_deg,
            FENCE_BOOST_GONE_FROM_DEG,
            FENCE_BOOST_GONE_BY_DEG,
        );
    exit_speed * (1.0 + FENCE_BOOST * deeper * hit * low * perfect)
}

// --- The crush (spec 007 research R4) ---

/// Whether an overswing crushes: in the raw ideal band, not forced foul, and its roll `roll`
/// (a uniform draw) under `CRUSH_CHANCE`.
pub fn is_crush(contact: &Contact, roll: f32) -> bool {
    contact.in_ideal_band && !contact.forced_foul && roll < CRUSH_CHANCE
}

/// A crush's exit speed: `CRUSH_SPEED_MIN` to `CRUSH_SPEED_MAX` of the loaded top speed. Uses one
/// draw.
pub fn crush_exit_speed(rng: &mut HitRng) -> f32 {
    let span = CRUSH_SPEED_MAX - CRUSH_SPEED_MIN;
    V_TOP * (1.0 + LOAD_POWER_GAIN) * (CRUSH_SPEED_MIN + span * rng.uniform())
}

/// A crush's launch angle: a home-run angle around `CRUSH_LAUNCH_DEG`. Uses one normal draw.
pub fn crush_launch_deg(rng: &mut HitRng) -> f32 {
    (CRUSH_LAUNCH_DEG + CRUSH_LAUNCH_SD_DEG * rng.normal())
        .clamp(CRUSH_LAUNCH_MIN_DEG, CRUSH_LAUNCH_MAX_DEG)
}

/// The launch for a contact, a load and where the pitch crossed (contracts/load-model.md `Flow`,
/// spec 008 contracts/pitch-model.md `Flow`). Draws in a fixed order so
/// a pitch's stream always gives the same launch: spray, speed, angle, spin. An overswing first
/// rolls for a crush, at any timing, so the other kinds keep today's draws (research R5). A
/// crush keeps the ordinary spray, so it can still go foul or be caught. What the location changes
/// takes one draw from its own stream, `spot_rng`. A pitch outside the zone is met weakly: never a
/// sweet spot, a crush or a home run (spec 008 FR-021).
pub fn launch(
    contact: &Contact,
    load: LoadState,
    location: Location,
    rng: &mut HitRng,
    spot_rng: &mut HitRng,
) -> Launch {
    let chase = !location.is_strike();
    let crush = load == LoadState::Over && is_crush(contact, rng.uniform()) && !chase;
    let spray = spray_deg(contact, rng) + location_spray_deg(contact, location);
    let (speed, angle) = if crush {
        let speed = crush_exit_speed(rng);
        (speed, crush_launch_deg(rng))
    } else {
        let speed = exit_speed(contact, load, rng);
        (speed, launch_deg(contact, load, rng))
    };
    let mut speed = speed * corner_speed(location, spot_rng.uniform());
    if chase {
        speed = (speed * CHASE_SPEED).min(CHASE_SPEED_MAX);
    }
    let angle = (angle + height_tilt_deg(location)).clamp(LAUNCH_MIN_DEG, LAUNCH_MAX_DEG);
    let speed = speed_for_the_fence(speed, spray, angle, load);
    let (backspin, sidespin) = spin_rpm(angle, spray, rng);
    let sweet_spot = is_sweet_spot(contact, load) && !chase;
    Launch::new(spray, angle, speed, backspin, sidespin, sweet_spot, crush)
}

// --- Controlled randomness (research R4) ---

/// SplitMix64 increment (the 64-bit golden ratio).
const SPLITMIX_GAMMA: u64 = 0x9E37_79B9_7F4A_7C15;

/// SplitMix64 output mix: a bijection on `u64` that spreads every input bit across the output.
pub fn mix64(value: u64) -> u64 {
    let mut z = value;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Seeded random stream for one pitch. Each pitch derives its own stream from the round seed and
/// its pitch number, so a pitch's draws never depend on how many draws earlier pitches made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HitRng {
    state: u64,
}

impl HitRng {
    pub fn for_pitch(seed: u64, pitch_number: u64) -> Self {
        // Mixing the pitch number first keeps neighbouring pitches' streams far apart.
        let pitch_key = mix64(pitch_number.wrapping_add(1).wrapping_mul(SPLITMIX_GAMMA));
        Self {
            state: mix64(seed ^ pitch_key),
        }
    }

    /// Next raw 64-bit draw.
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(SPLITMIX_GAMMA);
        mix64(self.state)
    }

    /// Uniform draw in [0, 1).
    pub fn uniform(&mut self) -> f32 {
        // The top 24 bits fill an f32 mantissa exactly, so the result never rounds up to 1.
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }

    /// Standard normal draw (mean 0, deviation 1), by Box-Muller on two uniform draws.
    pub fn normal(&mut self) -> f32 {
        let u1 = 1.0 - f64::from(self.uniform()); // (0, 1], so the logarithm is finite
        let u2 = f64::from(self.uniform());
        ((-2.0 * u1.ln()).sqrt() * (std::f64::consts::TAU * u2).cos()) as f32
    }
}

#[cfg(test)]
mod tests {
    use bevy::math::Vec3;

    use super::{Contact, FieldZone, HitRng, HitType, Launch, spray_deg_of};
    use crate::game::NormalizedDirection;

    fn draws(seed: u64, pitch_number: u64, count: usize) -> Vec<u64> {
        let mut rng = HitRng::for_pitch(seed, pitch_number);
        (0..count).map(|_| rng.next_u64()).collect()
    }

    #[test]
    fn same_seed_and_pitch_give_the_same_draws() {
        assert_eq!(draws(42, 3, 64), draws(42, 3, 64));
        let (mut a, mut b) = (HitRng::for_pitch(7, 1), HitRng::for_pitch(7, 1));
        for _ in 0..64 {
            assert_eq!(a.uniform().to_bits(), b.uniform().to_bits());
            assert_eq!(a.normal().to_bits(), b.normal().to_bits());
        }
    }

    #[test]
    fn different_pitches_and_seeds_give_independent_streams() {
        let mut firsts: Vec<u64> = (1..=200).map(|pitch| draws(42, pitch, 1)[0]).collect();
        firsts.sort_unstable();
        firsts.dedup();
        assert_eq!(firsts.len(), 200, "every pitch starts its own stream");
        assert_ne!(draws(1, 1, 8), draws(2, 1, 8));

        // Paired uniforms from neighbouring pitches are uncorrelated.
        let samples = 10_000;
        let (mut a, mut b) = (HitRng::for_pitch(9, 1), HitRng::for_pitch(9, 2));
        let pairs: Vec<(f64, f64)> = (0..samples)
            .map(|_| (f64::from(a.uniform()), f64::from(b.uniform())))
            .collect();
        let mean_a = pairs.iter().map(|p| p.0).sum::<f64>() / samples as f64;
        let mean_b = pairs.iter().map(|p| p.1).sum::<f64>() / samples as f64;
        let covariance = pairs
            .iter()
            .map(|(x, y)| (x - mean_a) * (y - mean_b))
            .sum::<f64>()
            / samples as f64;
        // A uniform's variance is 1/12, so this is the correlation coefficient.
        assert!(
            (covariance * 12.0).abs() < 0.05,
            "correlation {}",
            covariance * 12.0
        );
    }

    #[test]
    fn uniform_draws_stay_in_the_unit_interval() {
        let mut rng = HitRng::for_pitch(123, 4);
        let values: Vec<f32> = (0..10_000).map(|_| rng.uniform()).collect();
        assert!(values.iter().all(|v| (0.0..1.0).contains(v)));
        let mean = values.iter().sum::<f32>() / values.len() as f32;
        assert!((mean - 0.5).abs() < 0.02, "mean {mean}");
    }

    #[test]
    fn normal_draws_have_unit_spread_around_zero() {
        let mut rng = HitRng::for_pitch(2026, 10);
        let values: Vec<f64> = (0..10_000).map(|_| f64::from(rng.normal())).collect();
        assert!(values.iter().all(|v| v.is_finite()));
        let mean = values.iter().sum::<f64>() / values.len() as f64;
        let variance = values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / values.len() as f64;
        assert!(mean.abs() < 0.05, "mean {mean}");
        assert!(
            (variance.sqrt() - 1.0).abs() < 0.05,
            "deviation {}",
            variance.sqrt()
        );
    }

    const IDEAL: u64 = 72;
    const WINDOW: std::ops::RangeInclusive<u64> = 57..=87;

    fn contact(step: u64) -> Contact {
        Contact::new(step, IDEAL, &WINDOW, 0).expect("inside the window")
    }

    #[test]
    fn contact_at_the_window_start_is_a_forced_foul_at_quality_zero() {
        let start = contact(57);
        assert_eq!(start.offset, -15);
        assert_eq!(start.quality, 0.0);
        assert!(start.forced_foul);
        assert!(!start.in_ideal_band);
        assert!(!contact(58).forced_foul);
    }

    #[test]
    fn contact_at_the_ideal_step_is_perfect() {
        let ideal = contact(72);
        assert_eq!(ideal.offset, 0);
        assert_eq!(ideal.quality, 1.0);
        assert!(ideal.in_ideal_band);
        assert!(!ideal.forced_foul);
    }

    #[test]
    fn contact_at_the_window_end_is_quality_zero_but_not_forced_foul() {
        let end = contact(87);
        assert_eq!(end.offset, 15);
        assert_eq!(end.quality, 0.0);
        assert!(!end.forced_foul);
        assert!(!end.in_ideal_band);
    }

    #[test]
    fn contact_quality_falls_linearly_and_the_ideal_band_is_six_steps() {
        assert!((contact(67).quality - 2.0 / 3.0).abs() < 1e-6);
        assert!((contact(77).quality - 2.0 / 3.0).abs() < 1e-6);
        assert!(contact(66).in_ideal_band && contact(78).in_ideal_band);
        assert!(!contact(65).in_ideal_band && !contact(79).in_ideal_band);
    }

    #[test]
    fn contact_outside_the_window_is_none() {
        assert_eq!(Contact::new(56, IDEAL, &WINDOW, 0), None);
        assert_eq!(Contact::new(88, IDEAL, &WINDOW, 0), None);
    }

    #[test]
    fn hit_type_follows_the_launch_angle_thresholds() {
        assert_eq!(HitType::from_launch_deg(-5.0), HitType::Grounder);
        assert_eq!(HitType::from_launch_deg(9.9), HitType::Grounder);
        assert_eq!(HitType::from_launch_deg(10.0), HitType::LineDrive);
        assert_eq!(HitType::from_launch_deg(25.0), HitType::FlyBall);
        assert_eq!(HitType::from_launch_deg(50.0), HitType::FlyBall);
        assert_eq!(HitType::from_launch_deg(50.1), HitType::PopUp);
    }

    #[test]
    fn field_zones_split_fair_territory_by_landing_spray() {
        assert_eq!(FieldZone::from_spray_deg(45.0), Some(FieldZone::LeftLine));
        assert_eq!(FieldZone::from_spray_deg(27.0), Some(FieldZone::LeftCenter));
        assert_eq!(FieldZone::from_spray_deg(9.0), Some(FieldZone::Center));
        assert_eq!(FieldZone::from_spray_deg(-9.0), Some(FieldZone::Center));
        assert_eq!(
            FieldZone::from_spray_deg(-27.0),
            Some(FieldZone::RightCenter)
        );
        assert_eq!(FieldZone::from_spray_deg(-45.0), Some(FieldZone::RightLine));
        assert_eq!(FieldZone::from_spray_deg(45.1), None);
        assert_eq!(FieldZone::from_spray_deg(-60.0), None);
    }

    #[test]
    fn launch_angles_round_trip_through_the_direction() {
        let launch = Launch::new(30.0, 20.0, 120.0, 0.0, 0.0, false, false);
        let direction = launch.direction().value();
        assert!(
            direction.x > 0.0,
            "positive spray is toward left field (+X)"
        );
        assert!((spray_deg_of(direction) - 30.0).abs() < 1e-3);
        let back = Launch::from_direction(120.0, launch.direction());
        assert!((back.launch_deg() - 20.0).abs() < 1e-3);
        assert!((back.spray_deg() - 30.0).abs() < 1e-3);

        let straight = NormalizedDirection::try_from_vec(Vec3::Z).unwrap();
        assert_eq!(Launch::from_direction(100.0, straight).spray_deg(), 0.0);
    }

    #[test]
    fn launch_clamps_its_ranges() {
        let launch = Launch::new(0.0, 95.0, 500.0, 0.0, 0.0, false, false);
        assert_eq!(launch.launch_deg(), 80.0);
        assert_eq!(launch.exit_speed(), super::EXIT_SPEED_MAX);
        assert_eq!(
            Launch::new(0.0, -40.0, f32::NAN, 0.0, 0.0, false, false).launch_deg(),
            -20.0
        );
        assert_eq!(
            Launch::new(0.0, 0.0, f32::NAN, 0.0, 0.0, false, false).exit_speed(),
            0.0
        );
    }

    // --- US1: spray direction from timing (SC-001, FR-001 to FR-003) ---

    use super::spray_deg_of as landing_spray;
    use crate::game::swing::{SwingResult, TimingClass};

    fn swing(pitch_number: u64, contact_step: u64, seed: u64) -> SwingResult {
        SwingResult::resolve(pitch_number, contact_step, IDEAL, WINDOW, seed)
    }

    #[test]
    fn mean_landing_spray_falls_steadily_from_early_to_late() {
        let means: Vec<f32> = WINDOW
            .map(|step| {
                let total: f32 = (0..20)
                    .map(|seed| landing_spray(swing(1, step, seed).landing().expect("contact")))
                    .sum();
                total / 20.0
            })
            .collect();
        for (offset, pair) in (-15..).zip(means.windows(2)) {
            assert!(
                pair[1] < pair[0],
                "offset {offset} -> {}: mean spray {} then {}",
                offset + 1,
                pair[0],
                pair[1]
            );
        }
        assert!(
            means[1] > 27.0,
            "early contact pulls toward the left-field line"
        );
        assert!(means[15].abs() < 9.0, "ideal contact goes up the middle");
        assert!(
            means[30] < -27.0,
            "late contact goes toward the right-field line"
        );
    }

    #[test]
    fn evenly_timed_swings_reach_every_zone() {
        let mut counts = std::collections::HashMap::new();
        let mut fair = 0;
        for i in 0..100u64 {
            let step = WINDOW.start() + (i * 30 + 49) / 99;
            let result = swing(i % 10 + 1, step, 1_000 + i);
            if let Some(zone) = result.zone() {
                fair += 1;
                *counts.entry(zone).or_insert(0) += 1;
            }
        }
        for zone in [
            FieldZone::LeftLine,
            FieldZone::LeftCenter,
            FieldZone::Center,
            FieldZone::RightCenter,
            FieldZone::RightLine,
        ] {
            let count = counts.get(&zone).copied().unwrap_or(0);
            assert!(
                count * 10 >= fair,
                "{zone:?}: {count} of {fair} fair hits, fewer than 10%"
            );
        }
    }

    // --- Spec 008 T016: the location turns the hit (FR-008, FR-009) ---

    use crate::game::hitting::LoadParts;
    use crate::game::pitch::Pitch;
    use crate::game::pitching::{Difficulty, Location, PitchPlan, PitchType, spot_rng};

    const STARTER: LoadParts = Difficulty::Starter.load_parts();

    /// A Starter fastball at middle height, `u` across the zone.
    fn fastball(u: f32) -> Pitch {
        let plan = PitchPlan {
            kind: PitchType::FourSeam,
            location: Location::new(u, 0.0).expect("finite"),
        };
        Pitch::new(1, Difficulty::Starter, plan)
    }

    /// 10,000 swings at `fastball(u)`, at offsets from its ideal step spread evenly over `offsets`.
    fn swings_at(
        u: f32,
        load: LoadState,
        offsets: std::ops::RangeInclusive<i64>,
    ) -> Vec<SwingResult> {
        swings_at_pitch(&fastball(u), load, offsets)
    }

    /// 10,000 swings at `pitch`, at offsets from its ideal step spread evenly over `offsets`.
    fn swings_at_pitch(
        pitch: &Pitch,
        load: LoadState,
        offsets: std::ops::RangeInclusive<i64>,
    ) -> Vec<SwingResult> {
        let offsets: Vec<i64> = offsets.collect();
        (0..10_000_u64)
            .map(|seed| {
                let offset = offsets[seed as usize % offsets.len()];
                let step = pitch.ideal_contact_step().saturating_add_signed(offset);
                SwingResult::resolve_pitch(seed % 10 + 1, step, load, pitch, 700_000 + seed)
            })
            .collect()
    }

    /// Share of the fair hits that land left of straightaway center.
    fn left_share(results: &[SwingResult]) -> f32 {
        let fair: Vec<_> = results.iter().filter(|result| result.fair()).collect();
        let left = fair
            .iter()
            .filter(|result| landing_spray(result.landing().expect("a hit lands")) > 0.0)
            .count();
        left as f32 / fair.len() as f32
    }

    /// Share of all the swings that are home runs to left field: left center or the left line.
    fn left_homer_share(results: &[SwingResult]) -> f32 {
        let homers = results
            .iter()
            .filter(|result| {
                result.is_home_run()
                    && matches!(
                        result.zone(),
                        Some(FieldZone::LeftCenter | FieldZone::LeftLine)
                    )
            })
            .count();
        homers as f32 / results.len() as f32
    }

    #[test]
    fn on_time_hits_go_left_off_inner_pitches_and_right_off_outer_ones() {
        for load in [
            LoadState::None,
            LoadState::from_held(20, STARTER),
            LoadState::Perfect,
        ] {
            for u in [0.5, 1.0] {
                let inner = left_share(&swings_at(u, load, 0..=0));
                assert!(inner >= 0.9, "{load:?}, u {u}: {inner} left");
                let outer = left_share(&swings_at(-u, load, 0..=0));
                assert!(outer <= 0.1, "{load:?}, u -{u}: {outer} left");
            }
            let middle = left_share(&swings_at(0.0, load, 0..=0));
            assert!((0.45..=0.55).contains(&middle), "{load:?}: {middle} left");
        }
    }

    #[test]
    fn the_direction_changes_smoothly_with_the_location() {
        let spray = |u: f32| {
            let results = swings_at(u, LoadState::None, 0..=0);
            let total: f32 = results
                .iter()
                .map(|result| result.launch().spray_deg())
                .sum();
            total / results.len() as f32
        };
        let mean: Vec<f32> = (-4..=4)
            .map(|quarter| spray(quarter as f32 / 4.0))
            .collect();
        for pair in mean.windows(2) {
            let turn = pair[1] - pair[0];
            assert!(
                (turn - 4.0).abs() < 0.2,
                "4 degrees a quarter zone: {mean:?}"
            );
        }
        assert!(mean[4].abs() < 0.2, "the middle goes to center: {mean:?}");
    }

    #[test]
    fn pulling_a_home_run_is_easiest_inside_and_harder_the_further_out() {
        let pulled = |u| swings_at(u, LoadState::Perfect, -6..=6);
        let (inner, middle, slightly_outer, outer) =
            (pulled(0.5), pulled(0.0), pulled(-0.25), pulled(-0.5));
        let shares = [&inner, &middle, &slightly_outer, &outer].map(|r| left_homer_share(r));
        for pair in shares.windows(2) {
            assert!(pair[0] > pair[1], "inner to outer: {shares:?}");
        }
        let left_center = slightly_outer
            .iter()
            .filter(|r| r.is_home_run() && r.zone() == Some(FieldZone::LeftCenter))
            .count();
        assert!(
            left_center >= 500,
            "a slightly outer pitch still goes out to left center: {left_center} of 10,000"
        );
    }

    #[test]
    fn the_location_never_turns_a_forced_foul() {
        for u in [-1.0, -0.5, 0.0, 0.5, 1.0] {
            let pitch = fastball(u);
            let start = *pitch.valid_window().start();
            for seed in 0..200 {
                let result = SwingResult::resolve_pitch(1, start, LoadState::None, &pitch, seed);
                let middle = swing(1, *WINDOW.start(), seed);
                assert_eq!(
                    result.launch().spray_deg(),
                    middle.launch().spray_deg(),
                    "u {u}, seed {seed}"
                );
                if u.abs() <= 0.5 {
                    assert_eq!(result, middle, "u {u}, seed {seed}: nothing else either");
                }
            }
        }
    }

    #[test]
    fn the_middle_pitch_resolves_exactly_as_before() {
        let pitch = fastball(0.0);
        for seed in 0..50 {
            for step in IDEAL - 22..=IDEAL + 23 {
                for held in [0, 20, 60, 100] {
                    let load = LoadState::from_held(held, STARTER);
                    // As early or late at this pitch, whatever its time.
                    let at = pitch.ideal_contact_step() + step - IDEAL;
                    assert_eq!(
                        SwingResult::resolve_pitch(3, at, load, &pitch, seed),
                        loaded_swing(3, step, load, seed),
                        "seed {seed}, step {step}, held {held}"
                    );
                }
            }
        }
    }

    // --- Spec 008 T035: corners, height and the load in Medium ---

    /// 10,000 swings at a Medium fastball crossing at (`u`, `v`), at offsets from its ideal step
    /// spread evenly over `offsets`.
    fn swings_at_spot(
        (u, v): (f32, f32),
        load: LoadState,
        offsets: std::ops::RangeInclusive<i64>,
    ) -> Vec<SwingResult> {
        let plan = PitchPlan {
            kind: PitchType::FourSeam,
            location: Location::new(u, v).expect("finite"),
        };
        swings_at_pitch(&Pitch::new(1, Difficulty::Medium, plan), load, offsets)
    }

    fn homer_share(results: &[SwingResult]) -> f32 {
        share(results, SwingResult::is_home_run)
    }

    #[test]
    fn corners_cost_home_runs_and_the_inner_and_outer_middle_do_not() {
        let homers = |spot| homer_share(&swings_at_spot(spot, LoadState::Perfect, 0..=0));
        let middle = homers((0.0, 0.0));
        assert!(middle > 0.9, "{middle}");
        for spot in [(0.5, 0.0), (-0.5, 0.0)] {
            let rate = homers(spot);
            assert!(rate >= 0.8 * middle, "{spot:?}: {rate} of {middle}");
        }
        for spot in [(0.9, 0.9), (-0.9, 0.9), (0.9, -0.9), (-0.9, -0.9)] {
            let rate = homers(spot);
            assert!(rate > 0.0 && rate <= 0.5 * middle, "{spot:?}: {rate}");
        }
    }

    #[test]
    fn low_pitches_are_hit_lower_and_high_ones_higher() {
        for load in [LoadState::None, tap(), LoadState::Perfect] {
            let low = swings_at_spot((0.0, -0.9), load, -6..=6);
            let high = swings_at_spot((0.0, 0.9), load, -6..=6);
            let on_the_ground = |results: &[SwingResult]| {
                share(results, |result| {
                    matches!(
                        result.hit_type(),
                        Some(HitType::Grounder | HitType::LineDrive)
                    )
                })
            };
            let (low_down, high_down) = (on_the_ground(&low), on_the_ground(&high));
            assert!(
                low_down >= 1.2 * high_down,
                "{load:?}: {low_down} low, {high_down} high"
            );
            let (low_up, high_up) = (1.0 - low_down, 1.0 - high_down);
            assert!(
                high_up >= 1.2 * low_up,
                "{load:?}: {high_up} high, {low_up} low"
            );
            assert!(homer_share(&low) > 0.0, "{load:?}: no homer off a low one");
            assert!(homer_share(&high) > 0.0, "{load:?}: none off a high one");
        }
    }

    /// Every strike `difficulty` can throw, on a grid of the zone.
    fn strikes_in(difficulty: Difficulty) -> impl Iterator<Item = Pitch> {
        PitchType::ALL.into_iter().flat_map(move |kind| {
            (-4..=4).flat_map(move |u| {
                (-4..=4).map(move |v| {
                    let location = Location::new(u as f32 / 4.0, v as f32 / 4.0).expect("finite");
                    Pitch::new(1, difficulty, PitchPlan { kind, location })
                })
            })
        })
    }

    #[test]
    fn a_load_started_near_the_release_is_perfect_for_every_medium_and_hard_pitch() {
        let release = 1_000;
        for difficulty in [Difficulty::Medium, Difficulty::Hard] {
            for pitch in strikes_in(difficulty) {
                let swing = release + pitch.ideal_contact_step();
                for start in release - 12..=release + 12 {
                    assert_eq!(
                        LoadState::at(swing, Some(start), difficulty.load_parts()),
                        LoadState::Perfect,
                        "{difficulty:?} {:?}, started at {}",
                        pitch.plan(),
                        start as i64 - release as i64
                    );
                }
            }
        }
    }

    // --- Spec 008 T056: swings at pitches outside the zone (FR-021) ---

    /// 10,000 swings with each load at a Hard fastball `out` past the zone's edge on each side it
    /// can miss on, over the part of the window every one of them has.
    fn chases(out: f32) -> Vec<SwingResult> {
        let past = 1.0 + out;
        [(-past, 0.4), (past, -0.4), (0.4, past), (-0.4, -past)]
            .into_iter()
            .flat_map(|(u, v)| {
                let plan = PitchPlan {
                    kind: PitchType::FourSeam,
                    location: Location::new(u, v).expect("finite"),
                };
                let pitch = Pitch::new(1, Difficulty::Hard, plan);
                kinds()
                    .into_iter()
                    .flat_map(move |load| swings_at_pitch(&pitch, load, -15..=7))
            })
            .collect()
    }

    #[test]
    fn a_chase_is_a_miss_or_weak_contact_and_misses_more_the_farther_outside() {
        let missed = [0.3, 0.5, 0.7].map(|out| {
            let results = chases(out);
            for result in &results {
                let context = format!("{out} outside: {result:?}");
                assert!(!result.is_home_run(), "{context}");
                assert!(!result.sweet_spot() && !crushed(result), "{context}");
                assert!(exit_speed_of(result) <= 95.0, "{context}");
                assert!(distance(result) < 300.0, "{context}");
            }
            share(&results, |result| {
                result.timing_class() == TimingClass::Miss
            })
        });
        for (share, expected) in missed.into_iter().zip([0.63, 0.75, 0.87]) {
            assert!((share - expected).abs() < 0.02, "{missed:?}");
        }
    }

    #[test]
    fn a_strike_is_never_missed_inside_the_window() {
        for pitch in strikes_in(Difficulty::Hard) {
            for step in pitch.valid_window() {
                let load = LoadState::Perfect;
                let result = SwingResult::resolve_pitch(1, step, load, &pitch, step);
                assert_ne!(result.timing_class(), TimingClass::Miss, "{pitch:?}");
            }
        }
    }

    #[test]
    fn an_overswing_can_still_crush_the_fastball_in_every_mode() {
        use crate::presentation::figures::{RELEASE_STEP, WINDUP_START_STEP};
        let windup = RELEASE_STEP - WINDUP_START_STEP;
        for difficulty in Difficulty::ALL {
            for u in [-1.0, 0.0, 1.0] {
                let location = Location::new(u, 0.0).expect("finite");
                let plan = PitchPlan {
                    kind: PitchType::FourSeam,
                    location,
                };
                let pitch = Pitch::new(1, difficulty, plan);
                // Started partway into the windup, not at its very first step.
                let held = pitch.ideal_contact_step() + windup / 2;
                let load = LoadState::from_held(held, difficulty.load_parts());
                assert_eq!(load, LoadState::Over, "{difficulty:?}, u {u}");
                let crushes = swings_at_pitch(&pitch, load, 0..=0)
                    .iter()
                    .filter(|result| result.launch().crush())
                    .count();
                assert!(crushes > 500, "{difficulty:?}, u {u}: {crushes}");
            }
        }
    }

    #[test]
    fn window_start_contact_is_always_foul() {
        for seed in 0..50 {
            let result = swing(seed % 10 + 1, *WINDOW.start(), seed);
            assert_eq!(result.timing_class(), TimingClass::Foul);
            assert!(!result.fair(), "seed {seed}");
            assert_eq!(result.zone(), None);
            assert_eq!(result.points(), 0);
            assert!(!result.is_home_run());
            let spray = landing_spray(result.landing().expect("contact"));
            assert!(
                spray > 45.0,
                "seed {seed}: pulled foul past the left line, got {spray}"
            );
        }
    }

    // --- US2: hit types, timing, and curve (SC-002, SC-004, SC-008) ---

    use crate::game::ball_flight::simulate_flight;

    /// The contact step of swing `index` of `count` spread evenly across the window.
    fn evenly_timed(index: u64, count: u64) -> u64 {
        WINDOW.start() + (index * 30 + (count - 1) / 2) / (count - 1)
    }

    /// A contact step drawn uniformly across the window.
    fn random_step(rng: &mut HitRng) -> u64 {
        WINDOW.start() + (rng.uniform() * 31.0) as u64
    }

    #[test]
    fn every_hit_type_and_some_fouls_occur_over_evenly_timed_swings() {
        let mut types = std::collections::HashMap::new();
        let mut fouls = 0;
        for i in 0..200u64 {
            let result = swing(i % 10 + 1, evenly_timed(i, 200), 5_000 + i);
            *types
                .entry(result.hit_type().expect("contact"))
                .or_insert(0) += 1;
            fouls += u32::from(!result.fair());
        }
        for hit_type in [
            HitType::Grounder,
            HitType::LineDrive,
            HitType::FlyBall,
            HitType::PopUp,
        ] {
            let count = types.get(&hit_type).copied().unwrap_or(0);
            assert!(count >= 16, "{hit_type:?}: {count} of 200, under 8%");
        }
        assert!(fouls >= 10, "{fouls} fouls of 200, under 5%");
    }

    #[test]
    fn timing_matters_ideal_band_swings_score_more_and_stay_fair() {
        let mut sampler = HitRng::for_pitch(404, 0);
        let (mut ideal_points, mut ideal_count, mut ideal_fair) = (0u32, 0u32, 0u32);
        let (mut outer_points, mut outer_count) = (0u32, 0u32);
        for i in 0..400u64 {
            let step = random_step(&mut sampler);
            let result = swing(i % 10 + 1, step, 40_000 + i);
            let offset = result.contact_offset().abs();
            if offset <= 6 {
                ideal_points += result.points();
                ideal_count += 1;
                ideal_fair += u32::from(result.fair());
            } else if offset * 4 > 15 * 3 {
                outer_points += result.points();
                outer_count += 1;
            }
            if result.fair() {
                assert_eq!(
                    result.points(),
                    crate::game::scoring::calculate_points(result.distance(), result.is_home_run())
                );
            } else {
                assert_eq!(result.points(), 0);
            }
        }
        let ideal_mean = ideal_points as f32 / ideal_count as f32;
        let outer_mean = outer_points as f32 / outer_count as f32;
        assert!(
            ideal_mean >= 2.0 * outer_mean,
            "ideal mean {ideal_mean} vs outer-quarter mean {outer_mean}"
        );
        assert!(
            ideal_fair * 10 >= ideal_count * 9,
            "{ideal_fair} of {ideal_count} ideal-band swings fair"
        );
    }

    /// Signed distance of `point` from the vertical plane of the launch direction (feet).
    fn lateral(point: Vec3, spray_deg: f32) -> f32 {
        let spray = spray_deg.to_radians();
        point.x * spray.cos() - point.z * spray.sin()
    }

    #[test]
    fn some_line_side_flies_and_liners_curve_visibly_and_smoothly() {
        let mut sampler = HitRng::for_pitch(808, 0);
        let (mut sampled, mut curving) = (0, 0);
        let mut seed = 80_000;
        while sampled < 200 {
            seed += 1;
            let step = random_step(&mut sampler);
            let result = swing(seed % 10 + 1, step, seed);
            let launch = result.launch();
            let line_drive_or_fly = matches!(
                result.hit_type(),
                Some(HitType::LineDrive | HitType::FlyBall)
            );
            if !line_drive_or_fly || launch.spray_deg().abs() < 27.0 {
                continue;
            }
            sampled += 1;
            let flight = simulate_flight(&launch).expect("contact");
            let first = flight
                .path
                .iter()
                .position(|p| p.y == 0.0)
                .unwrap_or(flight.path.len() - 1);
            let offsets: Vec<f32> = flight.path[..=first]
                .iter()
                .map(|&p| lateral(p, launch.spray_deg()))
                .collect();
            let side = offsets[first].signum();
            assert!(
                offsets
                    .windows(2)
                    .all(|pair| (pair[1] - pair[0]) * side >= -1e-3),
                "seed {seed}: the curve reverses or jitters"
            );
            let seconds = first as f32 / 120.0;
            if offsets[first].abs() / seconds >= 0.24 {
                curving += 1;
            }
        }
        assert!(
            curving * 10 >= sampled,
            "{curving} of {sampled} curve visibly"
        );
    }

    // --- Phase 4b: perfect band and ideal power (FR-027, FR-028, SC-012, research R14) ---

    #[test]
    fn contact_power_is_full_in_the_perfect_band_and_falls_gently_across_the_ideal_band() {
        for step in [70, 72, 74] {
            let perfect = contact(step);
            assert!(perfect.in_perfect_band, "offset {}", perfect.offset);
            assert_eq!(perfect.power, 1.0);
        }
        for step in [69, 75] {
            let ideal = contact(step);
            assert!(!ideal.in_perfect_band && ideal.in_ideal_band);
            assert!((ideal.power - super::IDEAL_INNER_POWER).abs() < 1e-6);
        }
        for step in [66, 78] {
            let edge = contact(step);
            assert!(edge.in_ideal_band);
            assert!((edge.power - super::IDEAL_EDGE_POWER).abs() < 1e-6);
        }
        for step in [65, 79] {
            let outside = contact(step);
            assert!(!outside.in_ideal_band);
            assert!(outside.power < super::IDEAL_EDGE_POWER);
        }
        assert_eq!(contact(57).power, 0.0);
        assert_eq!(contact(87).power, 0.0);
        // Quality, which sets the spray jitter, is unchanged.
        assert!((contact(66).quality - 0.6).abs() < 1e-6);
    }

    #[test]
    fn perfect_band_swings_almost_always_leave_the_park() {
        let mut home_runs = 0;
        for i in 0..500u64 {
            let step = 70 + i % 5;
            home_runs += u32::from(swing(i % 10 + 1, step, 120_000 + i).is_home_run());
        }
        assert!(
            home_runs * 10 >= 500 * 9,
            "{home_runs} of 500 perfect swings"
        );
    }

    #[test]
    fn other_ideal_swings_often_homer_to_the_gaps() {
        let steps = [66, 67, 68, 69, 75, 76, 77, 78];
        let (mut home_runs, mut left_center, mut right_center) = (0, 0, 0);
        for i in 0..500u64 {
            let step = steps[(i % 8) as usize];
            let result = swing(i % 10 + 1, step, 130_000 + i);
            if result.is_home_run() {
                home_runs += 1;
                match result.zone() {
                    Some(FieldZone::LeftCenter) => left_center += 1,
                    Some(FieldZone::RightCenter) => right_center += 1,
                    _ => {}
                }
            }
        }
        assert!(
            (125..=375).contains(&home_runs),
            "{home_runs} of 500 ideal (not perfect) swings homered"
        );
        assert!(
            left_center * 10 >= home_runs,
            "{left_center} of {home_runs} to left-center"
        );
        assert!(
            right_center * 10 >= home_runs,
            "{right_center} of {home_runs} to right-center"
        );
    }

    // --- US3: the timed load and sweet spot (SC-002, SC-005 to SC-007, research R6) ---

    use super::{LoadState, LoadTiming};

    #[test]
    fn load_state_follows_the_held_time_at_every_boundary() {
        let (perfect, over) = (STARTER.perfect_from(), STARTER.over_from());
        assert_eq!(LoadState::from_held(0, STARTER), LoadState::None);
        assert_eq!(
            LoadState::from_held(1, STARTER),
            LoadState::Tap {
                fraction: 1.0 / perfect as f32
            }
        );
        assert_eq!(
            LoadState::from_held(perfect - 1, STARTER),
            LoadState::Tap {
                fraction: (perfect - 1) as f32 / perfect as f32
            }
        );
        assert_eq!(LoadState::from_held(perfect, STARTER), LoadState::Perfect);
        assert_eq!(LoadState::from_held(over - 1, STARTER), LoadState::Perfect);
        assert_eq!(LoadState::from_held(over, STARTER), LoadState::Over);
        assert_eq!(LoadState::from_held(10_000, STARTER), LoadState::Over);
    }

    #[test]
    fn load_state_at_a_swing_uses_rule_steps_and_ignores_a_later_load() {
        assert_eq!(LoadState::at(500, None, STARTER), LoadState::None);
        assert_eq!(LoadState::at(500, Some(500), STARTER), LoadState::None);
        assert_eq!(LoadState::at(500, Some(501), STARTER), LoadState::None);
        assert_eq!(
            LoadState::at(500, Some(500 - STARTER.perfect_from()), STARTER),
            LoadState::Perfect
        );
        assert!(matches!(
            LoadState::at(500, Some(480), STARTER),
            LoadState::Tap { .. }
        ));
        assert_eq!(
            LoadState::at(500, Some(500 - STARTER.over_from()), STARTER),
            LoadState::Over
        );
    }

    #[test]
    fn load_power_band_and_timing_follow_the_state() {
        let tap = LoadState::from_held(21, STARTER);
        assert_eq!(tap.power(), super::TAP_POWER);
        assert_eq!(LoadState::from_held(1, STARTER).power(), super::TAP_POWER);
        assert_eq!(LoadState::Perfect.power(), 1.0);
        assert_eq!(LoadState::Over.power(), 1.0, "over never fades");
        assert_eq!(LoadState::None.power(), 0.0);

        assert_eq!(tap.extra_ideal_steps(), super::TAP_EXTRA_IDEAL_STEPS);
        for load in [LoadState::None, LoadState::Perfect, LoadState::Over] {
            assert_eq!(load.extra_ideal_steps(), 0, "{load:?}");
        }

        assert_eq!(LoadState::None.timing(), LoadTiming::None);
        assert_eq!(tap.timing(), LoadTiming::Tap);
        assert_eq!(LoadState::Perfect.timing(), LoadTiming::Perfect);
        assert_eq!(LoadState::Over.timing(), LoadTiming::Over);
    }

    fn loaded_swing(pitch_number: u64, step: u64, load: LoadState, seed: u64) -> SwingResult {
        SwingResult::resolve_loaded(pitch_number, step, load, IDEAL, WINDOW, seed)
    }

    /// A held time that gives a tap.
    fn tap_load(rng: &mut HitRng) -> LoadState {
        LoadState::from_held(1 + (rng.uniform() * 41.0) as u64, STARTER)
    }

    /// A held time that gives a perfect load.
    fn perfect_load(rng: &mut HitRng) -> LoadState {
        let held = STARTER.perfect_from() + (rng.uniform() * 42.0) as u64;
        LoadState::from_held(held, STARTER)
    }

    /// A held time that gives an overswing.
    fn over_load(rng: &mut HitRng) -> LoadState {
        LoadState::from_held(STARTER.over_from() + (rng.uniform() * 42.0) as u64, STARTER)
    }

    /// A contact step spread evenly across the ideal band (offsets -6 to +6).
    fn ideal_step(index: u64) -> u64 {
        IDEAL - 6 + index % 13
    }

    #[test]
    fn a_perfect_load_on_an_ideal_swing_is_a_sweet_spot_and_records_its_timing() {
        let sweet = loaded_swing(1, IDEAL + 3, LoadState::Perfect, 7);
        assert!(sweet.sweet_spot());
        assert_eq!(sweet.load_timing(), LoadTiming::Perfect);
        assert!(!loaded_swing(1, IDEAL + 8, LoadState::Perfect, 7).sweet_spot());
        let tap = loaded_swing(1, IDEAL + 3, LoadState::from_held(10, STARTER), 7);
        assert!(!tap.sweet_spot());
        assert_eq!(tap.load_timing(), LoadTiming::Tap);
        let over = loaded_swing(1, IDEAL + 3, LoadState::Over, 7);
        assert!(!over.sweet_spot());
        assert_eq!(over.load_timing(), LoadTiming::Over);
        let miss = loaded_swing(1, IDEAL + 27, LoadState::Perfect, 7);
        assert!(!miss.sweet_spot());
        assert_eq!(miss.hit_type(), None);
    }

    #[test]
    fn every_hit_type_and_some_fouls_occur_over_mixed_load_swings() {
        let mut sampler = HitRng::for_pitch(202, 0);
        let mut types = std::collections::HashMap::new();
        let mut fouls = 0;
        for i in 0..200u64 {
            let load = match i % 4 {
                0 => LoadState::None,
                1 => perfect_load(&mut sampler),
                2 => tap_load(&mut sampler),
                _ => over_load(&mut sampler),
            };
            let result = loaded_swing(i % 10 + 1, evenly_timed(i, 200), load, 20_000 + i);
            *types
                .entry(result.hit_type().expect("contact"))
                .or_insert(0) += 1;
            fouls += u32::from(!result.fair());
        }
        for hit_type in [
            HitType::Grounder,
            HitType::LineDrive,
            HitType::FlyBall,
            HitType::PopUp,
        ] {
            let count = types.get(&hit_type).copied().unwrap_or(0);
            assert!(count >= 16, "{hit_type:?}: {count} of 200, under 8%");
        }
        assert!(fouls >= 10, "{fouls} fouls of 200, under 5%");
    }

    #[test]
    fn a_perfect_load_on_well_timed_contact_goes_farther() {
        let mut sampler = HitRng::for_pitch(505, 0);
        let (mut loaded, mut unloaded) = (0.0, 0.0);
        for i in 0..200u64 {
            let step = ideal_step(i);
            let seed = 50_000 + i;
            loaded += loaded_swing(i % 10 + 1, step, perfect_load(&mut sampler), seed)
                .distance()
                .value();
            unloaded += swing(i % 10 + 1, step, seed).distance().value();
        }
        assert!(
            loaded >= 1.15 * unloaded,
            "perfect-load mean {} vs unloaded {}",
            loaded / 200.0,
            unloaded / 200.0
        );
    }

    #[test]
    fn sweet_spots_go_farthest_and_stay_fair_liners_and_flies() {
        let mut sampler = HitRng::for_pitch(707, 0);
        let mean = |results: &[SwingResult]| {
            results.iter().map(|r| r.distance().value()).sum::<f32>() / results.len() as f32
        };
        let (mut sweet, mut unloaded, mut tap, mut over, mut perfect) =
            (vec![], vec![], vec![], vec![], vec![]);
        for i in 0..200u64 {
            let (pitch, step, seed) = (i % 10 + 1, ideal_step(i), 70_000 + i);
            sweet.push(loaded_swing(pitch, step, perfect_load(&mut sampler), seed));
            unloaded.push(swing(pitch, step, seed));
            tap.push(loaded_swing(pitch, step, tap_load(&mut sampler), seed));
            over.push(loaded_swing(pitch, step, over_load(&mut sampler), seed));
            perfect.push(swing(pitch, IDEAL - 2 + i % 5, seed));
        }
        assert!(sweet.iter().all(|r| r.sweet_spot()));
        let sweet_mean = mean(&sweet);
        for (kind, results) in [
            ("unloaded ideal", &unloaded),
            ("tap ideal", &tap),
            ("over ideal", &over),
            ("unloaded perfect", &perfect),
        ] {
            assert!(
                sweet_mean > mean(results),
                "sweet spot mean {sweet_mean} vs {kind} {}",
                mean(results)
            );
        }
        let good = sweet
            .iter()
            .filter(|r| {
                r.fair() && matches!(r.hit_type(), Some(HitType::LineDrive | HitType::FlyBall))
            })
            .count();
        assert!(good * 10 >= 200 * 9, "{good} of 200 fair liners or flies");
    }

    /// Mean home runs per ten-swing round over 200 seeded rounds of ideal-band swings, with the
    /// load each swing carries chosen by `load`.
    fn home_runs_per_round(salt: u64, mut load: impl FnMut(&mut HitRng) -> LoadState) -> f32 {
        let mut sampler = HitRng::for_pitch(salt, 0);
        let mut home_runs = 0u32;
        for round in 0..200u64 {
            let seed = salt * 1_000 + round;
            for pitch in 1..=10u64 {
                let step = ideal_step(round * 10 + pitch);
                let result = loaded_swing(pitch, step, load(&mut sampler), seed);
                home_runs += u32::from(result.is_home_run());
            }
        }
        home_runs as f32 / 200.0
    }

    #[test]
    fn home_runs_per_round_are_neither_guaranteed_nor_rare() {
        let sweet = home_runs_per_round(901, perfect_load);
        let unloaded = home_runs_per_round(902, |_| LoadState::None);
        let tap = home_runs_per_round(903, tap_load);
        assert!(
            (6.0..=10.0).contains(&sweet),
            "sweet spot {sweet} per round"
        );
        assert!(
            (3.0..=7.0).contains(&unloaded),
            "unloaded ideal {unloaded} per round"
        );
        assert!(
            unloaded <= tap && tap <= sweet,
            "tap {tap} per round, not between {unloaded} and {sweet}"
        );
    }

    // --- Spec 007: unloaded and perfect-load results are pinned (FR-005, FR-009, research R5) ---

    /// FNV-1a over raw bytes, as in `tests/round_flow.rs`.
    fn fnv1a(hash: &mut u64, bytes: &[u8]) {
        for byte in bytes {
            *hash ^= u64::from(*byte);
            *hash = hash.wrapping_mul(0x0100_0000_01B3);
        }
    }

    /// Recorded again for spec 014, whose real fence gives hard hits more speed; what must not differ
    /// is held by `only_the_speed_of_hard_hits_differs_from_v0_7_0`.
    /// Hash of every result at offsets -15 to +15 by 50 seeds for one load. The launch is hashed
    /// field by field, so a new `Launch` field does not change the hash.
    fn pinned_results_hash(load: LoadState) -> u64 {
        let mut hash = 0xCBF2_9CE4_8422_2325;
        for step in WINDOW {
            for seed in 0..50u64 {
                let result = loaded_swing(seed % 10 + 1, step, load, 700_000 + seed);
                let launch = result.launch();
                for value in [
                    launch.spray_deg(),
                    launch.launch_deg(),
                    launch.exit_speed(),
                    launch.backspin_rpm(),
                    launch.sidespin_rpm(),
                    result.distance().value(),
                ] {
                    fnv1a(&mut hash, &value.to_bits().to_le_bytes());
                }
                fnv1a(&mut hash, &[u8::from(launch.sweet_spot())]);
                fnv1a(&mut hash, &result.points().to_le_bytes());
                fnv1a(&mut hash, format!("{:?}", result.timing_class()).as_bytes());
            }
        }
        hash
    }

    #[test]
    fn unloaded_and_full_load_results_are_pinned() {
        assert_eq!(
            pinned_results_hash(LoadState::None),
            0xba13_aaf7_9273_f1a2,
            "unloaded results changed"
        );
        assert_eq!(
            pinned_results_hash(LoadState::Perfect),
            0x1b64_d637_748e_8f10,
            "full-load results changed"
        );
        // Spec 008 T001: recorded before any spec 008 rule change (FR-010).
        assert_eq!(
            pinned_results_hash(LoadState::from_held(20, STARTER)),
            0xd413_2c6a_d303_66f8,
            "tap results changed"
        );
        assert_eq!(
            pinned_results_hash(LoadState::Over),
            0xdeb3_45ff_22da_0cf8,
            "overswing results changed"
        );
    }

    // --- Spec 014 US2: hitting to match the real fence (contracts/field-and-fence.md) ---

    /// Two hashes over 31 steps by 200 seeds for one load: every launch's direction, angle and spin
    /// and its flags, and the exit speed too of those of 100 ft/s or less.
    fn kept_launches_hash(load: LoadState) -> (u64, u64) {
        let (mut shapes, mut soft) = (0xCBF2_9CE4_8422_2325, 0xCBF2_9CE4_8422_2325);
        for step in WINDOW {
            for seed in 0..200u64 {
                let launch = loaded_swing(seed % 10 + 1, step, load, 1_400_000 + seed).launch();
                let shape = [
                    launch.spray_deg(),
                    launch.launch_deg(),
                    launch.backspin_rpm(),
                    launch.sidespin_rpm(),
                ];
                for value in shape {
                    fnv1a(&mut shapes, &value.to_bits().to_le_bytes());
                }
                let flags = [u8::from(launch.sweet_spot()), u8::from(launch.crush())];
                fnv1a(&mut shapes, &flags);
                if launch.exit_speed() <= 100.0 {
                    fnv1a(&mut soft, &seed.to_le_bytes());
                    fnv1a(&mut soft, &launch.exit_speed().to_bits().to_le_bytes());
                }
            }
        }
        (shapes, soft)
    }

    /// The fence's gain (FR-011): none for a weak hit, never a slower ball from a faster swing, the
    /// same for both hands, and nothing toward a fence as near as the old one.
    #[test]
    fn a_hit_gains_speed_only_as_the_fence_needs() {
        for load in kinds() {
            for spray in (-60..=60).map(|deg| deg as f32) {
                let mut last = 0.0;
                for speed in (0..=1_850).map(|tenths| tenths as f32 * 0.1) {
                    let now = speed_for_the_fence(speed, spray, 25.0, load);
                    let context = format!("{load:?} {spray} deg, {speed} ft/s: {now}");
                    assert!(now >= speed && now <= speed * 1.15 + 1e-3, "{context}");
                    assert!(now >= last, "{context}, after {last}");
                    if speed <= 100.0 {
                        assert_eq!(now, speed, "{context}");
                    }
                    let mirrored = speed_for_the_fence(speed, -spray, 25.0, load);
                    assert!((now - mirrored).abs() < 1e-3, "{context}");
                    last = now;
                }
            }
            let gain = |spray| speed_for_the_fence(130.0, spray, 25.0, load) / 130.0;
            assert!((gain(0.0) - 1.15).abs() < 1e-3, "{load:?} to center");
            assert!((gain(45.0) - 1.01).abs() < 1e-3, "{load:?} down the line");
        }
        // Nothing for a pop-up, and no jump on the way there.
        let mut last = 1.15;
        for angle in (0..=800).map(|tenths| tenths as f32 * 0.1) {
            let gain = speed_for_the_fence(130.0, 0.0, angle, LoadState::None) / 130.0;
            assert!(
                (0.0..0.003).contains(&(last - gain + 1e-5)),
                "{angle}: {gain}"
            );
            assert!(angle < 68.0 || gain == 1.0, "{angle}: {gain}");
            last = gain;
        }
        let hard = |load| speed_for_the_fence(168.0, 0.0, 25.0, load) / 168.0;
        assert!((hard(LoadState::Perfect) - 1.06).abs() < 1e-3);
        assert!((hard(LoadState::Over) - 1.15).abs() < 1e-3);
    }

    /// Recorded from v0.7.0's code, in the order of `kinds()` (FR-011, FR-012).
    const KEPT: [(u64, u64); 4] = [
        (0xbbc9_7709_71da_a9e3, 0xa61a_a336_0e7c_c0b0),
        (0x939c_75a6_6487_c403, 0x7f67_be77_17d0_1ad3),
        (0x49a9_e191_c436_faa1, 0xd433_ae98_b18d_9d0a),
        (0xbe5d_cebc_5f68_3b6f, 0x37dd_6357_8c08_729a),
    ];

    #[test]
    fn only_the_speed_of_hard_hits_differs_from_v0_7_0() {
        let now = kinds().map(kept_launches_hash);
        assert_eq!(now, KEPT, "{now:#018x?}");
    }

    // --- Spec 007 US1: the load kinds (contracts/load-model.md `Rules the tests enforce`) ---

    use super::{
        CRUSH_LAUNCH_MAX_DEG, CRUSH_LAUNCH_MIN_DEG, CRUSH_SPEED_MAX, CRUSH_SPEED_MIN,
        EXIT_SPEED_MAX, LOAD_POWER_GAIN, TAP_EXTRA_IDEAL_STEPS, V_TOP, launch, launch_deg,
        speed_for_the_fence, spray_deg,
    };
    use crate::game::scoring::calculate_points;

    /// Swings per load kind in the statistical tests.
    const SAMPLE: u64 = 10_000;

    fn tap() -> LoadState {
        LoadState::from_held(21, STARTER)
    }

    /// The four load kinds, in the order None, Tap, Perfect, Over.
    fn kinds() -> [LoadState; 4] {
        [LoadState::None, tap(), LoadState::Perfect, LoadState::Over]
    }

    /// Every step from the first after the forced foul to the window end (offsets -14 to +15).
    fn whole_window() -> Vec<u64> {
        (WINDOW.start() + 1..=*WINDOW.end()).collect()
    }

    /// Offsets -6 to +6.
    fn ideal_band() -> Vec<u64> {
        (IDEAL - 6..=IDEAL + 6).collect()
    }

    /// `SAMPLE` swings of one load, cycling through `steps`. The same `salt` gives every load
    /// the same steps, pitches and seeds.
    fn sample(load: LoadState, steps: &[u64], salt: u64) -> Vec<SwingResult> {
        (0..SAMPLE)
            .map(|i| {
                let step = steps[(i % steps.len() as u64) as usize];
                loaded_swing(i % 10 + 1, step, load, salt + i)
            })
            .collect()
    }

    fn share(results: &[SwingResult], test: impl Fn(&SwingResult) -> bool) -> f32 {
        results.iter().filter(|r| test(r)).count() as f32 / results.len() as f32
    }

    fn mean(results: &[SwingResult], value: impl Fn(&SwingResult) -> f32) -> f32 {
        results.iter().map(value).sum::<f32>() / results.len() as f32
    }

    /// Good contact: a fair line drive or fly ball.
    fn good(result: &SwingResult) -> bool {
        result.fair()
            && matches!(
                result.hit_type(),
                Some(HitType::LineDrive | HitType::FlyBall)
            )
    }

    fn crushed(result: &SwingResult) -> bool {
        result.launch().crush()
    }

    fn distance(result: &SwingResult) -> f32 {
        result.distance().value()
    }

    fn exit_speed_of(result: &SwingResult) -> f32 {
        result.launch().exit_speed()
    }

    #[test]
    fn a_load_started_at_the_release_and_swung_on_time_is_perfect() {
        use crate::app::PITCH_IDEAL_CONTACT_STEP;
        let release = 1_000;
        let on_time = release + PITCH_IDEAL_CONTACT_STEP;
        assert_eq!(
            LoadState::at(on_time, Some(release), STARTER),
            LoadState::Perfect
        );
        assert_eq!(
            LoadState::at(on_time, Some(release + 30), STARTER),
            LoadState::Perfect,
            "the load can wait a quarter second"
        );
        assert_eq!(
            LoadState::at(on_time, Some(on_time - STARTER.over_from()), STARTER),
            LoadState::Over,
            "loading in the windup overswings"
        );
        assert!(on_time - STARTER.over_from() < release - 10);
    }

    #[test]
    fn a_tap_launches_at_the_unloaded_angle_with_a_wider_band() {
        // FR-004: the same contact and draws give the unloaded swing's angle.
        for step in WINDOW {
            let contact = Contact::new(step, IDEAL, &WINDOW, TAP_EXTRA_IDEAL_STEPS).unwrap();
            for seed in 0..20 {
                let mut tapped = HitRng::for_pitch(seed, 3);
                let mut unloaded = tapped.clone();
                assert_eq!(
                    launch_deg(&contact, tap(), &mut tapped),
                    launch_deg(&contact, LoadState::None, &mut unloaded),
                    "step {step}, seed {seed}"
                );
            }
        }
        // A +7 tap is in the ideal band; a +7 unloaded or overswing contact is not.
        let late = IDEAL + 7;
        let band = |load: LoadState| {
            Contact::new(late, IDEAL, &WINDOW, load.extra_ideal_steps())
                .unwrap()
                .in_ideal_band
        };
        assert!(band(tap()));
        assert!(!band(LoadState::None));
        assert!(!band(LoadState::Over));
        let tapped = Contact::new(late, IDEAL, &WINDOW, TAP_EXTRA_IDEAL_STEPS).unwrap();
        assert!(!tapped.in_perfect_band && tapped.quality == contact(late).quality);
    }

    #[test]
    fn a_tap_adds_a_little_power() {
        // FR-003: same timing, pitches and seeds for each load.
        let steps = whole_window();
        let none = mean(&sample(LoadState::None, &steps, 1_100_000), exit_speed_of);
        let tapped = mean(&sample(tap(), &steps, 1_100_000), exit_speed_of);
        let perfect = mean(
            &sample(LoadState::Perfect, &steps, 1_100_000),
            exit_speed_of,
        );
        assert!(
            none < tapped && tapped < perfect,
            "exit speed: none {none}, tap {tapped}, perfect {perfect}"
        );
    }

    #[test]
    fn an_overswing_draws_its_crush_roll_first() {
        // Research R5: the roll comes before the spray, at any timing.
        for step in [IDEAL - 10, IDEAL, IDEAL + 3, IDEAL + 12] {
            let contact = contact(step);
            for seed in 0..200 {
                let mut rng = HitRng::for_pitch(seed, 4);
                let mut after_roll = rng.clone();
                after_roll.uniform();
                let launched = launch(
                    &contact,
                    LoadState::Over,
                    Location::MIDDLE,
                    &mut rng,
                    &mut spot_rng(seed, 1),
                );
                if !launched.crush() {
                    assert_eq!(
                        launched.spray_deg(),
                        spray_deg(&contact, &mut after_roll),
                        "step {step}, seed {seed}"
                    );
                }
            }
        }
    }

    #[test]
    fn only_a_well_timed_fair_overswing_crushes_and_it_goes_hard_and_high() {
        // FR-008: never outside the raw band (a tap's +7 is not in it) or on forced foul.
        for step in WINDOW.filter(|step| step.abs_diff(IDEAL) > 6) {
            for seed in 0..500 {
                let result = loaded_swing(seed % 10 + 1, step, LoadState::Over, 1_200_000 + seed);
                assert!(!crushed(&result), "step {step}, seed {seed}");
                let tapped = loaded_swing(seed % 10 + 1, step, tap(), 1_200_000 + seed);
                assert!(!crushed(&tapped), "a tap never crushes");
            }
        }
        let loaded_top = V_TOP * (1.0 + LOAD_POWER_GAIN);
        let crushes: Vec<_> = sample(LoadState::Over, &ideal_band(), 1_300_000)
            .into_iter()
            .filter(crushed)
            .collect();
        assert!(!crushes.is_empty(), "some well-timed overswings crush");
        for result in &crushes {
            let launch = result.launch();
            // With what the fence needs in its direction on top (spec 014).
            let [least, most] = [CRUSH_SPEED_MIN, CRUSH_SPEED_MAX].map(|share| {
                speed_for_the_fence(
                    share * loaded_top,
                    launch.spray_deg(),
                    launch.launch_deg(),
                    LoadState::Over,
                )
                .min(EXIT_SPEED_MAX)
            });
            let speed = launch.exit_speed();
            assert!(
                (least - 0.01..=most + 0.01).contains(&speed),
                "speed {speed} outside {least} to {most}"
            );
            assert!(
                (CRUSH_LAUNCH_MIN_DEG..=CRUSH_LAUNCH_MAX_DEG).contains(&launch.launch_deg()),
                "angle {}",
                launch.launch_deg()
            );
            assert!(!launch.sweet_spot(), "a crush is never a sweet spot");
            assert_eq!(result.load_timing(), LoadTiming::Crush);
        }
    }

    #[test]
    fn a_perfect_load_goes_farthest() {
        // SC-001, across the whole window.
        let steps = whole_window();
        let [none, tapped, perfect, over] = kinds().map(|load| sample(load, &steps, 1_400_000));
        let home_run = |r: &SwingResult| r.is_home_run() && !crushed(r);
        let best = mean(&perfect, distance);
        let best_share = share(&perfect, home_run);
        for (name, results) in [("none", &none), ("tap", &tapped), ("over", &over)] {
            assert!(
                best > mean(results, distance),
                "perfect mean {best} ft vs {name} {}",
                mean(results, distance)
            );
            assert!(
                best_share > share(results, home_run),
                "perfect home runs {best_share} vs {name} {} (crushes aside)",
                share(results, home_run)
            );
        }
    }

    #[test]
    fn a_tap_is_the_safe_load() {
        // SC-002, across the whole window.
        let steps = whole_window();
        let [none, tapped, _, over] = kinds().map(|load| sample(load, &steps, 1_500_000));
        let (none, tapped, over) = (share(&none, good), share(&tapped, good), share(&over, good));
        assert!(tapped > none, "good contact: tap {tapped} vs none {none}");
        assert!(
            tapped >= 2.0 * over,
            "good contact: tap {tapped} vs over {over}"
        );
    }

    #[test]
    fn a_tap_forgives_a_slightly_early_or_late_swing() {
        // SC-003, at offsets -8, -7, +7 and +8.
        let steps = [IDEAL - 8, IDEAL - 7, IDEAL + 7, IDEAL + 8];
        let none = share(&sample(LoadState::None, &steps, 1_600_000), good);
        let tapped = share(&sample(tap(), &steps, 1_600_000), good);
        assert!(
            tapped >= none + 0.10,
            "good contact at ±7 and ±8: tap {tapped} vs none {none}"
        );
    }

    #[test]
    fn an_overswing_hits_hard_at_a_bad_angle() {
        // SC-004, across the whole window.
        let steps = whole_window();
        let perfect = sample(LoadState::Perfect, &steps, 1_700_000);
        let over = sample(LoadState::Over, &steps, 1_700_000);
        let (hard, perfect_speed) = (mean(&over, exit_speed_of), mean(&perfect, exit_speed_of));
        assert!(
            hard >= perfect_speed,
            "exit speed: over {hard} vs perfect {perfect_speed}"
        );
        let plain: Vec<_> = over.into_iter().filter(|r| !crushed(r)).collect();
        let bad = share(&plain, |r| {
            matches!(r.hit_type(), Some(HitType::Grounder | HitType::PopUp))
        });
        assert!(
            bad >= 0.70,
            "{bad} of non-crush overswings are grounders or pop-ups"
        );
    }

    #[test]
    fn about_one_well_timed_overswing_in_eight_crushes_and_goes_farthest() {
        // SC-005, in the ideal band.
        let band = ideal_band();
        let over = sample(LoadState::Over, &band, 1_800_000);
        let rate = share(&over, crushed);
        assert!((0.10..=0.15).contains(&rate), "crush rate {rate}");
        let crushes: Vec<_> = over.into_iter().filter(crushed).collect();
        let longest_perfect = sample(LoadState::Perfect, &band, 1_800_000)
            .iter()
            .map(distance)
            .fold(0.0, f32::max);
        let crush_mean = mean(&crushes, distance);
        assert!(
            crush_mean > longest_perfect,
            "mean crush {crush_mean} ft vs longest perfect {longest_perfect} ft"
        );
    }

    #[test]
    fn scoring_is_unchanged_for_every_load_kind() {
        // FR-014: points come from distance and home run alone.
        for (salt, steps) in [(1_900_000, whole_window()), (2_000_000, ideal_band())] {
            for load in kinds() {
                for result in sample(load, &steps, salt) {
                    if result.fair() {
                        assert_eq!(
                            result.points(),
                            calculate_points(result.distance(), result.is_home_run()),
                            "{load:?}"
                        );
                    } else {
                        assert_eq!(result.points(), 0, "{load:?}");
                    }
                }
            }
        }
    }

    /// Prints the zone, hit-type, distance, and home-run tables for the current constants.
    /// Run with `cargo test report_distribution -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn report_distribution() {
        let count = 1_000u64;
        let mut zones = std::collections::BTreeMap::new();
        let mut types = std::collections::BTreeMap::new();
        let (mut fouls, mut home_runs, mut total_distance) = (0, 0, 0.0);
        let mut by_band: [(f32, u32, u32); 3] = [(0.0, 0, 0); 3];
        for i in 0..count {
            let result = swing(i % 10 + 1, evenly_timed(i, count), 900_000 + i);
            let hit_type = result.hit_type().expect("contact");
            *types.entry(format!("{hit_type:?}")).or_insert(0) += 1;
            match result.zone() {
                Some(zone) => *zones.entry(format!("{zone:?}")).or_insert(0) += 1,
                None => fouls += 1,
            }
            home_runs += u32::from(result.is_home_run());
            total_distance += result.distance().value();
            let band = match result.contact_offset().abs() {
                0..=6 => 0,
                7..=11 => 1,
                _ => 2,
            };
            by_band[band].0 += result.distance().value();
            by_band[band].1 += 1;
            by_band[band].2 += u32::from(result.is_home_run());
        }
        println!("{count} evenly timed unloaded swings");
        println!("hit types: {types:?}");
        println!("zones: {zones:?}, fouls: {fouls}");
        println!(
            "home runs: {home_runs}, mean distance {:.0} ft",
            total_distance / count as f32
        );
        println!("offset: home runs, warning track (280+ ft, no HR), pop-ups, mean distance");
        for offset in 0..=8i64 {
            let n = 1_000u64;
            let (mut hr, mut track, mut pop, mut distance) = (0, 0, 0, 0.0);
            for seed in 0..n {
                let result = swing(seed % 10 + 1, (72 + offset) as u64, 950_000 + seed);
                hr += u32::from(result.is_home_run());
                track += u32::from(!result.is_home_run() && result.distance().value() > 280.0);
                pop += u32::from(result.hit_type() == Some(HitType::PopUp));
                distance += result.distance().value();
            }
            let share = |x: u32| 100.0 * x as f32 / n as f32;
            println!(
                "  ±{offset}: {:>5.1}% HR, {:>5.1}% track, {:>4.1}% pop, {:>4.0} ft",
                share(hr),
                share(track),
                share(pop),
                distance / n as f32
            );
        }
        println!("ideal band by load: home runs, grounders+pop-ups, mean distance");
        for held in [0u64, 10, 21, 32, 41, 42, 60, 83, 84, 100, 126] {
            let n = 1_300u64;
            let load = LoadState::from_held(held, STARTER);
            let (mut hr, mut low_high, mut distance) = (0, 0, 0.0);
            for seed in 0..n {
                let result = loaded_swing(seed % 10 + 1, ideal_step(seed), load, 960_000 + seed);
                hr += u32::from(result.is_home_run());
                low_high += u32::from(matches!(
                    result.hit_type(),
                    Some(HitType::Grounder | HitType::PopUp)
                ));
                distance += result.distance().value();
            }
            let share = |x: u32| 100.0 * x as f32 / n as f32;
            println!(
                "  held {held:>3} ({:?}): {:>5.1}% HR, {:>5.1}% low/high, {:>4.0} ft",
                load.timing(),
                share(hr),
                share(low_high),
                distance / n as f32
            );
        }
        println!("whole window by load kind: good contact, exit speed, distance, HR, crushes");
        for load in kinds() {
            let results = sample(load, &whole_window(), 1_100_000);
            println!(
                "  {:?}: {:>5.1}% good, {:>5.1} ft/s, {:>4.0} ft, {:>5.1}% HR, {:>4.1}% crush",
                load.timing(),
                100.0 * share(&results, good),
                mean(&results, exit_speed_of),
                mean(&results, distance),
                100.0 * share(&results, |r| r.is_home_run()),
                100.0 * share(&results, crushed)
            );
        }
        for (name, (distance, n, hr)) in ["ideal |0-6|", "mid |7-11|", "outer |12-15|"]
            .iter()
            .zip(by_band)
        {
            println!(
                "{name}: {n} swings, mean {:.0} ft, {hr} home runs",
                distance / n as f32
            );
        }
    }

    // --- Spec 014 T003: how often each load homers (contracts/field-and-fence.md) ---

    use crate::game::pitching::{Hand, MatchUp, PitcherRead, choose, pitch_rng};

    /// Swings for each load on each difficulty in spec 014's shares.
    const SHARE_SWINGS: u64 = 20_000;

    /// What typically timed swings at a difficulty's strikes give, for one load.
    #[derive(Debug, Clone, Copy, Default)]
    struct Shares {
        /// Home runs for every ten swings.
        home_runs: f32,
        /// Percent of swings that go foul.
        fouls: f32,
        /// Percent of hits that are grounders, line drives, fly balls and pop-ups.
        kinds: [f32; 4],
    }

    /// Swings timed with a spread of 4 steps at the strikes the pitcher throws, by batters of both
    /// hands in turn.
    fn shares(difficulty: Difficulty, load: LoadState) -> Shares {
        let mut timing = HitRng::for_pitch(77, 0);
        let (mut swings, mut home_runs, mut fouls, mut kinds) = (0, 0, 0, [0; 4]);
        for index in 0..SHARE_SWINGS {
            let early_or_late = timing.normal() * 4.0;
            let plan = choose(
                difficulty,
                &PitcherRead::default(),
                &mut pitch_rng(index, (index % 10) as u32),
            );
            if !plan.location.is_strike() {
                continue;
            }
            swings += 1;
            let match_up = MatchUp {
                batter: if index % 2 == 0 {
                    Hand::Right
                } else {
                    Hand::Left
                },
                pitcher: Hand::Right,
            };
            let pitch = Pitch::for_match_up(index % 10 + 1, difficulty, plan, match_up);
            let step = (pitch.ideal_contact_step() as f32 + early_or_late).round() as u64;
            let swing = SwingResult::resolve_pitch(index % 10 + 1, step, load, &pitch, index);
            let Some(kind) = swing.hit_type() else {
                continue;
            };
            home_runs += usize::from(swing.is_home_run());
            fouls += usize::from(!swing.fair());
            kinds[kind as usize] += 1;
        }
        let hits: i32 = kinds.iter().sum();
        Shares {
            home_runs: home_runs as f32 * 10.0 / swings as f32,
            fouls: fouls as f32 * 100.0 / swings as f32,
            kinds: kinds.map(|count| count as f32 * 100.0 / hits as f32),
        }
    }

    const fn recorded(home_runs: f32, fouls: f32, kinds: [f32; 4]) -> Shares {
        Shares {
            home_runs,
            fouls,
            kinds,
        }
    }

    /// v0.7.0's shares for each difficulty, in the order of `kinds()`.
    const V070_SHARES: [(Difficulty, [Shares; 4]); 3] = [
        (
            Difficulty::Starter,
            [
                recorded(6.531, 0.560, [1.786, 20.281, 76.133, 1.801]),
                recorded(8.070, 0.580, [1.160, 20.216, 77.438, 1.185]),
                recorded(9.216, 0.560, [2.471, 59.303, 37.191, 1.035]),
                recorded(3.433, 0.590, [44.368, 2.381, 8.783, 44.468]),
            ],
        ),
        (
            Difficulty::Medium,
            [
                recorded(4.199, 0.750, [1.748, 22.519, 73.861, 1.873]),
                recorded(5.868, 0.770, [1.107, 22.549, 75.053, 1.292]),
                recorded(8.278, 0.735, [2.429, 57.902, 38.648, 1.022]),
                recorded(2.774, 0.770, [44.321, 2.789, 8.388, 44.502]),
            ],
        ),
        (
            Difficulty::Hard,
            [
                recorded(3.212, 0.756, [1.836, 23.333, 72.859, 1.972]),
                recorded(4.739, 0.771, [1.176, 23.424, 74.057, 1.343]),
                recorded(7.481, 0.749, [2.518, 57.642, 38.754, 1.085]),
                recorded(2.416, 0.900, [44.391, 2.799, 8.405, 44.406]),
            ],
        ),
    ];

    #[test]
    fn every_load_homers_about_as_often_as_in_v0_7_0() {
        let measured: Vec<_> = std::thread::scope(|scope| {
            let jobs: Vec<_> = V070_SHARES
                .into_iter()
                .flat_map(|(difficulty, recorded)| {
                    kinds()
                        .into_iter()
                        .zip(recorded)
                        .map(move |(load, was)| (difficulty, load, was))
                })
                .map(|(difficulty, load, was)| {
                    (
                        difficulty,
                        load,
                        was,
                        scope.spawn(move || shares(difficulty, load)),
                    )
                })
                .collect();
            jobs.into_iter()
                .map(|(difficulty, load, was, job)| {
                    (difficulty, load, was, job.join().expect("the swings run"))
                })
                .collect()
        });
        for (difficulty, load, was, now) in measured {
            println!(
                "{difficulty:?} {load:?}: {:.2} home runs, was {:.2}",
                now.home_runs, was.home_runs
            );
            let context = format!("{difficulty:?} {load:?}: {now:?}, was {was:?}");
            // Within 1 home run per ten (SC-008).
            assert!((now.home_runs - was.home_runs).abs() <= 1.0, "{context}");
            assert!((now.fouls - was.fouls).abs() <= 0.2, "{context}");
            for (now, was) in now.kinds.into_iter().zip(was.kinds) {
                assert!((now - was).abs() <= 0.002, "{context}");
            }
        }
    }
}
