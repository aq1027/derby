use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::game::pitching::{Difficulty, Hand, MatchUp};

pub const SETTINGS_SCHEMA_VERSION: u32 = 10;
pub const SETTINGS_STORAGE_KEY: &str = "derby.settings";
/// Playback gain at 100% volume; 50% equals the spec 001 linear gain of 0.1.
const MAX_PLAYBACK_GAIN: f32 = 0.2;
const DEFAULT_VOLUME_PERCENT: u8 = 50;
const VOLUME_STEP_PERCENT: u8 = 10;

/// Interface theme; serialized as lowercase strings.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeId {
    #[default]
    Ballpark,
    Broadcast,
    Minimal,
    Arcade,
}

impl ThemeId {
    /// Stepper order; Left/Right wrap around.
    pub const ALL: [ThemeId; 4] = [
        ThemeId::Ballpark,
        ThemeId::Broadcast,
        ThemeId::Minimal,
        ThemeId::Arcade,
    ];

    pub fn display_name(self) -> &'static str {
        match self {
            ThemeId::Ballpark => "Ballpark Scoreboard",
            ThemeId::Broadcast => "TV Broadcast",
            ThemeId::Minimal => "Clean Minimal",
            ThemeId::Arcade => "Retro Arcade",
        }
    }

    pub fn storage_name(self) -> &'static str {
        match self {
            ThemeId::Ballpark => "ballpark",
            ThemeId::Broadcast => "broadcast",
            ThemeId::Minimal => "minimal",
            ThemeId::Arcade => "arcade",
        }
    }

    fn from_storage_name(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|theme| theme.storage_name() == name)
    }

    pub fn stepped(self, direction: i32) -> Self {
        step_wrapping(&Self::ALL, self, direction)
    }
}

/// Interface size multiplier on top of the viewport-derived `UiScale`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UiSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl UiSize {
    pub const ALL: [UiSize; 3] = [UiSize::Small, UiSize::Medium, UiSize::Large];

    pub fn factor(self) -> f32 {
        match self {
            UiSize::Small => 0.85,
            UiSize::Medium => 1.0,
            UiSize::Large => 1.2,
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            UiSize::Small => "Small",
            UiSize::Medium => "Medium",
            UiSize::Large => "Large",
        }
    }

    fn from_storage_name(name: &str) -> Option<Self> {
        match name {
            "small" => Some(UiSize::Small),
            "medium" => Some(UiSize::Medium),
            "large" => Some(UiSize::Large),
            _ => None,
        }
    }

    pub fn stepped(self, direction: i32) -> Self {
        step_wrapping(&Self::ALL, self, direction)
    }
}

/// The gameplay camera (spec 005); serialized as lowercase strings.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CameraView {
    /// Perspective view from low behind home plate, with the hit follow.
    #[default]
    Plate,
    /// The orthographic side view from specs 001-004, unchanged.
    Side,
}

impl CameraView {
    /// The other view, for the C key. The Camera row steps through the plate view's heights too.
    pub fn next(self) -> Self {
        match self {
            CameraView::Plate => CameraView::Side,
            CameraView::Side => CameraView::Plate,
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            CameraView::Plate => "Plate view",
            CameraView::Side => "Side view",
        }
    }

    fn from_storage_name(name: &str) -> Option<Self> {
        match name {
            "plate" => Some(CameraView::Plate),
            "side" => Some(CameraView::Side),
            _ => None,
        }
    }
}

/// How high the plate view's camera sits (spec 009); serialized as lowercase strings. Its eye and aim
/// for each height are in `plate_view.rs`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CameraHeight {
    /// The view of v0.2.0, from about the batter's eye height.
    High,
    #[default]
    Middle,
    /// Level with the middle of the strike zone.
    Low,
}

impl CameraHeight {
    /// Stepper order; the H key wraps around.
    pub const ALL: [CameraHeight; 3] =
        [CameraHeight::High, CameraHeight::Middle, CameraHeight::Low];

    /// The height the H key steps to.
    pub fn next(self) -> Self {
        step_wrapping(&Self::ALL, self, 1)
    }

    /// The plate view at this height, as the Camera row names it.
    pub fn display_name(self) -> &'static str {
        match self {
            CameraHeight::High => "Plate, high",
            CameraHeight::Middle => "Plate, middle",
            CameraHeight::Low => "Plate, low",
        }
    }

    pub fn storage_name(self) -> &'static str {
        match self {
            CameraHeight::High => "high",
            CameraHeight::Middle => "middle",
            CameraHeight::Low => "low",
        }
    }

    fn from_storage_name(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|height| height.storage_name() == name)
    }
}

/// How fast a hit is shown flying (spec 010); serialized as lowercase strings. Only for watching: the
/// hit, its distance and its points are the same. The speeds are in `app.rs`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BallFlight {
    /// Off the bat fast, then a long glide.
    #[default]
    Natural,
    /// A shorter glide.
    Quick,
    /// No glide: the speed of v0.3.0 all the way.
    Turbo,
}

impl BallFlight {
    /// Stepper order, slowest first; Left/Right wrap around.
    pub const ALL: [BallFlight; 3] = [BallFlight::Natural, BallFlight::Quick, BallFlight::Turbo];

    pub fn display_name(self) -> &'static str {
        match self {
            BallFlight::Natural => "Natural",
            BallFlight::Quick => "Quick",
            BallFlight::Turbo => "Turbo",
        }
    }

    fn from_storage_name(name: &str) -> Option<Self> {
        match name {
            "natural" => Some(BallFlight::Natural),
            "quick" => Some(BallFlight::Quick),
            "turbo" => Some(BallFlight::Turbo),
            _ => None,
        }
    }

    pub fn stepped(self, direction: i32) -> Self {
        step_wrapping(&Self::ALL, self, direction)
    }
}

/// Which half of the screen loads on a touch screen (spec 006); the other half swings.
/// Serialized as `"left_loads"` or `"right_loads"`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TouchZones {
    /// The left half loads and the right half swings.
    #[default]
    LeftLoads,
    /// The right half loads and the left half swings.
    RightLoads,
}

impl TouchZones {
    /// The other side: either Settings arrow flips it, like the camera.
    pub fn next(self) -> Self {
        match self {
            TouchZones::LeftLoads => TouchZones::RightLoads,
            TouchZones::RightLoads => TouchZones::LeftLoads,
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            TouchZones::LeftLoads => "Left loads",
            TouchZones::RightLoads => "Right loads",
        }
    }

    fn from_storage_name(name: &str) -> Option<Self> {
        match name {
            "left_loads" => Some(TouchZones::LeftLoads),
            "right_loads" => Some(TouchZones::RightLoads),
            _ => None,
        }
    }
}

/// What the batter's bat is made of (spec 012); serialized as lowercase strings. Only how the bat
/// looks and sounds: every bat hits the same.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BatMaterial {
    #[default]
    Wood,
    Aluminum,
}

impl BatMaterial {
    /// Stepper order; Left/Right wrap around.
    pub const ALL: [BatMaterial; 2] = [BatMaterial::Wood, BatMaterial::Aluminum];

    pub fn display_name(self) -> &'static str {
        match self {
            BatMaterial::Wood => "Wood",
            BatMaterial::Aluminum => "Aluminum",
        }
    }

    fn from_storage_name(name: &str) -> Option<Self> {
        match name {
            "wood" => Some(BatMaterial::Wood),
            "aluminum" => Some(BatMaterial::Aluminum),
            _ => None,
        }
    }

    pub fn stepped(self, direction: i32) -> Self {
        step_wrapping(&Self::ALL, self, direction)
    }
}

/// A wood bat's color (spec 012); serialized as lowercase strings.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WoodColor {
    #[default]
    Natural,
    Brown,
    Cherry,
    Mahogany,
    Walnut,
    Black,
}

impl WoodColor {
    /// In the order of spec 012's `data-model.md`.
    pub const ALL: [WoodColor; 6] = [
        WoodColor::Natural,
        WoodColor::Brown,
        WoodColor::Cherry,
        WoodColor::Mahogany,
        WoodColor::Walnut,
        WoodColor::Black,
    ];

    pub fn display_name(self) -> &'static str {
        match self {
            WoodColor::Natural => "Natural",
            WoodColor::Brown => "Brown",
            WoodColor::Cherry => "Cherry",
            WoodColor::Mahogany => "Mahogany",
            WoodColor::Walnut => "Walnut",
            WoodColor::Black => "Black",
        }
    }

    pub fn stepped(self, direction: i32) -> Self {
        step_wrapping(&Self::ALL, self, direction)
    }

    fn from_storage_name(name: &str) -> Option<Self> {
        match name {
            "natural" => Some(WoodColor::Natural),
            "brown" => Some(WoodColor::Brown),
            "cherry" => Some(WoodColor::Cherry),
            "mahogany" => Some(WoodColor::Mahogany),
            "walnut" => Some(WoodColor::Walnut),
            "black" => Some(WoodColor::Black),
            _ => None,
        }
    }
}

/// An aluminum bat's barrel color (spec 012); serialized as lowercase strings. The grip is black.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AluminumColor {
    #[default]
    Silver,
    Black,
    Blue,
    Red,
}

impl AluminumColor {
    /// In the order of spec 012's `data-model.md`.
    pub const ALL: [AluminumColor; 4] = [
        AluminumColor::Silver,
        AluminumColor::Black,
        AluminumColor::Blue,
        AluminumColor::Red,
    ];

    pub fn display_name(self) -> &'static str {
        match self {
            AluminumColor::Silver => "Silver",
            AluminumColor::Black => "Black",
            AluminumColor::Blue => "Blue",
            AluminumColor::Red => "Red",
        }
    }

    pub fn stepped(self, direction: i32) -> Self {
        step_wrapping(&Self::ALL, self, direction)
    }

    fn from_storage_name(name: &str) -> Option<Self> {
        match name {
            "silver" => Some(AluminumColor::Silver),
            "black" => Some(AluminumColor::Black),
            "blue" => Some(AluminumColor::Blue),
            "red" => Some(AluminumColor::Red),
            _ => None,
        }
    }
}

/// How an aluminum bat is built (spec 012); serialized as `"one_piece"` or `"two_piece"`. A wood bat
/// is always one piece.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AluminumShape {
    #[default]
    OnePiece,
    /// With a lip where the barrel meets the handle.
    TwoPiece,
}

impl AluminumShape {
    pub const ALL: [AluminumShape; 2] = [AluminumShape::OnePiece, AluminumShape::TwoPiece];

    pub fn display_name(self) -> &'static str {
        match self {
            AluminumShape::OnePiece => "One-piece",
            AluminumShape::TwoPiece => "Two-piece",
        }
    }

    pub fn stepped(self, direction: i32) -> Self {
        step_wrapping(&Self::ALL, self, direction)
    }

    fn from_storage_name(name: &str) -> Option<Self> {
        match name {
            "one_piece" => Some(AluminumShape::OnePiece),
            "two_piece" => Some(AluminumShape::TwoPiece),
            _ => None,
        }
    }
}

/// The batter's team color (spec 013): the helmet, the jersey and the socks; serialized as lowercase
/// strings. The other team wears red, or blue against red.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TeamColor {
    #[default]
    Blue,
    Red,
    Green,
    Purple,
    Orange,
    Black,
}

impl TeamColor {
    /// In the order of spec 013's `data-model.md`.
    pub const ALL: [TeamColor; 6] = [
        TeamColor::Blue,
        TeamColor::Red,
        TeamColor::Green,
        TeamColor::Purple,
        TeamColor::Orange,
        TeamColor::Black,
    ];

    pub fn display_name(self) -> &'static str {
        match self {
            TeamColor::Blue => "Blue",
            TeamColor::Red => "Red",
            TeamColor::Green => "Green",
            TeamColor::Purple => "Purple",
            TeamColor::Orange => "Orange",
            TeamColor::Black => "Black",
        }
    }

    pub fn stepped(self, direction: i32) -> Self {
        step_wrapping(&Self::ALL, self, direction)
    }

    fn from_storage_name(name: &str) -> Option<Self> {
        match name {
            "blue" => Some(TeamColor::Blue),
            "red" => Some(TeamColor::Red),
            "green" => Some(TeamColor::Green),
            "purple" => Some(TeamColor::Purple),
            "orange" => Some(TeamColor::Orange),
            "black" => Some(TeamColor::Black),
            _ => None,
        }
    }
}

/// The batter's skin tone (spec 013), from light to dark; serialized as lowercase strings.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SkinTone {
    Fair,
    #[default]
    Light,
    Tan,
    Brown,
    Dark,
}

impl SkinTone {
    /// In the order of spec 013's `data-model.md`.
    pub const ALL: [SkinTone; 5] = [
        SkinTone::Fair,
        SkinTone::Light,
        SkinTone::Tan,
        SkinTone::Brown,
        SkinTone::Dark,
    ];

    pub fn display_name(self) -> &'static str {
        match self {
            SkinTone::Fair => "Fair",
            SkinTone::Light => "Light",
            SkinTone::Tan => "Tan",
            SkinTone::Brown => "Brown",
            SkinTone::Dark => "Dark",
        }
    }

    pub fn stepped(self, direction: i32) -> Self {
        step_wrapping(&Self::ALL, self, direction)
    }

    fn from_storage_name(name: &str) -> Option<Self> {
        match name {
            "fair" => Some(SkinTone::Fair),
            "light" => Some(SkinTone::Light),
            "tan" => Some(SkinTone::Tan),
            "brown" => Some(SkinTone::Brown),
            "dark" => Some(SkinTone::Dark),
            _ => None,
        }
    }
}

fn step_wrapping<T: Copy + PartialEq>(values: &[T], current: T, direction: i32) -> T {
    let len = values.len() as i32;
    let index = values
        .iter()
        .position(|value| *value == current)
        .unwrap_or(0) as i32;
    values[(index + direction.signum()).rem_euclid(len) as usize]
}

/// Player settings, schema version 10 (spec 002's `contracts/settings-storage.md`, extended by
/// spec 005's `contracts/camera-setting.md`, spec 006's `contracts/touch-ui.md`, spec 008's
/// `contracts/round-and-modes.md`, spec 009's `contracts/camera-height.md`, spec 010's
/// `contracts/glide.md`, spec 011's `contracts/settings-rows.md`, spec 012's
/// `contracts/customization-tab.md` and spec 013's `contracts/team-and-skin.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Resource, Serialize)]
pub struct PlayerSettings {
    pub schema_version: u32,
    /// `false` means muted; kept from version 1.
    pub sound_enabled: bool,
    /// `None` follows the system reduced-motion preference; `Some` is the player's override.
    pub reduced_motion: Option<bool>,
    pub theme: ThemeId,
    /// 0-100 in steps of 10.
    pub volume_percent: u8,
    pub ui_size: UiSize,
    /// Ignored (treated as off) while reduced motion is effective.
    pub camera_shake: bool,
    /// Hides the post-swing timing meter only; the callout label stays.
    pub timing_meter: bool,
    /// The gameplay camera; versions 1 and 2 load as the plate view.
    pub camera_view: CameraView,
    /// How high the plate view sits, kept while the side view is on; versions 1 to 5 load as Middle.
    pub camera_height: CameraHeight,
    /// How fast a hit is shown flying; versions 1 to 6 load as Natural.
    pub ball_flight: BallFlight,
    /// Which half loads on a touch screen; versions 1 to 3 load as left loads.
    pub touch_zones: TouchZones,
    /// The mode the next round is played in, picked on the title; versions 1 to 4 load as Starter.
    #[serde(serialize_with = "serialize_difficulty")]
    pub difficulty: Difficulty,
    /// The batter's hand for the next round; versions 1 to 7 load as right.
    #[serde(serialize_with = "serialize_hand")]
    pub batter_hand: Hand,
    /// The pitcher's hand for the next round; versions 1 to 7 load as right.
    #[serde(serialize_with = "serialize_hand")]
    pub pitcher_hand: Hand,
    /// The bat in the batter's hands, in the round in progress too; versions 1 to 8 load as wood.
    pub bat: BatMaterial,
    /// The wood bat's color, kept while the bat is aluminum; versions 1 to 8 load as Natural.
    pub wood_color: WoodColor,
    /// The aluminum bat's color, kept while the bat is wood; versions 1 to 8 load as Silver.
    pub aluminum_color: AluminumColor,
    /// The aluminum bat's shape, kept while the bat is wood; versions 1 to 8 load as one-piece.
    pub aluminum_shape: AluminumShape,
    /// The batter's team color, in the round in progress too; versions 1 to 9 load as Blue.
    pub team_color: TeamColor,
    /// The batter's skin tone, in the round in progress too; versions 1 to 9 load as Light.
    pub skin_tone: SkinTone,
}

impl Default for PlayerSettings {
    fn default() -> Self {
        Self {
            schema_version: SETTINGS_SCHEMA_VERSION,
            sound_enabled: true,
            reduced_motion: None,
            theme: ThemeId::Ballpark,
            volume_percent: DEFAULT_VOLUME_PERCENT,
            ui_size: UiSize::Medium,
            camera_shake: true,
            timing_meter: true,
            camera_view: CameraView::Plate,
            camera_height: CameraHeight::Middle,
            ball_flight: BallFlight::Natural,
            touch_zones: TouchZones::LeftLoads,
            difficulty: Difficulty::Starter,
            batter_hand: Hand::Right,
            pitcher_hand: Hand::Right,
            bat: BatMaterial::Wood,
            wood_color: WoodColor::Natural,
            aluminum_color: AluminumColor::Silver,
            aluminum_shape: AluminumShape::OnePiece,
            team_color: TeamColor::Blue,
            skin_tone: SkinTone::Light,
        }
    }
}

impl PlayerSettings {
    /// Reads versions 1 to 10; unknown versions and malformed JSON give defaults, and a single
    /// invalid field from version 2 on falls back to its own default.
    pub fn from_storage_value(raw: Option<&str>) -> Self {
        let defaults = Self::default();
        let Some(value) = raw.and_then(|raw| serde_json::from_str::<serde_json::Value>(raw).ok())
        else {
            return defaults;
        };
        let Some(fields) = value.as_object() else {
            return defaults;
        };
        let version = fields
            .get("schema_version")
            .and_then(serde_json::Value::as_u64);
        if !matches!(version, Some(1..=10)) {
            return defaults;
        }

        let bool_field = |name: &str, default: bool| {
            fields
                .get(name)
                .and_then(serde_json::Value::as_bool)
                .unwrap_or(default)
        };
        let mut settings = Self {
            sound_enabled: bool_field("sound_enabled", defaults.sound_enabled),
            reduced_motion: fields
                .get("reduced_motion")
                .and_then(serde_json::Value::as_bool),
            ..defaults
        };
        let text_field = |name: &str| fields.get(name).and_then(serde_json::Value::as_str);
        if matches!(version, Some(2..=10)) {
            settings.theme = text_field("theme")
                .and_then(ThemeId::from_storage_name)
                .unwrap_or(defaults.theme);
            settings.ui_size = text_field("ui_size")
                .and_then(UiSize::from_storage_name)
                .unwrap_or(defaults.ui_size);
            settings.volume_percent = fields
                .get("volume_percent")
                .and_then(serde_json::Value::as_f64)
                .map_or(defaults.volume_percent, normalize_volume);
            settings.camera_shake = bool_field("camera_shake", defaults.camera_shake);
            settings.timing_meter = bool_field("timing_meter", defaults.timing_meter);
        }
        if matches!(version, Some(3..=10)) {
            settings.camera_view = text_field("camera_view")
                .and_then(CameraView::from_storage_name)
                .unwrap_or(defaults.camera_view);
        }
        if matches!(version, Some(4..=10)) {
            settings.touch_zones = text_field("touch_zones")
                .and_then(TouchZones::from_storage_name)
                .unwrap_or(defaults.touch_zones);
        }
        if matches!(version, Some(5..=10)) {
            settings.difficulty = text_field("difficulty")
                .and_then(difficulty_from_storage_name)
                .unwrap_or(defaults.difficulty);
        }
        if matches!(version, Some(6..=10)) {
            settings.camera_height = text_field("camera_height")
                .and_then(CameraHeight::from_storage_name)
                .unwrap_or(defaults.camera_height);
        }
        if matches!(version, Some(7..=10)) {
            settings.ball_flight = text_field("ball_flight")
                .and_then(BallFlight::from_storage_name)
                .unwrap_or(defaults.ball_flight);
        }
        if matches!(version, Some(8..=10)) {
            settings.batter_hand = text_field("batter_hand")
                .and_then(hand_from_storage_name)
                .unwrap_or(defaults.batter_hand);
            settings.pitcher_hand = text_field("pitcher_hand")
                .and_then(hand_from_storage_name)
                .unwrap_or(defaults.pitcher_hand);
        }
        if matches!(version, Some(9 | 10)) {
            settings.bat = text_field("bat")
                .and_then(BatMaterial::from_storage_name)
                .unwrap_or(defaults.bat);
            settings.wood_color = text_field("wood_color")
                .and_then(WoodColor::from_storage_name)
                .unwrap_or(defaults.wood_color);
            settings.aluminum_color = text_field("aluminum_color")
                .and_then(AluminumColor::from_storage_name)
                .unwrap_or(defaults.aluminum_color);
            settings.aluminum_shape = text_field("aluminum_shape")
                .and_then(AluminumShape::from_storage_name)
                .unwrap_or(defaults.aluminum_shape);
        }
        if version == Some(10) {
            settings.team_color = text_field("team_color")
                .and_then(TeamColor::from_storage_name)
                .unwrap_or(defaults.team_color);
            settings.skin_tone = text_field("skin_tone")
                .and_then(SkinTone::from_storage_name)
                .unwrap_or(defaults.skin_tone);
        }
        settings
    }

    pub fn to_storage_value(&self) -> String {
        serde_json::to_string(&Self {
            schema_version: SETTINGS_SCHEMA_VERSION,
            ..*self
        })
        .unwrap_or_default()
    }

    pub fn effective_reduced_motion(&self, system_prefers_reduced_motion: bool) -> bool {
        self.reduced_motion.unwrap_or(system_prefers_reduced_motion)
    }

    pub fn effective_camera_shake(&self, system_prefers_reduced_motion: bool) -> bool {
        self.camera_shake && !self.effective_reduced_motion(system_prefers_reduced_motion)
    }

    pub fn is_muted(&self) -> bool {
        !self.sound_enabled
    }

    /// Linear playback gain; zero when muted.
    pub fn playback_gain(&self) -> f32 {
        if self.sound_enabled {
            MAX_PLAYBACK_GAIN * f32::from(self.volume_percent) / 100.0
        } else {
            0.0
        }
    }

    pub fn toggle_mute(&mut self) {
        if self.is_muted() || self.volume_percent == 0 {
            self.sound_enabled = true;
            if self.volume_percent == 0 {
                self.volume_percent = DEFAULT_VOLUME_PERCENT;
            }
        } else {
            self.sound_enabled = false;
        }
    }

    /// Steps volume by one 10% increment, clamped to 0-100 (no wrap-around).
    pub fn step_volume(&mut self, direction: i32) {
        let stepped =
            i32::from(self.volume_percent) + direction.signum() * i32::from(VOLUME_STEP_PERCENT);
        self.volume_percent = stepped.clamp(0, 100) as u8;
    }

    /// Flips reduced motion relative to its effective value (the V shortcut).
    pub fn toggle_reduced_motion(&mut self, system_prefers_reduced_motion: bool) {
        self.reduced_motion = Some(!self.effective_reduced_motion(system_prefers_reduced_motion));
    }

    /// Cycles Follow system, On, Off with wrap-around.
    pub fn step_reduced_motion(&mut self, direction: i32) {
        self.reduced_motion = step_wrapping(
            &[None, Some(true), Some(false)],
            self.reduced_motion,
            direction,
        );
    }

    /// Steps the Camera row: the plate view at each height, then the side view, wrapping. The side
    /// view leaves the height as it was, for C to go back to.
    pub fn step_camera(&mut self, direction: i32) {
        const CHOICES: [Option<CameraHeight>; 4] = [
            Some(CameraHeight::High),
            Some(CameraHeight::Middle),
            Some(CameraHeight::Low),
            None,
        ];
        let current = (self.camera_view == CameraView::Plate).then_some(self.camera_height);
        match step_wrapping(&CHOICES, current, direction) {
            Some(height) => {
                self.camera_view = CameraView::Plate;
                self.camera_height = height;
            }
            None => self.camera_view = CameraView::Side,
        }
    }

    /// The Camera row's choice in words.
    pub fn camera_name(&self) -> &'static str {
        match self.camera_view {
            CameraView::Plate => self.camera_height.display_name(),
            CameraView::Side => self.camera_view.display_name(),
        }
    }

    /// The match-up a round started now would be played in.
    pub fn match_up(&self) -> MatchUp {
        MatchUp {
            batter: self.batter_hand,
            pitcher: self.pitcher_hand,
        }
    }

    /// Resets every row of the Settings screen. The difficulty is picked on the title, so it stays.
    pub fn restore_defaults(&mut self) {
        *self = Self {
            schema_version: self.schema_version,
            difficulty: self.difficulty,
            ..Self::default()
        };
    }
}

/// The name a mode is saved under, in the settings and in its best score's key.
fn difficulty_storage_name(difficulty: Difficulty) -> &'static str {
    match difficulty {
        Difficulty::Starter => "starter",
        Difficulty::Medium => "medium",
        Difficulty::Hard => "hard",
    }
}

fn difficulty_from_storage_name(name: &str) -> Option<Difficulty> {
    Difficulty::ALL
        .into_iter()
        .find(|&difficulty| difficulty_storage_name(difficulty) == name)
}

fn serialize_difficulty<S: serde::Serializer>(
    difficulty: &Difficulty,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(difficulty_storage_name(*difficulty))
}

/// The name a hand is saved under.
fn hand_storage_name(hand: Hand) -> &'static str {
    match hand {
        Hand::Right => "right",
        Hand::Left => "left",
    }
}

fn hand_from_storage_name(name: &str) -> Option<Hand> {
    Hand::ALL
        .into_iter()
        .find(|&hand| hand_storage_name(hand) == name)
}

fn serialize_hand<S: serde::Serializer>(hand: &Hand, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(hand_storage_name(*hand))
}

fn normalize_volume(raw: f64) -> u8 {
    if !raw.is_finite() {
        return DEFAULT_VOLUME_PERCENT;
    }
    let step = f64::from(VOLUME_STEP_PERCENT);
    ((raw / step).round() * step).clamp(0.0, 100.0) as u8
}

pub const RECORD_SCHEMA_VERSION: u32 = 1;
const MAX_HOME_RUNS: u32 = 10;

/// Where a mode's best score is saved. Bests from before the real fence (spec 014 FR-009) stay under
/// `derby.record`, `derby.record.medium` and `derby.record.hard`, which are not read or written.
pub fn record_key(difficulty: Difficulty) -> &'static str {
    match difficulty {
        Difficulty::Starter => "derby.record.park",
        Difficulty::Medium => "derby.record.park.medium",
        Difficulty::Hard => "derby.record.park.hard",
    }
}

/// Best completed round in one mode on this device.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LocalRecord {
    pub schema_version: u32,
    pub score: u32,
    pub home_runs: u32,
    pub longest_hit: f32,
}

impl LocalRecord {
    pub fn new(score: u32, home_runs: u32, longest_hit: f32) -> Option<Self> {
        Some(Self {
            schema_version: RECORD_SCHEMA_VERSION,
            score,
            home_runs,
            longest_hit,
        })
        .filter(Self::is_valid)
    }

    fn is_valid(&self) -> bool {
        self.schema_version == RECORD_SCHEMA_VERSION
            && self.home_runs <= MAX_HOME_RUNS
            && self.longest_hit.is_finite()
            && self.longest_hit >= 0.0
    }

    pub fn from_storage_value(raw: Option<&str>) -> Option<Self> {
        raw.and_then(|value| serde_json::from_str::<Self>(value).ok())
            .filter(Self::is_valid)
    }

    pub fn to_storage_value(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    /// Higher score wins; ties go to more home runs, then the longer hit.
    pub fn outranks(&self, other: &Self) -> bool {
        (self.score, self.home_runs)
            .cmp(&(other.score, other.home_runs))
            .then(self.longest_hit.total_cmp(&other.longest_hit))
            .is_gt()
    }
}

/// The best round of each mode.
#[derive(Debug, Clone, Copy, Default, PartialEq, Resource)]
pub struct LocalBest {
    /// In `Difficulty::ALL` order.
    records: [Option<LocalRecord>; Difficulty::ALL.len()],
}

impl LocalBest {
    /// Reads every mode's best with `read`, which returns the value saved under a key. A missing or
    /// damaged one leaves that mode without a best.
    fn load(read: impl Fn(&str) -> Option<String>) -> Self {
        Self {
            records: Difficulty::ALL.map(|difficulty| {
                LocalRecord::from_storage_value(read(record_key(difficulty)).as_deref())
            }),
        }
    }

    pub fn record(&self, difficulty: Difficulty) -> Option<LocalRecord> {
        self.records[difficulty as usize]
    }

    /// Submits a completed round; returns `true` when it becomes its mode's new local best.
    pub fn submit(&mut self, difficulty: Difficulty, candidate: LocalRecord) -> bool {
        let best = &mut self.records[difficulty as usize];
        let is_new = best.is_none_or(|current| candidate.outranks(&current));
        if is_new {
            *best = Some(candidate);
        }
        is_new
    }
}

/// The records that differ from what is `saved`, each with its key.
fn records_to_save(
    saved: &LocalBest,
    best: &LocalBest,
) -> impl Iterator<Item = (&'static str, LocalRecord)> {
    Difficulty::ALL
        .into_iter()
        .filter(|&difficulty| best.record(difficulty) != saved.record(difficulty))
        .filter_map(|difficulty| Some((record_key(difficulty), best.record(difficulty)?)))
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Resource)]
pub struct SystemMotionPreference {
    pub prefers_reduced_motion: bool,
}

/// Whether browser storage can be used this session. When it cannot, the best score is not
/// shown, because it would vanish on reload (spec edge case).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Resource)]
pub struct StorageStatus {
    pub available: bool,
}

impl Default for StorageStatus {
    fn default() -> Self {
        Self { available: true }
    }
}

pub struct PersistencePlugin;

impl Plugin for PersistencePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(PlayerSettings::from_storage_value(
            storage::read(SETTINGS_STORAGE_KEY).as_deref(),
        ));
        app.insert_resource(StorageStatus {
            available: storage::available(),
        });
        app.insert_resource(SystemMotionPreference {
            prefers_reduced_motion: storage::system_prefers_reduced_motion(),
        });
        app.insert_resource(LocalBest::load(storage::read));
        app.add_systems(Update, (save_changed_settings, save_changed_record));
    }
}

// Storage failures are ignored so persistence never blocks gameplay.
fn save_changed_settings(settings: Res<PlayerSettings>) {
    if settings.is_changed() && !settings.is_added() {
        let _ = storage::write(SETTINGS_STORAGE_KEY, &settings.to_storage_value());
    }
}

fn save_changed_record(best: Res<LocalBest>, mut saved: Local<LocalBest>) {
    if !best.is_changed() {
        return;
    }
    // What was just loaded is already saved.
    if !best.is_added() {
        for (key, record) in records_to_save(&saved, &best) {
            let _ = storage::write(key, &record.to_storage_value());
        }
    }
    *saved = *best;
}

#[cfg(target_arch = "wasm32")]
mod storage {
    fn local_storage() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok().flatten()
    }

    pub fn available() -> bool {
        local_storage().is_some()
    }

    pub fn read(key: &str) -> Option<String> {
        local_storage()?.get_item(key).ok().flatten()
    }

    pub fn write(key: &str, value: &str) -> bool {
        local_storage().is_some_and(|storage| storage.set_item(key, value).is_ok())
    }

    pub fn system_prefers_reduced_motion() -> bool {
        web_sys::window()
            .and_then(|window| {
                window
                    .match_media("(prefers-reduced-motion: reduce)")
                    .ok()
                    .flatten()
            })
            .is_some_and(|query| query.matches())
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod storage {
    pub fn available() -> bool {
        false
    }

    pub fn read(_key: &str) -> Option<String> {
        None
    }

    pub fn write(_key: &str, _value: &str) -> bool {
        false
    }

    pub fn system_prefers_reduced_motion() -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::{
        AluminumColor, AluminumShape, BallFlight, BatMaterial, CameraHeight, CameraView, LocalBest,
        LocalRecord, PlayerSettings, RECORD_SCHEMA_VERSION, SETTINGS_SCHEMA_VERSION, SkinTone,
        TeamColor, ThemeId, TouchZones, UiSize, WoodColor, record_key, records_to_save,
    };
    use crate::game::pitching::{Difficulty, Hand};

    fn record(score: u32, home_runs: u32, longest_hit: f32) -> LocalRecord {
        LocalRecord::new(score, home_runs, longest_hit).expect("valid record")
    }

    #[test]
    fn local_record_round_trips_through_storage_value() {
        let stored = record(2400, 3, 422.5);

        let restored = LocalRecord::from_storage_value(Some(&stored.to_storage_value()));

        assert_eq!(restored, Some(stored));
    }

    #[test]
    fn malformed_or_invalid_record_storage_falls_back_to_no_record() {
        let wrong_version = format!(
            r#"{{"schema_version":{},"score":100,"home_runs":1,"longest_hit":350.0}}"#,
            RECORD_SCHEMA_VERSION + 1
        );
        let too_many_home_runs = format!(
            r#"{{"schema_version":{RECORD_SCHEMA_VERSION},"score":100,"home_runs":11,"longest_hit":350.0}}"#
        );
        let negative_distance = format!(
            r#"{{"schema_version":{RECORD_SCHEMA_VERSION},"score":100,"home_runs":1,"longest_hit":-1.0}}"#
        );

        for raw in [
            None,
            Some("not json"),
            Some("{}"),
            Some(wrong_version.as_str()),
            Some(too_many_home_runs.as_str()),
            Some(negative_distance.as_str()),
        ] {
            assert_eq!(LocalRecord::from_storage_value(raw), None, "{raw:?}");
        }
    }

    #[test]
    fn malformed_settings_storage_falls_back_to_defaults() {
        assert_eq!(
            PlayerSettings::from_storage_value(Some("{\"sound_enabled\":")),
            PlayerSettings::default()
        );
    }

    #[test]
    fn local_best_keeps_higher_score_and_breaks_ties() {
        let mut best = LocalBest::default();
        assert!(
            best.submit(Difficulty::Starter, record(0, 0, 0.0)),
            "first completed round sets a record"
        );
        assert!(best.submit(Difficulty::Starter, record(1000, 2, 300.0)));
        assert!(
            !best.submit(Difficulty::Starter, record(900, 5, 480.0)),
            "lower score never replaces"
        );
        assert!(
            !best.submit(Difficulty::Starter, record(1000, 2, 300.0)),
            "exact tie is not new"
        );
        assert!(
            best.submit(Difficulty::Starter, record(1000, 3, 250.0)),
            "tie uses more home runs"
        );
        assert!(
            best.submit(Difficulty::Starter, record(1000, 3, 260.0)),
            "then longer hit"
        );
        assert_eq!(
            best.record(Difficulty::Starter),
            Some(record(1000, 3, 260.0))
        );
    }

    #[test]
    fn settings_round_trip_through_storage_value() {
        let settings = PlayerSettings {
            schema_version: SETTINGS_SCHEMA_VERSION,
            sound_enabled: false,
            reduced_motion: Some(true),
            theme: ThemeId::Arcade,
            volume_percent: 70,
            ui_size: UiSize::Large,
            camera_shake: false,
            timing_meter: false,
            camera_view: CameraView::Side,
            camera_height: CameraHeight::Low,
            ball_flight: BallFlight::Turbo,
            touch_zones: TouchZones::RightLoads,
            difficulty: Difficulty::Medium,
            batter_hand: Hand::Left,
            pitcher_hand: Hand::Left,
            bat: BatMaterial::Aluminum,
            wood_color: WoodColor::Cherry,
            aluminum_color: AluminumColor::Blue,
            aluminum_shape: AluminumShape::TwoPiece,
            team_color: TeamColor::Purple,
            skin_tone: SkinTone::Brown,
        };

        let restored = PlayerSettings::from_storage_value(Some(&settings.to_storage_value()));

        assert_eq!(restored, settings);
        for camera_height in CameraHeight::ALL {
            let plate = PlayerSettings {
                camera_view: CameraView::Plate,
                camera_height,
                touch_zones: TouchZones::LeftLoads,
                ..settings
            };
            assert_eq!(
                PlayerSettings::from_storage_value(Some(&plate.to_storage_value())),
                plate
            );
        }
    }

    #[test]
    fn reduced_motion_override_wins_over_system_preference() {
        let follows_system = PlayerSettings::default();
        let forced_off = PlayerSettings {
            reduced_motion: Some(false),
            ..PlayerSettings::default()
        };

        assert!(follows_system.effective_reduced_motion(true));
        assert!(!forced_off.effective_reduced_motion(true));
    }

    fn stored(fields: &str) -> PlayerSettings {
        PlayerSettings::from_storage_value(Some(&format!(r#"{{"schema_version":2,{fields}}}"#)))
    }

    fn stored_v3(fields: &str) -> PlayerSettings {
        PlayerSettings::from_storage_value(Some(&format!(r#"{{"schema_version":3,{fields}}}"#)))
    }

    #[test]
    fn version_ten_is_written_with_every_field() {
        let value: serde_json::Value =
            serde_json::from_str(&PlayerSettings::default().to_storage_value()).unwrap();
        assert_eq!(
            value,
            serde_json::json!({
                "schema_version": 10,
                "sound_enabled": true,
                "reduced_motion": null,
                "theme": "ballpark",
                "volume_percent": 50,
                "ui_size": "medium",
                "camera_shake": true,
                "timing_meter": true,
                "camera_view": "plate",
                "camera_height": "middle",
                "ball_flight": "natural",
                "touch_zones": "left_loads",
                "difficulty": "starter",
                "batter_hand": "right",
                "pitcher_hand": "right",
                "bat": "wood",
                "wood_color": "natural",
                "aluminum_color": "silver",
                "aluminum_shape": "one_piece",
                "team_color": "blue",
                "skin_tone": "light"
            })
        );
    }

    #[test]
    fn spec_002_settings_keep_every_field_and_load_the_plate_view() {
        let migrated = PlayerSettings::from_storage_value(Some(
            r#"{"schema_version":2,"sound_enabled":false,"reduced_motion":false,
                "theme":"arcade","volume_percent":30,"ui_size":"large",
                "camera_shake":false,"timing_meter":false,"camera_view":"side"}"#,
        ));
        assert_eq!(
            migrated,
            PlayerSettings {
                sound_enabled: false,
                reduced_motion: Some(false),
                theme: ThemeId::Arcade,
                volume_percent: 30,
                ui_size: UiSize::Large,
                camera_shake: false,
                timing_meter: false,
                camera_view: CameraView::Plate,
                ..PlayerSettings::default()
            },
            "version 2 never had a camera choice, so a stray one is ignored"
        );
        assert_eq!(migrated.schema_version, 10, "always held and written as 10");
    }

    #[test]
    fn version_three_reads_the_camera_view_and_falls_back_on_its_own() {
        assert_eq!(
            stored_v3(r#""camera_view":"side""#).camera_view,
            CameraView::Side
        );
        assert_eq!(
            stored_v3(r#""camera_view":"plate""#).camera_view,
            CameraView::Plate
        );
        for invalid in [r#""catcher""#, r#""SIDE""#, "1", "null"] {
            let settings = stored_v3(&format!(r#""theme":"minimal","camera_view":{invalid}"#));
            assert_eq!(settings.camera_view, CameraView::Plate, "{invalid}");
            assert_eq!(settings.theme, ThemeId::Minimal, "{invalid}");
        }
        assert_eq!(
            stored_v3(r#""theme":"neon","camera_view":"side""#),
            PlayerSettings {
                camera_view: CameraView::Side,
                ..PlayerSettings::default()
            }
        );
    }

    fn stored_v4(fields: &str) -> PlayerSettings {
        PlayerSettings::from_storage_value(Some(&format!(r#"{{"schema_version":4,{fields}}}"#)))
    }

    #[test]
    fn version_four_reads_both_touch_zones_values() {
        assert_eq!(
            stored_v4(r#""touch_zones":"left_loads""#).touch_zones,
            TouchZones::LeftLoads
        );
        assert_eq!(
            stored_v4(r#""touch_zones":"right_loads""#).touch_zones,
            TouchZones::RightLoads
        );
        let full = PlayerSettings::from_storage_value(Some(
            r#"{"schema_version":4,"sound_enabled":false,"reduced_motion":true,
                "theme":"broadcast","volume_percent":80,"ui_size":"small",
                "camera_shake":false,"timing_meter":false,"camera_view":"side",
                "touch_zones":"right_loads"}"#,
        ));
        assert_eq!(
            full,
            PlayerSettings {
                sound_enabled: false,
                reduced_motion: Some(true),
                theme: ThemeId::Broadcast,
                volume_percent: 80,
                ui_size: UiSize::Small,
                camera_shake: false,
                timing_meter: false,
                camera_view: CameraView::Side,
                touch_zones: TouchZones::RightLoads,
                ..PlayerSettings::default()
            }
        );
    }

    #[test]
    fn versions_one_to_three_migrate_to_left_loads_and_keep_every_field() {
        let v1 = PlayerSettings::from_storage_value(Some(
            r#"{"schema_version":1,"sound_enabled":false,"reduced_motion":true,
                "touch_zones":"right_loads"}"#,
        ));
        assert_eq!(
            v1,
            PlayerSettings {
                sound_enabled: false,
                reduced_motion: Some(true),
                ..PlayerSettings::default()
            }
        );
        let v2 = stored(
            r#""sound_enabled":false,"theme":"arcade","volume_percent":30,"ui_size":"large",
               "camera_shake":false,"timing_meter":false,"touch_zones":"right_loads""#,
        );
        assert_eq!(
            v2,
            PlayerSettings {
                sound_enabled: false,
                theme: ThemeId::Arcade,
                volume_percent: 30,
                ui_size: UiSize::Large,
                camera_shake: false,
                timing_meter: false,
                ..PlayerSettings::default()
            }
        );
        let v3 = stored_v3(
            r#""sound_enabled":false,"theme":"minimal","volume_percent":90,"ui_size":"small",
               "camera_shake":false,"timing_meter":false,"camera_view":"side",
               "touch_zones":"right_loads""#,
        );
        assert_eq!(
            v3,
            PlayerSettings {
                sound_enabled: false,
                theme: ThemeId::Minimal,
                volume_percent: 90,
                ui_size: UiSize::Small,
                camera_shake: false,
                timing_meter: false,
                camera_view: CameraView::Side,
                ..PlayerSettings::default()
            },
            "versions before 4 never had touch zones, so a stray value is ignored"
        );
        for migrated in [v1, v2, v3] {
            assert_eq!(migrated.touch_zones, TouchZones::LeftLoads);
            assert_eq!(migrated.schema_version, 10, "always held and written as 10");
        }
    }

    #[test]
    fn an_unknown_touch_zones_value_falls_back_on_its_own() {
        for invalid in [r#""middle""#, r#""LEFT_LOADS""#, r#""right""#, "1", "null"] {
            let settings = stored_v4(&format!(
                r#""theme":"minimal","camera_view":"side","touch_zones":{invalid}"#
            ));
            assert_eq!(settings.touch_zones, TouchZones::LeftLoads, "{invalid}");
            assert_eq!(settings.theme, ThemeId::Minimal, "{invalid}");
            assert_eq!(settings.camera_view, CameraView::Side, "{invalid}");
        }
        let missing = stored_v4(r#""camera_view":"side""#);
        assert_eq!(missing.touch_zones, TouchZones::LeftLoads, "missing");
        assert_eq!(missing.camera_view, CameraView::Side, "missing");
    }

    #[test]
    fn touch_zones_flip_and_name_themselves() {
        assert_eq!(TouchZones::default(), TouchZones::LeftLoads);
        assert_eq!(TouchZones::LeftLoads.next(), TouchZones::RightLoads);
        assert_eq!(TouchZones::RightLoads.next(), TouchZones::LeftLoads);
        assert_eq!(TouchZones::LeftLoads.display_name(), "Left loads");
        assert_eq!(TouchZones::RightLoads.display_name(), "Right loads");
    }

    #[test]
    fn camera_view_flips_and_names_itself() {
        assert_eq!(CameraView::default(), CameraView::Plate);
        assert_eq!(CameraView::Plate.next(), CameraView::Side);
        assert_eq!(CameraView::Side.next(), CameraView::Plate);
        assert_eq!(CameraView::Plate.display_name(), "Plate view");
        assert_eq!(CameraView::Side.display_name(), "Side view");
    }

    // --- Spec 009: the camera height ---

    #[test]
    fn camera_height_steps_down_round_to_high_and_names_itself() {
        assert_eq!(CameraHeight::default(), CameraHeight::Middle);
        for (height, next, stored, shown) in [
            (
                CameraHeight::High,
                CameraHeight::Middle,
                "high",
                "Plate, high",
            ),
            (
                CameraHeight::Middle,
                CameraHeight::Low,
                "middle",
                "Plate, middle",
            ),
            (CameraHeight::Low, CameraHeight::High, "low", "Plate, low"),
        ] {
            assert_eq!(height.next(), next);
            assert_eq!(height.display_name(), shown);
            assert_eq!(height.storage_name(), stored);
            assert_eq!(CameraHeight::from_storage_name(stored), Some(height));
            assert_eq!(serde_json::to_value(height).unwrap(), stored, "as written");
        }
        for unknown in ["", "HIGH", "lowest", "Plate, high"] {
            assert_eq!(CameraHeight::from_storage_name(unknown), None, "{unknown}");
        }
    }

    fn stored_v6(fields: &str) -> PlayerSettings {
        PlayerSettings::from_storage_value(Some(&format!(r#"{{"schema_version":6,{fields}}}"#)))
    }

    #[test]
    fn version_six_reads_the_camera_height_and_falls_back_on_its_own() {
        for height in CameraHeight::ALL {
            let name = height.storage_name();
            let settings = stored_v6(&format!(r#""camera_height":"{name}""#));
            assert_eq!(settings.camera_height, height);
        }
        let others = r#""theme":"minimal","camera_view":"side","touch_zones":"right_loads","difficulty":"hard""#;
        let kept = PlayerSettings {
            theme: ThemeId::Minimal,
            camera_view: CameraView::Side,
            touch_zones: TouchZones::RightLoads,
            difficulty: Difficulty::Hard,
            ..PlayerSettings::default()
        };
        assert_eq!(kept.camera_height, CameraHeight::Middle);
        for invalid in [r#""lowest""#, r#""LOW""#, "1", "null", "{}"] {
            let settings = stored_v6(&format!(r#"{others},"camera_height":{invalid}"#));
            assert_eq!(settings, kept, "{invalid}");
        }
        assert_eq!(stored_v6(others), kept, "missing");
        assert_eq!(
            stored_v6(r#""theme":"neon","camera_height":"low""#),
            PlayerSettings {
                camera_height: CameraHeight::Low,
                ..PlayerSettings::default()
            },
            "another field's fallback leaves the height alone"
        );
    }

    /// What v0.2.0 saved, field for field: everything is kept, and the camera starts at Middle.
    #[test]
    fn settings_saved_by_v0_2_0_keep_every_field_and_start_at_the_middle_height() {
        let saved = r#"{"schema_version":5,"sound_enabled":false,"reduced_motion":true,"theme":"arcade","volume_percent":70,"ui_size":"large","camera_shake":false,"timing_meter":false,"camera_view":"side","touch_zones":"right_loads","difficulty":"hard"}"#;
        assert_eq!(
            PlayerSettings::from_storage_value(Some(saved)),
            PlayerSettings {
                schema_version: 10,
                sound_enabled: false,
                reduced_motion: Some(true),
                theme: ThemeId::Arcade,
                volume_percent: 70,
                ui_size: UiSize::Large,
                camera_shake: false,
                timing_meter: false,
                camera_view: CameraView::Side,
                camera_height: CameraHeight::Middle,
                ball_flight: BallFlight::Natural,
                touch_zones: TouchZones::RightLoads,
                difficulty: Difficulty::Hard,
                batter_hand: Hand::Right,
                pitcher_hand: Hand::Right,
                ..PlayerSettings::default()
            }
        );
    }

    #[test]
    fn versions_one_to_five_ignore_a_stray_camera_height() {
        for version in 1..=5 {
            let settings = PlayerSettings::from_storage_value(Some(&format!(
                r#"{{"schema_version":{version},"sound_enabled":false,"camera_height":"low"}}"#
            )));
            assert_eq!(
                settings,
                PlayerSettings {
                    sound_enabled: false,
                    ..PlayerSettings::default()
                },
                "{version}"
            );
            assert_eq!(settings.camera_height, CameraHeight::Middle, "{version}");
        }
    }

    #[test]
    fn spec_001_settings_migrate_and_keep_mute_and_reduced_motion() {
        let migrated = PlayerSettings::from_storage_value(Some(
            r#"{"schema_version":1,"sound_enabled":false,"reduced_motion":true}"#,
        ));
        assert_eq!(
            migrated,
            PlayerSettings {
                sound_enabled: false,
                reduced_motion: Some(true),
                ..PlayerSettings::default()
            }
        );
        assert_eq!(migrated.schema_version, 10, "always held and written as 10");
        assert_eq!(migrated.camera_view, CameraView::Plate);

        let ignores_new_fields_in_v1 = PlayerSettings::from_storage_value(Some(
            r#"{"schema_version":1,"sound_enabled":true,"reduced_motion":null,"theme":"arcade"}"#,
        ));
        assert_eq!(ignores_new_fields_in_v1.theme, ThemeId::Ballpark);
    }

    #[test]
    fn each_invalid_version_two_field_falls_back_on_its_own() {
        assert_eq!(
            stored(r#""theme":"neon","ui_size":"large""#).theme,
            ThemeId::Ballpark
        );
        assert_eq!(
            stored(r#""theme":"neon","ui_size":"large""#).ui_size,
            UiSize::Large
        );
        assert_eq!(
            stored(r#""theme":"minimal","ui_size":"huge""#).ui_size,
            UiSize::Medium
        );
        assert_eq!(
            stored(r#""theme":"minimal","ui_size":"huge""#).theme,
            ThemeId::Minimal
        );
        assert_eq!(stored(r#""theme":7"#).theme, ThemeId::Ballpark);
        assert!(stored(r#""camera_shake":"no""#).camera_shake);
        assert!(!stored(r#""camera_shake":false,"timing_meter":"x""#).camera_shake);
        assert!(stored(r#""camera_shake":false,"timing_meter":"x""#).timing_meter);
        assert!(stored(r#""sound_enabled":1"#).sound_enabled);
        assert_eq!(stored(r#""reduced_motion":"yes""#).reduced_motion, None);
    }

    #[test]
    fn volume_rounds_to_the_nearest_step_and_clamps() {
        for (raw, expected) in [
            ("0", 0),
            ("44", 40),
            ("45", 50),
            ("67.5", 70),
            ("100", 100),
            ("130", 100),
            ("-20", 0),
            ("\"loud\"", 50),
        ] {
            assert_eq!(
                stored(&format!(r#""volume_percent":{raw}"#)).volume_percent,
                expected,
                "{raw}"
            );
        }
    }

    // --- Spec 010: the ball flight ---

    #[test]
    fn version_seven_reads_the_ball_flight_and_falls_back_on_its_own() {
        let stored = |fields: &str| {
            let raw = format!(r#"{{"schema_version":7,{fields}}}"#);
            PlayerSettings::from_storage_value(Some(&raw))
        };
        for flight in BallFlight::ALL {
            let name = flight.display_name().to_lowercase();
            let settings = stored(&format!(r#""ball_flight":"{name}""#));
            assert_eq!(settings.ball_flight, flight);
            let restored = PlayerSettings::from_storage_value(Some(&settings.to_storage_value()));
            assert_eq!(restored, settings);
        }
        let others = r#""theme":"minimal","camera_height":"low","difficulty":"hard""#;
        let kept = PlayerSettings {
            theme: ThemeId::Minimal,
            camera_height: CameraHeight::Low,
            difficulty: Difficulty::Hard,
            ..PlayerSettings::default()
        };
        assert_eq!(kept.ball_flight, BallFlight::Natural);
        for invalid in [r#""fast""#, r#""TURBO""#, "3", "null", "{}"] {
            let settings = stored(&format!(r#"{others},"ball_flight":{invalid}"#));
            assert_eq!(settings, kept, "{invalid}");
        }
        assert_eq!(stored(others), kept, "missing");
    }

    /// What v0.3.0 saved, field for field: everything is kept, and hits are shown at Natural.
    #[test]
    fn settings_saved_by_v0_3_0_keep_every_field_and_start_at_natural() {
        let saved = r#"{"schema_version":6,"sound_enabled":false,"reduced_motion":true,"theme":"arcade","volume_percent":70,"ui_size":"large","camera_shake":false,"timing_meter":false,"camera_view":"side","camera_height":"low","touch_zones":"right_loads","difficulty":"hard"}"#;
        assert_eq!(
            PlayerSettings::from_storage_value(Some(saved)),
            PlayerSettings {
                schema_version: 10,
                sound_enabled: false,
                reduced_motion: Some(true),
                theme: ThemeId::Arcade,
                volume_percent: 70,
                ui_size: UiSize::Large,
                camera_shake: false,
                timing_meter: false,
                camera_view: CameraView::Side,
                camera_height: CameraHeight::Low,
                ball_flight: BallFlight::Natural,
                touch_zones: TouchZones::RightLoads,
                difficulty: Difficulty::Hard,
                batter_hand: Hand::Right,
                pitcher_hand: Hand::Right,
                ..PlayerSettings::default()
            }
        );
        for version in 1..=6 {
            let settings = PlayerSettings::from_storage_value(Some(&format!(
                r#"{{"schema_version":{version},"ball_flight":"turbo"}}"#
            )));
            assert_eq!(
                settings,
                PlayerSettings::default(),
                "{version}: a stray one"
            );
        }
    }

    #[test]
    fn future_zero_missing_or_malformed_versions_use_defaults() {
        for raw in [
            None,
            Some("not json"),
            Some("[]"),
            Some("{}"),
            Some(r#"{"schema_version":0,"sound_enabled":false}"#),
            Some(r#"{"schema_version":11,"sound_enabled":false,"bat":"aluminum"}"#),
            Some(r#"{"schema_version":"2","sound_enabled":false}"#),
        ] {
            assert_eq!(
                PlayerSettings::from_storage_value(raw),
                PlayerSettings::default(),
                "{raw:?}"
            );
        }
    }

    // --- Spec 008 T036: the difficulty, and a best score for each mode (FR-024 to FR-026) ---

    fn stored_v5(fields: &str) -> PlayerSettings {
        PlayerSettings::from_storage_value(Some(&format!(r#"{{"schema_version":5,{fields}}}"#)))
    }

    #[test]
    fn version_five_reads_the_difficulty_and_falls_back_on_its_own() {
        assert_eq!(PlayerSettings::default().difficulty, Difficulty::Starter);
        for (name, difficulty) in [
            (r#""starter""#, Difficulty::Starter),
            (r#""medium""#, Difficulty::Medium),
            (r#""hard""#, Difficulty::Hard),
        ] {
            let settings = stored_v5(&format!(r#""difficulty":{name}"#));
            assert_eq!(settings.difficulty, difficulty);
        }
        for invalid in [r#""legend""#, r#""MEDIUM""#, "2", "null", "{}"] {
            let settings = stored_v5(&format!(
                r#""theme":"minimal","touch_zones":"right_loads","difficulty":{invalid}"#
            ));
            assert_eq!(settings.difficulty, Difficulty::Starter, "{invalid}");
            assert_eq!(settings.theme, ThemeId::Minimal, "{invalid}");
            assert_eq!(settings.touch_zones, TouchZones::RightLoads, "{invalid}");
        }
    }

    #[test]
    fn versions_one_to_four_load_as_starter_and_keep_every_field() {
        for version in 1..=4 {
            let settings = PlayerSettings::from_storage_value(Some(&format!(
                r#"{{"schema_version":{version},"sound_enabled":false,"difficulty":"medium"}}"#
            )));
            assert_eq!(settings.difficulty, Difficulty::Starter, "{version}");
            assert!(!settings.sound_enabled, "{version}");
            assert_eq!(settings.schema_version, 10, "{version}");
        }
        let v4 = stored_v4(
            r#""theme":"arcade","volume_percent":20,"camera_view":"side",
               "touch_zones":"right_loads""#,
        );
        assert_eq!(
            v4,
            PlayerSettings {
                theme: ThemeId::Arcade,
                volume_percent: 20,
                camera_view: CameraView::Side,
                touch_zones: TouchZones::RightLoads,
                ..PlayerSettings::default()
            }
        );
    }

    #[test]
    fn restore_defaults_keeps_the_difficulty() {
        let mut settings = PlayerSettings {
            theme: ThemeId::Arcade,
            difficulty: Difficulty::Medium,
            ..PlayerSettings::default()
        };
        settings.restore_defaults();
        assert_eq!(
            settings,
            PlayerSettings {
                difficulty: Difficulty::Medium,
                ..PlayerSettings::default()
            }
        );
    }

    #[test]
    fn each_mode_keeps_and_saves_its_own_best() {
        assert_eq!(record_key(Difficulty::Starter), "derby.record.park");
        assert_eq!(record_key(Difficulty::Medium), "derby.record.park.medium");
        assert_eq!(record_key(Difficulty::Hard), "derby.record.park.hard");

        let mut best = LocalBest::default();
        assert!(best.submit(Difficulty::Starter, record(2000, 4, 430.0)));
        let before = best;
        assert!(
            best.submit(Difficulty::Medium, record(900, 1, 380.0)),
            "the first Medium round is Medium's best, however Starter went"
        );
        assert_eq!(
            best.record(Difficulty::Starter),
            Some(record(2000, 4, 430.0))
        );
        assert_eq!(best.record(Difficulty::Medium), Some(record(900, 1, 380.0)));
        let saved: Vec<_> = records_to_save(&before, &best).collect();
        assert_eq!(
            saved,
            [("derby.record.park.medium", record(900, 1, 380.0))],
            "only that mode's key"
        );
        assert!(!best.submit(Difficulty::Medium, record(800, 1, 380.0)));
        assert_eq!(records_to_save(&best, &best).count(), 0);

        let before = best;
        assert!(best.submit(Difficulty::Hard, record(300, 0, 310.0)));
        let saved: Vec<_> = records_to_save(&before, &best).collect();
        assert_eq!(saved, [("derby.record.park.hard", record(300, 0, 310.0))]);
    }

    /// Spec 014 US2 (FR-009): bests set on the old fence are neither shown nor touched.
    #[test]
    fn bests_from_before_the_real_fence_are_left_alone() {
        const OLD: [&str; 3] = ["derby.record", "derby.record.medium", "derby.record.hard"];
        let asked = std::cell::RefCell::new(Vec::new());
        let mut best = LocalBest::load(|key| {
            asked.borrow_mut().push(key.to_owned());
            OLD.contains(&key)
                .then(|| record(4_000, 9, 500.0).to_storage_value())
        });
        assert!(
            OLD.iter()
                .all(|old| !asked.borrow().iter().any(|key| key == old))
        );
        for difficulty in Difficulty::ALL {
            assert_eq!(best.record(difficulty), None, "no best shown yet");
            let before = best;
            assert!(best.submit(difficulty, record(10, 0, 40.0)), "a first best");
            for (key, _) in records_to_save(&before, &best) {
                assert_eq!(key, record_key(difficulty));
                assert!(!OLD.contains(&key), "{key}");
            }
        }
    }

    #[test]
    fn a_damaged_best_is_lost_alone() {
        let (starter, medium) = (record(1880, 3, 420.0), record(640, 1, 360.0));
        let load = |stored: [Option<String>; 2]| {
            LocalBest::load(|key| {
                stored[match key {
                    "derby.record.park" => 0,
                    "derby.record.park.medium" => 1,
                    _ => return None,
                }]
                .clone()
            })
        };
        let (starter_raw, medium_raw) = (starter.to_storage_value(), medium.to_storage_value());

        let one_mode = load([Some(starter_raw.clone()), None]);
        assert_eq!(one_mode.record(Difficulty::Starter), Some(starter));
        assert_eq!(one_mode.record(Difficulty::Medium), None);

        let damaged_starter = load([Some("{".to_owned()), Some(medium_raw)]);
        assert_eq!(damaged_starter.record(Difficulty::Starter), None);
        assert_eq!(damaged_starter.record(Difficulty::Medium), Some(medium));

        let damaged_medium = load([Some(starter_raw), Some("[]".to_owned())]);
        assert_eq!(damaged_medium.record(Difficulty::Starter), Some(starter));
        assert_eq!(damaged_medium.record(Difficulty::Medium), None);
    }

    #[test]
    fn mute_toggle_restores_audible_volume() {
        let mut settings = PlayerSettings::default();
        settings.toggle_mute();
        assert!(settings.is_muted());
        assert_eq!(settings.playback_gain(), 0.0);
        settings.toggle_mute();
        assert!(!settings.is_muted());
        assert_eq!(settings.volume_percent, 50);

        settings.volume_percent = 0;
        settings.toggle_mute();
        assert!(!settings.is_muted(), "0% counts as muted, so M unmutes");
        assert_eq!(settings.volume_percent, 50);

        settings.volume_percent = 0;
        settings.sound_enabled = false;
        settings.toggle_mute();
        assert!(!settings.is_muted());
        assert_eq!(settings.volume_percent, 50);
    }

    #[test]
    fn playback_gain_matches_spec_001_at_the_default_volume() {
        let mut settings = PlayerSettings::default();
        assert!((settings.playback_gain() - 0.1).abs() < f32::EPSILON);
        settings.volume_percent = 100;
        assert!((settings.playback_gain() - 0.2).abs() < f32::EPSILON);
        settings.volume_percent = 0;
        assert_eq!(settings.playback_gain(), 0.0);
    }

    #[test]
    fn volume_steps_clamp_without_wrapping() {
        let mut settings = PlayerSettings {
            volume_percent: 90,
            ..PlayerSettings::default()
        };
        settings.step_volume(1);
        settings.step_volume(1);
        assert_eq!(settings.volume_percent, 100);
        settings.volume_percent = 10;
        settings.step_volume(-1);
        settings.step_volume(-1);
        assert_eq!(settings.volume_percent, 0);
    }

    #[test]
    fn steppers_wrap_around() {
        assert_eq!(ThemeId::Arcade.stepped(1), ThemeId::Ballpark);
        assert_eq!(ThemeId::Ballpark.stepped(-1), ThemeId::Arcade);
        assert_eq!(UiSize::Large.stepped(1), UiSize::Small);
        let mut settings = PlayerSettings::default();
        settings.step_reduced_motion(1);
        assert_eq!(settings.reduced_motion, Some(true));
        settings.step_reduced_motion(1);
        assert_eq!(settings.reduced_motion, Some(false));
        settings.step_reduced_motion(1);
        assert_eq!(settings.reduced_motion, None);
        settings.step_reduced_motion(-1);
        assert_eq!(settings.reduced_motion, Some(false));
    }

    #[test]
    fn restore_defaults_resets_every_field() {
        let mut settings = PlayerSettings {
            sound_enabled: false,
            reduced_motion: Some(true),
            theme: ThemeId::Minimal,
            volume_percent: 10,
            ui_size: UiSize::Small,
            camera_shake: false,
            timing_meter: false,
            camera_view: CameraView::Side,
            camera_height: CameraHeight::High,
            ball_flight: BallFlight::Quick,
            touch_zones: TouchZones::RightLoads,
            batter_hand: Hand::Left,
            pitcher_hand: Hand::Left,
            bat: BatMaterial::Aluminum,
            wood_color: WoodColor::Walnut,
            aluminum_color: AluminumColor::Blue,
            aluminum_shape: AluminumShape::TwoPiece,
            team_color: TeamColor::Green,
            skin_tone: SkinTone::Dark,
            ..PlayerSettings::default()
        };
        settings.restore_defaults();
        assert_eq!(settings, PlayerSettings::default());
    }

    // --- Spec 011 T003: the batter's and the pitcher's hands (FR-010, FR-013) ---

    /// What v0.4.0 saved, field for field, with nothing at its default.
    const SAVED_BY_V0_4_0: &str = r#"{"schema_version":7,"sound_enabled":false,"reduced_motion":true,"theme":"arcade","volume_percent":70,"ui_size":"large","camera_shake":false,"timing_meter":false,"camera_view":"side","camera_height":"low","ball_flight":"turbo","touch_zones":"right_loads","difficulty":"hard"}"#;

    #[test]
    fn settings_saved_by_v0_4_0_keep_every_field_and_start_right_against_right() {
        let settings = PlayerSettings::from_storage_value(Some(SAVED_BY_V0_4_0));
        assert_eq!(
            settings,
            PlayerSettings {
                schema_version: 10,
                sound_enabled: false,
                reduced_motion: Some(true),
                theme: ThemeId::Arcade,
                volume_percent: 70,
                ui_size: UiSize::Large,
                camera_shake: false,
                timing_meter: false,
                camera_view: CameraView::Side,
                camera_height: CameraHeight::Low,
                ball_flight: BallFlight::Turbo,
                touch_zones: TouchZones::RightLoads,
                difficulty: Difficulty::Hard,
                batter_hand: Hand::Right,
                pitcher_hand: Hand::Right,
                ..PlayerSettings::default()
            }
        );
        let saved: serde_json::Value = serde_json::from_str(&settings.to_storage_value()).unwrap();
        let before: serde_json::Value = serde_json::from_str(SAVED_BY_V0_4_0).unwrap();
        let mut expected = before.as_object().unwrap().clone();
        expected.insert("schema_version".into(), 10.into());
        expected.insert("batter_hand".into(), "right".into());
        expected.insert("pitcher_hand".into(), "right".into());
        for (name, value) in DEFAULT_BAT.into_iter().chain(DEFAULT_PICKS) {
            expected.insert(name.into(), value.into());
        }
        assert_eq!(saved, serde_json::Value::Object(expected), "written back");
    }

    #[test]
    fn versions_one_to_seven_start_right_handed_and_ignore_a_stray_hand() {
        for version in 1..=7 {
            let settings = PlayerSettings::from_storage_value(Some(&format!(
                r#"{{"schema_version":{version},"sound_enabled":false,"batter_hand":"left","pitcher_hand":"left"}}"#
            )));
            assert_eq!(
                settings,
                PlayerSettings {
                    sound_enabled: false,
                    ..PlayerSettings::default()
                },
                "{version}"
            );
        }
    }

    #[test]
    fn version_eight_reads_each_hand_and_falls_back_on_its_own() {
        let stored = |fields: &str| {
            let raw = format!(r#"{{"schema_version":8,{fields}}}"#);
            PlayerSettings::from_storage_value(Some(&raw))
        };
        for batter in Hand::ALL {
            for pitcher in Hand::ALL {
                let (b, p) = (batter.name().to_lowercase(), pitcher.name().to_lowercase());
                let settings = stored(&format!(r#""batter_hand":"{b}","pitcher_hand":"{p}""#));
                assert_eq!(
                    (settings.batter_hand, settings.pitcher_hand),
                    (batter, pitcher)
                );
                let restored =
                    PlayerSettings::from_storage_value(Some(&settings.to_storage_value()));
                assert_eq!(restored, settings);
            }
        }
        let others = r#""theme":"minimal","ball_flight":"quick","difficulty":"medium""#;
        let kept = PlayerSettings {
            theme: ThemeId::Minimal,
            ball_flight: BallFlight::Quick,
            difficulty: Difficulty::Medium,
            ..PlayerSettings::default()
        };
        for invalid in [r#""LEFT""#, r#""ambidextrous""#, "1", "null", "{}"] {
            let settings = stored(&format!(
                r#"{others},"batter_hand":{invalid},"pitcher_hand":"left""#
            ));
            assert_eq!(
                settings,
                PlayerSettings {
                    pitcher_hand: Hand::Left,
                    ..kept
                },
                "batter {invalid}"
            );
            let settings = stored(&format!(
                r#"{others},"batter_hand":"left","pitcher_hand":{invalid}"#
            ));
            assert_eq!(
                settings,
                PlayerSettings {
                    batter_hand: Hand::Left,
                    ..kept
                },
                "pitcher {invalid}"
            );
        }
        assert_eq!(stored(others), kept, "missing");
    }

    #[test]
    fn the_hands_leave_the_best_scores_alone() {
        let mut best = LocalBest::default();
        best.submit(Difficulty::Hard, record(4_000, 4, 410.0));
        let left = PlayerSettings {
            batter_hand: Hand::Left,
            pitcher_hand: Hand::Left,
            ..PlayerSettings::default()
        };
        let written = left.to_storage_value();
        for key in ["score", "home_runs", "longest_hit", "record"] {
            assert!(!written.contains(key), "{key} in {written}");
        }
        assert_eq!(best.record(Difficulty::Hard), Some(record(4_000, 4, 410.0)));
        assert_eq!(
            record_key(Difficulty::Hard),
            "derby.record.park.hard",
            "unchanged"
        );
    }

    #[test]
    fn camera_shake_is_off_whenever_reduced_motion_is_effective() {
        let on = PlayerSettings::default();
        assert!(on.effective_camera_shake(false));
        assert!(!on.effective_camera_shake(true));
        let forced_on = PlayerSettings {
            reduced_motion: Some(false),
            ..on
        };
        assert!(forced_on.effective_camera_shake(true));
        let shake_off = PlayerSettings {
            camera_shake: false,
            ..on
        };
        assert!(!shake_off.effective_camera_shake(false));
    }

    #[test]
    fn v_shortcut_flips_the_effective_reduced_motion() {
        let mut settings = PlayerSettings::default();
        settings.toggle_reduced_motion(true);
        assert_eq!(settings.reduced_motion, Some(false));
        settings.toggle_reduced_motion(true);
        assert_eq!(settings.reduced_motion, Some(true));
    }

    // --- Spec 012 T007: the bat (contracts/customization-tab.md `Storage`) ---

    /// The bat's four fields as saved when nothing was picked.
    const DEFAULT_BAT: [(&str, &str); 4] = [
        ("bat", "wood"),
        ("wood_color", "natural"),
        ("aluminum_color", "silver"),
        ("aluminum_shape", "one_piece"),
    ];

    /// What v0.5.0 saved, field for field, with nothing at its default.
    const SAVED_BY_V0_5_0: &str = r#"{"schema_version":8,"sound_enabled":false,"reduced_motion":true,"theme":"arcade","volume_percent":70,"ui_size":"large","camera_shake":false,"timing_meter":false,"camera_view":"side","camera_height":"low","ball_flight":"turbo","touch_zones":"right_loads","difficulty":"hard","batter_hand":"left","pitcher_hand":"left"}"#;

    fn stored_v9(fields: &str) -> PlayerSettings {
        PlayerSettings::from_storage_value(Some(&format!(r#"{{"schema_version":9,{fields}}}"#)))
    }

    #[test]
    fn settings_saved_by_v0_5_0_keep_every_field_and_start_with_the_natural_wood_bat() {
        let settings = PlayerSettings::from_storage_value(Some(SAVED_BY_V0_5_0));
        let saved: serde_json::Value = serde_json::from_str(&settings.to_storage_value()).unwrap();
        let before: serde_json::Value = serde_json::from_str(SAVED_BY_V0_5_0).unwrap();
        let mut expected = before.as_object().unwrap().clone();
        expected.insert("schema_version".into(), 10.into());
        for (name, value) in DEFAULT_BAT.into_iter().chain(DEFAULT_PICKS) {
            expected.insert(name.into(), value.into());
        }
        assert_eq!(saved, serde_json::Value::Object(expected));
    }

    #[test]
    fn versions_one_to_eight_start_with_the_default_bat_and_ignore_a_stray_one() {
        for version in 1..=8 {
            let settings = PlayerSettings::from_storage_value(Some(&format!(
                r#"{{"schema_version":{version},"sound_enabled":false,"bat":"aluminum","wood_color":"black","aluminum_color":"red","aluminum_shape":"two_piece"}}"#
            )));
            assert_eq!(
                settings,
                PlayerSettings {
                    sound_enabled: false,
                    ..PlayerSettings::default()
                },
                "{version}"
            );
        }
    }

    #[test]
    fn version_nine_reads_every_bat_and_writes_it_back() {
        let woods = ["natural", "brown", "cherry", "mahogany", "walnut", "black"];
        let metals = ["silver", "black", "blue", "red"];
        for (bat, material) in ["wood", "aluminum"].into_iter().zip(BatMaterial::ALL) {
            for (wood, wood_color) in woods.into_iter().zip(WoodColor::ALL) {
                for (metal, aluminum_color) in metals.into_iter().zip(AluminumColor::ALL) {
                    for (shape, aluminum_shape) in ["one_piece", "two_piece"]
                        .into_iter()
                        .zip(AluminumShape::ALL)
                    {
                        let settings = stored_v9(&format!(
                            r#""bat":"{bat}","wood_color":"{wood}","aluminum_color":"{metal}","aluminum_shape":"{shape}""#
                        ));
                        let expected = PlayerSettings {
                            bat: material,
                            wood_color,
                            aluminum_color,
                            aluminum_shape,
                            ..PlayerSettings::default()
                        };
                        assert_eq!(settings, expected, "{bat} {wood} {metal} {shape}");
                        let written = settings.to_storage_value();
                        assert_eq!(
                            PlayerSettings::from_storage_value(Some(&written)),
                            settings,
                            "{written}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn an_unknown_or_missing_bat_field_falls_back_on_its_own() {
        // One of each, none at its default, and what is expected without that one.
        let fields = [
            ("bat", "aluminum"),
            ("wood_color", "walnut"),
            ("aluminum_color", "red"),
            ("aluminum_shape", "two_piece"),
        ];
        let others = r#""theme":"minimal","difficulty":"medium","batter_hand":"left""#;
        let kept = PlayerSettings {
            theme: ThemeId::Minimal,
            difficulty: Difficulty::Medium,
            batter_hand: Hand::Left,
            bat: BatMaterial::Aluminum,
            wood_color: WoodColor::Walnut,
            aluminum_color: AluminumColor::Red,
            aluminum_shape: AluminumShape::TwoPiece,
            ..PlayerSettings::default()
        };
        let defaults = PlayerSettings::default();
        let without = [
            PlayerSettings {
                bat: defaults.bat,
                ..kept
            },
            PlayerSettings {
                wood_color: defaults.wood_color,
                ..kept
            },
            PlayerSettings {
                aluminum_color: defaults.aluminum_color,
                ..kept
            },
            PlayerSettings {
                aluminum_shape: defaults.aluminum_shape,
                ..kept
            },
        ];
        for (broken, expected) in without.into_iter().enumerate() {
            for value in [
                Some(r#""gold""#),
                Some(r#""ALUMINUM""#),
                Some("1"),
                Some("null"),
                None,
            ] {
                let stored: Vec<String> = fields
                    .iter()
                    .enumerate()
                    .filter_map(|(index, (name, picked))| {
                        if index == broken {
                            value.map(|value| format!(r#""{name}":{value}"#))
                        } else {
                            Some(format!(r#""{name}":"{picked}""#))
                        }
                    })
                    .collect();
                assert_eq!(
                    stored_v9(&format!("{others},{}", stored.join(","))),
                    expected,
                    "{} as {value:?}",
                    fields[broken].0
                );
            }
        }
    }

    #[test]
    fn the_bat_leaves_the_best_scores_alone() {
        let settings = PlayerSettings {
            bat: BatMaterial::Aluminum,
            wood_color: WoodColor::Black,
            aluminum_color: AluminumColor::Red,
            aluminum_shape: AluminumShape::TwoPiece,
            ..PlayerSettings::default()
        };
        let written = settings.to_storage_value();
        for key in ["score", "home_runs", "longest_hit", "record"] {
            assert!(!written.contains(key), "{key} in {written}");
        }
        assert_eq!(RECORD_SCHEMA_VERSION, 1, "the records are as they were");
    }

    #[test]
    fn the_bat_steps_both_ways_and_wraps() {
        for direction in [-1, 1] {
            let other = BatMaterial::Wood.stepped(direction);
            assert_eq!(other, BatMaterial::Aluminum);
            assert_eq!(other.stepped(direction), BatMaterial::Wood);
        }
    }

    // --- Spec 013 T022: the team color and the skin tone (contracts/team-and-skin.md `Storage`) ---

    /// What a save from before version 10 gets.
    const DEFAULT_PICKS: [(&str, &str); 2] = [("team_color", "blue"), ("skin_tone", "light")];

    /// What v0.6.0 saved, field for field, with nothing at its default.
    const SAVED_BY_V0_6_0: &str = r#"{"schema_version":9,"sound_enabled":false,"reduced_motion":true,"theme":"arcade","volume_percent":70,"ui_size":"large","camera_shake":false,"timing_meter":false,"camera_view":"side","camera_height":"low","ball_flight":"turbo","touch_zones":"right_loads","difficulty":"hard","batter_hand":"left","pitcher_hand":"left","bat":"aluminum","wood_color":"walnut","aluminum_color":"red","aluminum_shape":"two_piece"}"#;

    fn stored_v10(fields: &str) -> PlayerSettings {
        PlayerSettings::from_storage_value(Some(&format!(r#"{{"schema_version":10,{fields}}}"#)))
    }

    #[test]
    fn settings_saved_by_v0_6_0_keep_every_field_and_start_blue_and_light() {
        let settings = PlayerSettings::from_storage_value(Some(SAVED_BY_V0_6_0));
        let saved: serde_json::Value = serde_json::from_str(&settings.to_storage_value()).unwrap();
        let before: serde_json::Value = serde_json::from_str(SAVED_BY_V0_6_0).unwrap();
        let mut expected = before.as_object().unwrap().clone();
        expected.insert("schema_version".into(), 10.into());
        for (name, value) in DEFAULT_PICKS {
            expected.insert(name.into(), value.into());
        }
        assert_eq!(saved, serde_json::Value::Object(expected));
    }

    #[test]
    fn versions_one_to_nine_start_blue_and_light_and_ignore_a_stray_pick() {
        for version in 1..=9 {
            let settings = PlayerSettings::from_storage_value(Some(&format!(
                r#"{{"schema_version":{version},"sound_enabled":false,"team_color":"green","skin_tone":"dark"}}"#
            )));
            let expected = PlayerSettings {
                sound_enabled: false,
                ..PlayerSettings::default()
            };
            assert_eq!(settings, expected, "{version}");
        }
    }

    #[test]
    fn version_ten_reads_every_pick_and_writes_it_back() {
        let teams = ["blue", "red", "green", "purple", "orange", "black"];
        let skins = ["fair", "light", "tan", "brown", "dark"];
        for (team, team_color) in teams.into_iter().zip(TeamColor::ALL) {
            for (skin, skin_tone) in skins.into_iter().zip(SkinTone::ALL) {
                let settings = stored_v10(&format!(
                    r#""bat":"aluminum","team_color":"{team}","skin_tone":"{skin}""#
                ));
                let expected = PlayerSettings {
                    bat: BatMaterial::Aluminum,
                    team_color,
                    skin_tone,
                    ..PlayerSettings::default()
                };
                assert_eq!(settings, expected, "{team} {skin}");
                let written = settings.to_storage_value();
                let read = PlayerSettings::from_storage_value(Some(&written));
                assert_eq!(read, settings, "{written}");
            }
        }
    }

    #[test]
    fn an_unknown_or_missing_pick_falls_back_on_its_own() {
        let kept = PlayerSettings {
            theme: ThemeId::Minimal,
            wood_color: WoodColor::Walnut,
            team_color: TeamColor::Orange,
            skin_tone: SkinTone::Brown,
            ..PlayerSettings::default()
        };
        let others = r#""theme":"minimal","wood_color":"walnut""#;
        for value in [r#""teal""#, r#""RED""#, "1", "null", ""] {
            let field = |name: &str| match value {
                "" => String::new(),
                value => format!(r#","{name}":{value}"#),
            };
            let team = field("team_color");
            assert_eq!(
                stored_v10(&format!(r#"{others},"skin_tone":"brown"{team}"#)),
                PlayerSettings {
                    team_color: TeamColor::Blue,
                    ..kept
                },
                "team color {value:?}"
            );
            let skin = field("skin_tone");
            assert_eq!(
                stored_v10(&format!(r#"{others},"team_color":"orange"{skin}"#)),
                PlayerSettings {
                    skin_tone: SkinTone::Light,
                    ..kept
                },
                "skin tone {value:?}"
            );
        }
    }

    #[test]
    fn versions_zero_and_eleven_are_not_read() {
        for version in [0, 11] {
            let raw = format!(
                r#"{{"schema_version":{version},"sound_enabled":false,"team_color":"red","skin_tone":"dark"}}"#
            );
            assert_eq!(
                PlayerSettings::from_storage_value(Some(&raw)),
                PlayerSettings::default(),
                "{version}"
            );
        }
    }

    #[test]
    fn the_picks_leave_the_best_scores_alone() {
        let settings = PlayerSettings {
            team_color: TeamColor::Black,
            skin_tone: SkinTone::Dark,
            ..PlayerSettings::default()
        };
        let written = settings.to_storage_value();
        for key in ["score", "home_runs", "longest_hit", "record"] {
            assert!(!written.contains(key), "{key} in {written}");
        }
        assert_eq!(RECORD_SCHEMA_VERSION, 1, "the records are as they were");
    }
}
