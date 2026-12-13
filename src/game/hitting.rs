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

use bevy::math::Vec3;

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
/// Extra launch deviation in degrees at load quality 0.
pub const LAUNCH_SD_MISLOAD_DEG: f32 = 12.0;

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

// --- Load timeline, in fixed rule steps at 120 Hz (research R6) ---

/// Steps of holding the load before it is full (0.35 s).
pub const LOAD_FULL_STEPS: u64 = 42;
/// Steps a full load stays full before it goes stale (0.30 s).
pub const LOAD_HOLD_STEPS: u64 = 36;
/// Steps over which a stale load fades from power 1 to 0.5 (0.40 s).
pub const LOAD_FADE_STEPS: u64 = 48;
/// Power a stale load loses by the end of its fade (1 falls to 0.5).
pub const LOAD_STALE_POWER_DROP: f32 = 0.5;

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

/// Fence distance in feet, a circle around home plate.
pub const FENCE_FEET: f32 = ball_flight::DEFAULT_FENCE_DISTANCE_FEET;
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
    pub fn new(contact_step: u64, ideal_step: u64, window: &RangeInclusive<u64>) -> Option<Self> {
        if !window.contains(&contact_step) {
            return None;
        }
        let offset = contact_step as i64 - ideal_step as i64;
        let half_window = (ideal_step.saturating_sub(*window.start()))
            .max(window.end().saturating_sub(ideal_step))
            .max(1) as f32;
        let steps = offset.unsigned_abs() as f32;
        let (perfect, ideal) = (PERFECT_BAND_STEPS as f32, IDEAL_BAND_STEPS as f32);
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
            in_ideal_band: offset.abs() <= IDEAL_BAND_STEPS,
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

/// How the load was timed, as shown to the player.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum LoadTiming {
    /// No load held at the swing.
    #[default]
    None,
    /// Held too long: the load went stale.
    Early,
    Full,
    /// Swung before the load was full.
    Late,
}

// --- Load state at the swing (data-model.md LoadState, research R6) ---

/// How far along the held load was when the swing went off.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum LoadState {
    /// No load held, or the load went down on the swing's own step.
    #[default]
    None,
    /// Still filling: `fraction` of the way to full, above 0 and below 1.
    Building {
        fraction: f32,
    },
    Full,
    /// Held past full: `fade` from 0 (just stale) to 1 (faded to half power).
    Stale {
        fade: f32,
    },
}

impl LoadState {
    /// The load state for a swing at rule step `swing_step` with the load control down since
    /// `load_started_step`. A load started after the swing counts as no load.
    pub fn at(swing_step: u64, load_started_step: Option<u64>) -> Self {
        load_started_step
            .filter(|&started| started <= swing_step)
            .map_or(Self::None, |started| Self::from_held(swing_step - started))
    }

    /// The load state after holding the control for `held` rule steps.
    pub fn from_held(held: u64) -> Self {
        let stale_at = LOAD_FULL_STEPS + LOAD_HOLD_STEPS;
        if held < 1 {
            Self::None
        } else if held < LOAD_FULL_STEPS {
            Self::Building {
                fraction: held as f32 / LOAD_FULL_STEPS as f32,
            }
        } else if held < stale_at {
            Self::Full
        } else {
            Self::Stale {
                fade: ((held - stale_at) as f32 / LOAD_FADE_STEPS as f32).min(1.0),
            }
        }
    }

    /// Extra power the load adds: 0 unloaded, 1 at full, partial while building or stale.
    pub fn power(&self) -> f32 {
        match *self {
            Self::None => 0.0,
            Self::Building { fraction } => fraction,
            Self::Full => 1.0,
            Self::Stale { fade } => 1.0 - LOAD_STALE_POWER_DROP * fade,
        }
    }

    /// How cleanly the load was timed, from 0 to 1; `None` for an unloaded swing. Widens the
    /// launch spread as it falls.
    pub fn quality(&self) -> Option<f32> {
        (*self != Self::None).then(|| self.power())
    }

    /// The load timing shown to the player.
    pub fn timing(&self) -> LoadTiming {
        match self {
            Self::None => LoadTiming::None,
            Self::Building { .. } => LoadTiming::Late,
            Self::Full => LoadTiming::Full,
            Self::Stale { .. } => LoadTiming::Early,
        }
    }
}

/// A sweet spot is an ideal-band swing with a full load (FR-017).
pub fn is_sweet_spot(contact: &Contact, load: LoadState) -> bool {
    contact.in_ideal_band && !contact.forced_foul && load == LoadState::Full
}

// --- Launch (data-model.md Launch) ---

/// Lowest launch angle in degrees.
pub const LAUNCH_MIN_DEG: f32 = -20.0;
/// Highest launch angle in degrees.
pub const LAUNCH_MAX_DEG: f32 = 80.0;
/// Highest exit speed in feet per second.
pub const EXIT_SPEED_MAX: f32 = 170.0;

/// The ball as it leaves the bat.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Launch {
    spray_deg: f32,
    launch_deg: f32,
    exit_speed: f32,
    backspin_rpm: f32,
    sidespin_rpm: f32,
    sweet_spot: bool,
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
    };

    /// A launch with angles and speed clamped to their ranges; non-finite values become 0.
    pub fn new(
        spray_deg: f32,
        launch_deg: f32,
        exit_speed: f32,
        backspin_rpm: f32,
        sidespin_rpm: f32,
        sweet_spot: bool,
    ) -> Self {
        let finite = |value: f32| if value.is_finite() { value } else { 0.0 };
        Self {
            spray_deg: finite(spray_deg).clamp(-180.0, 180.0),
            launch_deg: finite(launch_deg).clamp(LAUNCH_MIN_DEG, LAUNCH_MAX_DEG),
            exit_speed: finite(exit_speed).clamp(0.0, EXIT_SPEED_MAX),
            backspin_rpm: finite(backspin_rpm),
            sidespin_rpm: finite(sidespin_rpm),
            sweet_spot,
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

// --- Exit speed, launch angle, and spin (research R3, R5) ---

/// Exit speed in feet per second for a contact: from `V_FLOOR` at power 0 to `V_TOP` at power 1
/// along a `power^EXIT_SPEED_CURVE` curve, with uniform jitter; the perfect band draws from the
/// top of the range instead. The load multiplies it by up to `1 + LOAD_POWER_GAIN`, and a sweet
/// spot draws from the top of the loaded range. Uses one draw.
pub fn exit_speed(contact: &Contact, load: LoadState, rng: &mut HitRng) -> f32 {
    let draw = rng.uniform();
    let load_gain = 1.0 + LOAD_POWER_GAIN * load.power();
    if is_sweet_spot(contact, load) {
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
/// perfect band draws a tight, home-run-friendly angle. A load lowers the mean with its power
/// and widens the spread as its timing worsens; a sweet spot draws a tight liner-to-deep-fly
/// angle. Clamped to the launch range by `launch`. Uses one normal draw.
pub fn launch_deg(contact: &Contact, load: LoadState, rng: &mut HitRng) -> f32 {
    let z = rng.normal();
    if is_sweet_spot(contact, load) {
        return (SWEET_SPOT_LAUNCH_DEG + SWEET_SPOT_LAUNCH_SD_DEG * z)
            .clamp(SWEET_SPOT_LAUNCH_MIN_DEG, SWEET_SPOT_LAUNCH_MAX_DEG);
    }
    if contact.in_perfect_band && load == LoadState::None {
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
    match load.quality() {
        None => LAUNCH_MEAN_DEG + (LAUNCH_SD_BASE_DEG + LAUNCH_SD_MISHIT_UNLOADED_DEG * miss) * z,
        Some(load_quality) => {
            let mean = LAUNCH_MEAN_DEG - LOAD_LAUNCH_DROP_DEG * load.power();
            let deviation = LAUNCH_SD_BASE_DEG
                + LAUNCH_SD_MISHIT_LOADED_DEG * miss
                + LAUNCH_SD_MISLOAD_DEG * (1.0 - load_quality);
            mean + deviation * z
        }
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

/// The launch for a contact and load (contracts/hitting-model.md `launch`). Draws in a fixed
/// order (spray, speed, angle, spin) so a pitch's stream always gives the same launch.
pub fn launch(contact: &Contact, load: LoadState, rng: &mut HitRng) -> Launch {
    let spray = spray_deg(contact, rng);
    let speed = exit_speed(contact, load, rng);
    let angle = launch_deg(contact, load, rng).clamp(LAUNCH_MIN_DEG, LAUNCH_MAX_DEG);
    let (backspin, sidespin) = spin_rpm(angle, spray, rng);
    let sweet_spot = is_sweet_spot(contact, load);
    Launch::new(spray, angle, speed, backspin, sidespin, sweet_spot)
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
        Contact::new(step, IDEAL, &WINDOW).expect("inside the window")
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
        assert_eq!(Contact::new(56, IDEAL, &WINDOW), None);
        assert_eq!(Contact::new(88, IDEAL, &WINDOW), None);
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
        let launch = Launch::new(30.0, 20.0, 120.0, 0.0, 0.0, false);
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
        let launch = Launch::new(0.0, 95.0, 500.0, 0.0, 0.0, false);
        assert_eq!(launch.launch_deg(), 80.0);
        assert_eq!(launch.exit_speed(), 170.0);
        assert_eq!(
            Launch::new(0.0, -40.0, f32::NAN, 0.0, 0.0, false).launch_deg(),
            -20.0
        );
        assert_eq!(
            Launch::new(0.0, 0.0, f32::NAN, 0.0, 0.0, false).exit_speed(),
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
        assert_eq!(LoadState::from_held(0), LoadState::None);
        assert_eq!(
            LoadState::from_held(1),
            LoadState::Building {
                fraction: 1.0 / 42.0
            }
        );
        assert_eq!(
            LoadState::from_held(41),
            LoadState::Building {
                fraction: 41.0 / 42.0
            }
        );
        assert_eq!(LoadState::from_held(42), LoadState::Full);
        assert_eq!(LoadState::from_held(77), LoadState::Full);
        assert_eq!(LoadState::from_held(78), LoadState::Stale { fade: 0.0 });
        assert_eq!(LoadState::from_held(102), LoadState::Stale { fade: 0.5 });
        assert_eq!(LoadState::from_held(126), LoadState::Stale { fade: 1.0 });
        assert_eq!(LoadState::from_held(500), LoadState::Stale { fade: 1.0 });
    }

    #[test]
    fn load_state_at_a_swing_uses_rule_steps_and_ignores_a_later_load() {
        assert_eq!(LoadState::at(500, None), LoadState::None);
        assert_eq!(LoadState::at(500, Some(500)), LoadState::None);
        assert_eq!(LoadState::at(500, Some(501)), LoadState::None);
        assert_eq!(LoadState::at(500, Some(450)), LoadState::Full);
        assert!(matches!(
            LoadState::at(500, Some(480)),
            LoadState::Building { .. }
        ));
        assert!(matches!(
            LoadState::at(500, Some(400)),
            LoadState::Stale { .. }
        ));
    }

    #[test]
    fn load_power_quality_and_timing_follow_the_state() {
        let building = LoadState::from_held(21);
        assert!((building.power() - 0.5).abs() < 1e-6);
        assert_eq!(building.quality(), Some(building.power()));
        assert_eq!(LoadState::Full.power(), 1.0);
        assert_eq!(LoadState::Full.quality(), Some(1.0));
        assert_eq!(LoadState::from_held(78).power(), 1.0);
        assert!((LoadState::from_held(102).power() - 0.75).abs() < 1e-6);
        assert!((LoadState::from_held(126).power() - 0.5).abs() < 1e-6);
        assert_eq!(LoadState::None.power(), 0.0);
        assert_eq!(LoadState::None.quality(), None);

        assert_eq!(LoadState::None.timing(), LoadTiming::None);
        assert_eq!(building.timing(), LoadTiming::Late);
        assert_eq!(LoadState::Full.timing(), LoadTiming::Full);
        assert_eq!(LoadState::from_held(90).timing(), LoadTiming::Early);
    }

    fn loaded_swing(pitch_number: u64, step: u64, load: LoadState, seed: u64) -> SwingResult {
        SwingResult::resolve_loaded(pitch_number, step, load, IDEAL, WINDOW, seed)
    }

    /// Held times that give a building or stale load: 1 to 41 steps, or 78 to 126.
    fn mistimed_load(rng: &mut HitRng) -> LoadState {
        let pick = (rng.uniform() * 89.0) as u64;
        LoadState::from_held(if pick < 41 { pick + 1 } else { pick - 41 + 78 })
    }

    /// A held time that gives a full load: 42 to 77 steps.
    fn full_load(rng: &mut HitRng) -> LoadState {
        LoadState::from_held(42 + (rng.uniform() * 36.0) as u64)
    }

    /// A contact step spread evenly across the ideal band (offsets -6 to +6).
    fn ideal_step(index: u64) -> u64 {
        IDEAL - 6 + index % 13
    }

    #[test]
    fn a_full_load_on_an_ideal_swing_is_a_sweet_spot_and_records_its_timing() {
        let sweet = loaded_swing(1, 75, LoadState::Full, 7);
        assert!(sweet.sweet_spot());
        assert_eq!(sweet.load_timing(), LoadTiming::Full);
        assert!(!loaded_swing(1, 80, LoadState::Full, 7).sweet_spot());
        assert!(!loaded_swing(1, 75, LoadState::from_held(10), 7).sweet_spot());
        assert_eq!(
            loaded_swing(1, 75, LoadState::from_held(10), 7).load_timing(),
            LoadTiming::Late
        );
        assert_eq!(
            loaded_swing(1, 75, LoadState::from_held(100), 7).load_timing(),
            LoadTiming::Early
        );
        let miss = loaded_swing(1, 99, LoadState::Full, 7);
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
                1 => full_load(&mut sampler),
                _ => mistimed_load(&mut sampler),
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
    fn a_full_load_on_well_timed_contact_goes_farther() {
        let mut sampler = HitRng::for_pitch(505, 0);
        let (mut loaded, mut unloaded) = (0.0, 0.0);
        for i in 0..200u64 {
            let step = ideal_step(i);
            let seed = 50_000 + i;
            loaded += loaded_swing(i % 10 + 1, step, full_load(&mut sampler), seed)
                .distance()
                .value();
            unloaded += swing(i % 10 + 1, step, seed).distance().value();
        }
        assert!(
            loaded >= 1.15 * unloaded,
            "full-load mean {} vs unloaded {}",
            loaded / 200.0,
            unloaded / 200.0
        );
    }

    #[test]
    fn a_mistimed_load_tops_or_pops_up_more_often() {
        let mut sampler = HitRng::for_pitch(606, 0);
        let (mut mistimed, mut unloaded) = (0u32, 0u32);
        let topped_or_popped = |result: &SwingResult| {
            u32::from(matches!(
                result.hit_type(),
                Some(HitType::Grounder | HitType::PopUp)
            ))
        };
        for i in 0..400u64 {
            let step = random_step(&mut sampler);
            let seed = 60_000 + i;
            let load = mistimed_load(&mut sampler);
            mistimed += topped_or_popped(&loaded_swing(i % 10 + 1, step, load, seed));
            unloaded += topped_or_popped(&swing(i % 10 + 1, step, seed));
        }
        assert!(
            mistimed * 2 >= unloaded * 3,
            "mistimed load {mistimed} grounders and pop-ups vs unloaded {unloaded}"
        );
    }

    #[test]
    fn sweet_spots_go_farthest_and_stay_fair_liners_and_flies() {
        let mut sampler = HitRng::for_pitch(707, 0);
        let mean = |results: &[SwingResult]| {
            results.iter().map(|r| r.distance().value()).sum::<f32>() / results.len() as f32
        };
        let (mut sweet, mut unloaded, mut mistimed, mut perfect) = (vec![], vec![], vec![], vec![]);
        for i in 0..200u64 {
            let (pitch, step, seed) = (i % 10 + 1, ideal_step(i), 70_000 + i);
            sweet.push(loaded_swing(pitch, step, full_load(&mut sampler), seed));
            unloaded.push(swing(pitch, step, seed));
            mistimed.push(loaded_swing(pitch, step, mistimed_load(&mut sampler), seed));
            perfect.push(swing(pitch, IDEAL - 2 + i % 5, seed));
        }
        assert!(sweet.iter().all(|r| r.sweet_spot()));
        let sweet_mean = mean(&sweet);
        for (kind, results) in [
            ("unloaded ideal", &unloaded),
            ("mistimed-load ideal", &mistimed),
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
        let sweet = home_runs_per_round(901, full_load);
        let unloaded = home_runs_per_round(902, |_| LoadState::None);
        let mistimed = home_runs_per_round(903, mistimed_load);
        assert!(
            (6.0..=10.0).contains(&sweet),
            "sweet spot {sweet} per round"
        );
        assert!(
            (3.0..=7.0).contains(&unloaded),
            "unloaded ideal {unloaded} per round"
        );
        assert!(
            unloaded <= mistimed && mistimed <= sweet,
            "mistimed load {mistimed} per round, not between {unloaded} and {sweet}"
        );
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
        for held in [0u64, 10, 21, 32, 41, 42, 60, 77, 78, 90, 102, 126] {
            let n = 1_300u64;
            let load = LoadState::from_held(held);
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
}
