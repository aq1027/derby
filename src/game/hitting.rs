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

use super::ball_flight;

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

// --- Launch angle (research R3, R6) ---

/// Unloaded mean launch angle in degrees above horizontal.
pub const LAUNCH_MEAN_DEG: f32 = 30.0;
/// Drop in mean launch angle, in degrees, at full load power.
pub const LOAD_LAUNCH_DROP_DEG: f32 = 10.0;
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

// --- Load timeline, in fixed rule steps at 120 Hz (research R6) ---

/// Steps of holding the load before it is full (0.35 s).
pub const LOAD_FULL_STEPS: u64 = 42;
/// Steps a full load stays full before it goes stale (0.30 s).
pub const LOAD_HOLD_STEPS: u64 = 36;
/// Steps over which a stale load fades from power 1 to 0.5 (0.40 s).
pub const LOAD_FADE_STEPS: u64 = 48;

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

// --- Grounders (research R5, clarification 2) ---

/// Vertical speed kept on each bounce.
pub const GROUND_RESTITUTION: f32 = 0.4;
/// Horizontal speed kept on each bounce.
pub const GROUND_KEEP: f32 = 0.75;
/// Rolling deceleration in feet per second squared.
pub const ROLL_DECEL: f32 = 45.0;
/// Hard stop: no grounder is scored beyond this distance in feet.
pub const GROUNDER_MAX_FEET: f32 = 180.0;

// --- Field (unchanged from spec 001) ---

/// Fence distance in feet, a circle around home plate.
pub const FENCE_FEET: f32 = ball_flight::DEFAULT_FENCE_DISTANCE_FEET;
/// Fence height in feet; a ball crossing above it in fair territory is a home run.
pub const FENCE_HEIGHT_FEET: f32 = ball_flight::HOME_RUN_HEIGHT_FEET;
