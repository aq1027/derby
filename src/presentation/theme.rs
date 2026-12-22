//! Theme tokens for the spec 002 interface.
//!
//! Every interface color, type size, spacing value, and layout zone lives here. Code under
//! `src/presentation/ui/` reads these tokens through role components and never holds its own
//! literals (FR-002, SC-001). Fonts are named by [`FontFace`] and resolved at runtime through
//! [`GameFonts`], so a [`Theme`] stays a plain compile-time value.

use bevy::prelude::*;
use bevy::text::FontSource;

use crate::app::Outcome;
use crate::game::swing::TimingClass;
use crate::platform::persistence::{PlayerSettings, ThemeId};

/// A typeface a theme can name; [`GameFonts`] maps each to a loaded handle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FontFace {
    /// Bevy's built-in face.
    Default,
    /// Condensed bold display face (Ballpark).
    Display,
    /// Condensed sans (Broadcast).
    Condensed,
    /// Pixel face (Arcade).
    Pixel,
}

impl FontFace {
    /// Faces that come from a bundled file; `Default` is Bevy's built-in font.
    pub const BUNDLED: [FontFace; 3] = [FontFace::Display, FontFace::Condensed, FontFace::Pixel];

    /// Bundled file under `assets/`, or `None` for the built-in face (see `assets/README.md`).
    pub fn asset_path(self) -> Option<&'static str> {
        match self {
            FontFace::Default => None,
            FontFace::Display => Some("fonts/BebasNeue-Regular-subset.ttf"),
            FontFace::Condensed => Some("fonts/BarlowCondensed-SemiBold-subset.ttf"),
            FontFace::Pixel => Some("fonts/DerbyPixel-Regular-subset.ttf"),
        }
    }
}

/// Runtime font handles for each [`FontFace`]. Until bundled typefaces load, every face uses
/// Bevy's built-in font.
#[derive(Resource, Debug, Clone, Default)]
pub struct GameFonts {
    pub display: Option<Handle<Font>>,
    pub condensed: Option<Handle<Font>>,
    pub pixel: Option<Handle<Font>>,
}

impl GameFonts {
    /// Fills the handles for loaded bundled faces.
    pub fn from_handles(handles: &[(FontFace, Handle<Font>)]) -> Self {
        let handle = |face| {
            handles
                .iter()
                .find(|(candidate, _)| *candidate == face)
                .map(|(_, handle)| handle.clone())
        };
        Self {
            display: handle(FontFace::Display),
            condensed: handle(FontFace::Condensed),
            pixel: handle(FontFace::Pixel),
        }
    }

    pub fn source(&self, face: FontFace) -> FontSource {
        let handle = match face {
            FontFace::Default => None,
            FontFace::Display => self.display.clone(),
            FontFace::Condensed => self.condensed.clone(),
            FontFace::Pixel => self.pixel.clone(),
        };
        FontSource::Handle(handle.unwrap_or_default())
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimingColors {
    pub early: Color,
    pub ideal: Color,
    pub late: Color,
    pub foul: Color,
    pub miss: Color,
    pub home_run: Color,
}

/// Which timing color a result uses; a home run overrides its timing class.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TimingKind {
    Early,
    Ideal,
    Late,
    Foul,
    Miss,
    HomeRun,
}

impl TimingKind {
    pub const ALL: [TimingKind; 6] = [
        TimingKind::Early,
        TimingKind::Ideal,
        TimingKind::Late,
        TimingKind::Foul,
        TimingKind::Miss,
        TimingKind::HomeRun,
    ];

    pub fn of(timing: TimingClass, outcome: Outcome) -> Self {
        if outcome == Outcome::HomeRun {
            return TimingKind::HomeRun;
        }
        match timing {
            TimingClass::Early => TimingKind::Early,
            TimingClass::Ideal => TimingKind::Ideal,
            TimingClass::Late => TimingKind::Late,
            TimingClass::Foul => TimingKind::Foul,
            TimingClass::Miss => TimingKind::Miss,
        }
    }
}

impl TimingColors {
    pub fn get(&self, kind: TimingKind) -> Color {
        match kind {
            TimingKind::Early => self.early,
            TimingKind::Ideal => self.ideal,
            TimingKind::Late => self.late,
            TimingKind::Foul => self.foul,
            TimingKind::Miss => self.miss,
            TimingKind::HomeRun => self.home_run,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Palette {
    /// Full-screen overlay behind menu panels; translucent.
    pub backdrop_dim: Color,
    pub surface: Color,
    pub surface_raised: Color,
    pub surface_text: Color,
    pub muted_text: Color,
    pub accent: Color,
    pub accent_text: Color,
    /// Second highlight: Broadcast's red tag blocks; a quieter fill in other themes.
    pub secondary: Color,
    pub secondary_text: Color,
    pub focus_ring: Color,
    pub danger: Color,
    pub timing: TimingColors,
}

/// Type sizes in logical pixels at the 1280x720 reference; `UiScale` scales them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TypeScale {
    pub display: f32,
    pub heading: f32,
    pub title: f32,
    pub body: f32,
    pub caption: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TypeSize {
    Display,
    Heading,
    Title,
    Body,
    Caption,
}

impl TypeScale {
    pub fn get(&self, size: TypeSize) -> f32 {
        match size {
            TypeSize::Display => self.display,
            TypeSize::Heading => self.heading,
            TypeSize::Title => self.title,
            TypeSize::Body => self.body,
            TypeSize::Caption => self.caption,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TypeTokens {
    pub heading_font: FontFace,
    pub body_font: FontFace,
    pub numeral_font: FontFace,
    pub sizes: TypeScale,
}

/// Spacing in logical pixels at the reference size.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Space {
    pub xs: f32,
    pub sm: f32,
    pub md: f32,
    pub lg: f32,
    pub xl: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Edges {
    pub radius: f32,
    pub border_width: f32,
    /// Colored left strip (Broadcast); 0 when unused.
    pub strip_width: f32,
    /// Hard offset shadow (Arcade); 0 when unused.
    pub shadow_offset: f32,
    /// Keyboard focus outline width; at least 2 px in every theme.
    pub focus_ring_width: f32,
    pub border_color: Color,
    /// Color of the edge strip or offset shadow; unused when both widths are 0.
    pub edge_highlight: Color,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ButtonColors {
    pub background: Color,
    pub text: Color,
    pub border: Color,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ButtonState {
    Default,
    Hover,
    Pressed,
    Focused,
    Disabled,
}

impl ButtonState {
    pub const ALL: [ButtonState; 5] = [
        ButtonState::Default,
        ButtonState::Hover,
        ButtonState::Pressed,
        ButtonState::Focused,
        ButtonState::Disabled,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ButtonStates {
    pub default: ButtonColors,
    pub hover: ButtonColors,
    pub pressed: ButtonColors,
    pub focused: ButtonColors,
    pub disabled: ButtonColors,
}

impl ButtonStates {
    pub fn get(&self, state: ButtonState) -> ButtonColors {
        match state {
            ButtonState::Default => self.default,
            ButtonState::Hover => self.hover,
            ButtonState::Pressed => self.pressed,
            ButtonState::Focused => self.focused,
            ButtonState::Disabled => self.disabled,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ButtonKind {
    Primary,
    Secondary,
    /// Steppers and toggles.
    Control,
}

impl ButtonKind {
    pub const ALL: [ButtonKind; 3] = [
        ButtonKind::Primary,
        ButtonKind::Secondary,
        ButtonKind::Control,
    ];
}

/// How a theme arranges the in-round HUD. Both arrangements use the same zones.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HudLayout {
    /// Stacked cards: scoreboard card top-left, result callout card top-center.
    Cards,
    /// TV graphics: a one-bar score bug and a tagged result banner.
    Broadcast,
}

/// A complete token set. Every theme defines every field (see `contracts/theme-tokens.md`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Theme {
    pub id: ThemeId,
    /// Which HUD arrangement the theme uses.
    pub layout: HudLayout,
    pub palette: Palette,
    pub type_tokens: TypeTokens,
    pub space: Space,
    pub edges: Edges,
    pub primary_button: ButtonStates,
    pub secondary_button: ButtonStates,
    pub control: ButtonStates,
}

impl Theme {
    /// The token set for `id`. Every [`ThemeId`] has one, so a saved theme always renders.
    pub fn get(id: ThemeId) -> &'static Theme {
        match id {
            ThemeId::Ballpark => &BALLPARK,
            ThemeId::Broadcast => &BROADCAST,
            ThemeId::Minimal => &MINIMAL,
            ThemeId::Arcade => &ARCADE,
        }
    }

    pub fn buttons(&self, kind: ButtonKind) -> &ButtonStates {
        match kind {
            ButtonKind::Primary => &self.primary_button,
            ButtonKind::Secondary => &self.secondary_button,
            ButtonKind::Control => &self.control,
        }
    }
}

/// HUD and layout zones from `contracts/ui-screens.md`, as percentages of the viewport.
pub mod zones {
    pub const FULL: f32 = 100.0;
    pub const SCOREBOARD_MAX_WIDTH: f32 = 30.0;
    /// The result callout is centered between these. One too tall to fit (a badge on a phone)
    /// starts at the top and runs past the bottom, so it never leaves the screen.
    pub const CALLOUT_TOP: f32 = 2.0;
    pub const CALLOUT_BOTTOM: f32 = 26.0;
    pub const METER_TOP: f32 = 84.0;
    pub const METER_BOTTOM: f32 = 95.0;
    pub const METER_MAX_WIDTH: f32 = 40.0;
    /// Segments in the load gauge's track: four each for the tap, perfect and over parts
    /// (spec 007 contracts/load-feedback.md `Load meter`).
    pub const LOAD_GAUGE_SEGMENTS: usize = 12;
    /// How far past a track edge an outside-window marker is pinned, as a share of the track.
    pub const METER_OUTSIDE_OFFSET: f32 = 6.0;
    /// Half the track, where a marker centers itself and the midline of the track.
    pub const HALF: f32 = 50.0;
    /// Menu panels take this share of the viewport width, up to `MENU_PANEL_MAX_WIDTH_PX`.
    pub const MENU_PANEL_WIDTH: f32 = 90.0;
    pub const MENU_PANEL_MAX_WIDTH_PX: f32 = 640.0;
    /// The results panel holds a summary column beside the ten-row table, so it may be wider.
    pub const RESULTS_PANEL_MAX_WIDTH_PX: f32 = 960.0;
    /// Results table columns (`# | Timing | Hit | Direction | Load | Distance | Points`), as
    /// shares of a row (spec 003 contracts/hit-readout.md). The table spans the panel, with the
    /// round summary in a row above it, so zone names fit at 960x540.
    pub const RESULTS_COLUMNS: [f32; 7] = [6.0, 14.0, 16.0, 18.0, 12.0, 18.0, 16.0];
    /// Room for the longest stepper value ("Ballpark Scoreboard") so arrows never jump.
    pub const SETTING_VALUE_MIN_WIDTH_PX: f32 = 210.0;
    /// Width held for the mode's name in the title's picker.
    pub const MODE_VALUE_MIN_WIDTH_PX: f32 = 110.0;
}

/// `UiScale` reference height and limits (research R7).
pub const REFERENCE_HEIGHT: f32 = 720.0;
pub const MIN_VIEWPORT_SCALE: f32 = 0.75;
pub const MAX_VIEWPORT_SCALE: f32 = 2.0;

const BALLPARK_NAVY: Color = Color::srgb(0.055, 0.10, 0.20);
const BALLPARK_NAVY_RAISED: Color = Color::srgb(0.10, 0.16, 0.29);
const BALLPARK_TEXT: Color = Color::srgb(0.97, 0.94, 0.86);
const BALLPARK_MUTED: Color = Color::srgb(0.72, 0.76, 0.84);
const BALLPARK_GOLD: Color = Color::srgb(0.98, 0.76, 0.18);
const BALLPARK_INK: Color = Color::srgb(0.07, 0.08, 0.13);
const BALLPARK_FOCUS: Color = Color::srgb(0.45, 0.88, 1.0);
const BALLPARK_FRAME: Color = Color::srgb(0.80, 0.62, 0.20);
const BALLPARK_DISABLED: ButtonColors = ButtonColors {
    background: Color::srgb(0.20, 0.23, 0.30),
    text: Color::srgb(0.70, 0.72, 0.76),
    border: Color::srgb(0.30, 0.33, 0.40),
};

const BALLPARK_CONTROL: ButtonStates = ButtonStates {
    default: ButtonColors {
        background: BALLPARK_NAVY_RAISED,
        text: BALLPARK_TEXT,
        border: BALLPARK_FRAME,
    },
    hover: ButtonColors {
        background: Color::srgb(0.16, 0.24, 0.40),
        text: BALLPARK_TEXT,
        border: BALLPARK_GOLD,
    },
    pressed: ButtonColors {
        background: Color::srgb(0.04, 0.07, 0.15),
        text: BALLPARK_TEXT,
        border: BALLPARK_GOLD,
    },
    focused: ButtonColors {
        background: BALLPARK_NAVY_RAISED,
        text: BALLPARK_TEXT,
        border: BALLPARK_FOCUS,
    },
    disabled: BALLPARK_DISABLED,
};

/// Ballpark Scoreboard: opaque deep navy panels, warm off-white text, gold accent and frame.
pub const BALLPARK: Theme = Theme {
    id: ThemeId::Ballpark,
    layout: HudLayout::Cards,
    palette: Palette {
        backdrop_dim: Color::srgba(0.02, 0.04, 0.10, 0.62),
        surface: BALLPARK_NAVY,
        surface_raised: BALLPARK_NAVY_RAISED,
        surface_text: BALLPARK_TEXT,
        muted_text: BALLPARK_MUTED,
        accent: BALLPARK_GOLD,
        accent_text: BALLPARK_INK,
        secondary: Color::srgb(0.72, 0.12, 0.16),
        secondary_text: BALLPARK_TEXT,
        focus_ring: BALLPARK_FOCUS,
        danger: Color::srgb(1.0, 0.48, 0.45),
        timing: TimingColors {
            early: Color::srgb(0.45, 0.75, 1.0),
            ideal: Color::srgb(0.40, 0.92, 0.50),
            late: Color::srgb(1.0, 0.62, 0.28),
            foul: Color::srgb(0.80, 0.80, 0.84),
            miss: Color::srgb(1.0, 0.50, 0.55),
            home_run: Color::srgb(1.0, 0.86, 0.30),
        },
    },
    type_tokens: TypeTokens {
        heading_font: FontFace::Display,
        body_font: FontFace::Default,
        numeral_font: FontFace::Display,
        sizes: TypeScale {
            display: 64.0,
            heading: 40.0,
            title: 26.0,
            body: 20.0,
            caption: 15.0,
        },
    },
    space: Space {
        xs: 4.0,
        sm: 8.0,
        md: 12.0,
        lg: 20.0,
        xl: 32.0,
    },
    edges: Edges {
        radius: 4.0,
        border_width: 2.0,
        strip_width: 0.0,
        shadow_offset: 0.0,
        focus_ring_width: 3.0,
        border_color: BALLPARK_FRAME,
        edge_highlight: BALLPARK_FRAME,
    },
    primary_button: ButtonStates {
        default: ButtonColors {
            background: BALLPARK_GOLD,
            text: BALLPARK_INK,
            border: BALLPARK_GOLD,
        },
        hover: ButtonColors {
            background: Color::srgb(1.0, 0.86, 0.42),
            text: BALLPARK_INK,
            border: Color::srgb(1.0, 0.92, 0.62),
        },
        pressed: ButtonColors {
            background: Color::srgb(0.82, 0.60, 0.10),
            text: BALLPARK_INK,
            border: Color::srgb(0.66, 0.48, 0.08),
        },
        focused: ButtonColors {
            background: BALLPARK_GOLD,
            text: BALLPARK_INK,
            border: BALLPARK_FOCUS,
        },
        disabled: BALLPARK_DISABLED,
    },
    secondary_button: BALLPARK_CONTROL,
    control: BALLPARK_CONTROL,
};

const BROADCAST_BAR: Color = Color::srgba(0.11, 0.12, 0.14, 0.88);
const BROADCAST_BAR_RAISED: Color = Color::srgba(0.19, 0.20, 0.23, 0.92);
const BROADCAST_TEXT: Color = Color::srgb(1.0, 1.0, 1.0);
const BROADCAST_MUTED: Color = Color::srgb(0.78, 0.80, 0.84);
const BROADCAST_BLUE: Color = Color::srgb(0.42, 0.74, 1.0);
const BROADCAST_INK: Color = Color::srgb(0.04, 0.06, 0.12);
const BROADCAST_RED: Color = Color::srgb(0.86, 0.16, 0.20);
const BROADCAST_FOCUS: Color = Color::srgb(1.0, 0.86, 0.24);
const BROADCAST_EDGE: Color = Color::srgb(0.42, 0.44, 0.50);
const BROADCAST_DISABLED: ButtonColors = ButtonColors {
    background: Color::srgb(0.24, 0.25, 0.28),
    text: Color::srgb(0.74, 0.75, 0.78),
    border: Color::srgb(0.32, 0.33, 0.36),
};
const BROADCAST_CONTROL: ButtonStates = ButtonStates {
    default: ButtonColors {
        background: Color::srgb(0.17, 0.18, 0.21),
        text: BROADCAST_TEXT,
        border: BROADCAST_EDGE,
    },
    hover: ButtonColors {
        background: Color::srgb(0.25, 0.27, 0.31),
        text: BROADCAST_TEXT,
        border: BROADCAST_BLUE,
    },
    pressed: ButtonColors {
        background: Color::srgb(0.08, 0.09, 0.11),
        text: BROADCAST_TEXT,
        border: BROADCAST_BLUE,
    },
    focused: ButtonColors {
        background: Color::srgb(0.17, 0.18, 0.21),
        text: BROADCAST_TEXT,
        border: BROADCAST_FOCUS,
    },
    disabled: BROADCAST_DISABLED,
};

/// TV Broadcast: translucent charcoal bars, white text, a blue left strip, square corners.
pub const BROADCAST: Theme = Theme {
    id: ThemeId::Broadcast,
    layout: HudLayout::Broadcast,
    palette: Palette {
        backdrop_dim: Color::srgba(0.0, 0.0, 0.02, 0.55),
        surface: BROADCAST_BAR,
        surface_raised: BROADCAST_BAR_RAISED,
        surface_text: BROADCAST_TEXT,
        muted_text: BROADCAST_MUTED,
        accent: BROADCAST_BLUE,
        accent_text: BROADCAST_INK,
        secondary: BROADCAST_RED,
        secondary_text: BROADCAST_TEXT,
        focus_ring: BROADCAST_FOCUS,
        danger: Color::srgb(1.0, 0.45, 0.45),
        timing: TimingColors {
            early: Color::srgb(0.50, 0.80, 1.0),
            ideal: Color::srgb(0.45, 0.95, 0.55),
            late: Color::srgb(1.0, 0.70, 0.35),
            foul: Color::srgb(0.84, 0.84, 0.86),
            miss: Color::srgb(1.0, 0.60, 0.65),
            home_run: Color::srgb(1.0, 0.90, 0.35),
        },
    },
    type_tokens: TypeTokens {
        heading_font: FontFace::Condensed,
        body_font: FontFace::Default,
        numeral_font: FontFace::Condensed,
        sizes: TypeScale {
            display: 68.0,
            heading: 42.0,
            title: 28.0,
            body: 20.0,
            caption: 15.0,
        },
    },
    space: Space {
        xs: 4.0,
        sm: 8.0,
        md: 12.0,
        lg: 18.0,
        xl: 28.0,
    },
    edges: Edges {
        radius: 0.0,
        border_width: 1.0,
        strip_width: 6.0,
        shadow_offset: 0.0,
        focus_ring_width: 3.0,
        border_color: BROADCAST_EDGE,
        edge_highlight: BROADCAST_BLUE,
    },
    primary_button: ButtonStates {
        default: ButtonColors {
            background: BROADCAST_RED,
            text: BROADCAST_TEXT,
            border: BROADCAST_RED,
        },
        hover: ButtonColors {
            background: Color::srgb(0.72, 0.10, 0.14),
            text: BROADCAST_TEXT,
            border: Color::srgb(1.0, 0.55, 0.55),
        },
        pressed: ButtonColors {
            background: Color::srgb(0.54, 0.06, 0.10),
            text: BROADCAST_TEXT,
            border: Color::srgb(0.40, 0.04, 0.06),
        },
        focused: ButtonColors {
            background: BROADCAST_RED,
            text: BROADCAST_TEXT,
            border: BROADCAST_FOCUS,
        },
        disabled: BROADCAST_DISABLED,
    },
    secondary_button: BROADCAST_CONTROL,
    control: BROADCAST_CONTROL,
};

const MINIMAL_CARD: Color = Color::srgb(0.118, 0.137, 0.157);
const MINIMAL_CARD_RAISED: Color = Color::srgb(0.16, 0.185, 0.21);
const MINIMAL_TEXT: Color = Color::srgb(0.95, 0.957, 0.96);
const MINIMAL_MUTED: Color = Color::srgb(0.66, 0.70, 0.73);
const MINIMAL_GREEN: Color = Color::srgb(0.25, 0.75, 0.50);
const MINIMAL_ON_GREEN: Color = Color::srgb(0.04, 0.10, 0.07);
const MINIMAL_FOCUS: Color = Color::srgb(0.55, 0.75, 1.0);
const MINIMAL_HAIRLINE: Color = Color::srgb(0.23, 0.255, 0.28);
const MINIMAL_DISABLED: ButtonColors = ButtonColors {
    background: Color::srgb(0.14, 0.15, 0.17),
    text: Color::srgb(0.62, 0.64, 0.66),
    border: Color::srgb(0.20, 0.21, 0.23),
};
const MINIMAL_CONTROL: ButtonStates = ButtonStates {
    default: ButtonColors {
        background: MINIMAL_CARD_RAISED,
        text: MINIMAL_TEXT,
        border: MINIMAL_HAIRLINE,
    },
    hover: ButtonColors {
        background: Color::srgb(0.21, 0.24, 0.27),
        text: MINIMAL_TEXT,
        border: MINIMAL_GREEN,
    },
    pressed: ButtonColors {
        background: Color::srgb(0.10, 0.115, 0.13),
        text: MINIMAL_TEXT,
        border: MINIMAL_GREEN,
    },
    focused: ButtonColors {
        background: MINIMAL_CARD_RAISED,
        text: MINIMAL_TEXT,
        border: MINIMAL_FOCUS,
    },
    disabled: MINIMAL_DISABLED,
};

/// Clean Minimal: dark slate cards, soft white text, one soft field-green accent, rounded
/// corners, hairline borders, and the built-in face.
pub const MINIMAL: Theme = Theme {
    id: ThemeId::Minimal,
    layout: HudLayout::Cards,
    palette: Palette {
        backdrop_dim: Color::srgba(0.02, 0.03, 0.04, 0.60),
        surface: MINIMAL_CARD,
        surface_raised: MINIMAL_CARD_RAISED,
        surface_text: MINIMAL_TEXT,
        muted_text: MINIMAL_MUTED,
        accent: MINIMAL_GREEN,
        accent_text: MINIMAL_ON_GREEN,
        secondary: MINIMAL_CARD_RAISED,
        secondary_text: MINIMAL_TEXT,
        focus_ring: MINIMAL_FOCUS,
        danger: Color::srgb(1.0, 0.48, 0.45),
        timing: TimingColors {
            early: Color::srgb(0.55, 0.78, 1.0),
            ideal: Color::srgb(0.45, 0.88, 0.62),
            late: Color::srgb(1.0, 0.72, 0.42),
            foul: Color::srgb(0.80, 0.82, 0.85),
            miss: Color::srgb(1.0, 0.58, 0.60),
            home_run: Color::srgb(1.0, 0.86, 0.40),
        },
    },
    type_tokens: TypeTokens {
        heading_font: FontFace::Default,
        body_font: FontFace::Default,
        numeral_font: FontFace::Default,
        sizes: TypeScale {
            display: 60.0,
            heading: 38.0,
            title: 26.0,
            body: 20.0,
            caption: 15.0,
        },
    },
    space: Space {
        xs: 4.0,
        sm: 8.0,
        md: 14.0,
        lg: 22.0,
        xl: 34.0,
    },
    edges: Edges {
        radius: 12.0,
        border_width: 1.0,
        strip_width: 0.0,
        shadow_offset: 0.0,
        focus_ring_width: 2.0,
        border_color: MINIMAL_HAIRLINE,
        edge_highlight: MINIMAL_HAIRLINE,
    },
    primary_button: ButtonStates {
        default: ButtonColors {
            background: MINIMAL_GREEN,
            text: MINIMAL_ON_GREEN,
            border: MINIMAL_GREEN,
        },
        hover: ButtonColors {
            background: Color::srgb(0.36, 0.84, 0.60),
            text: MINIMAL_ON_GREEN,
            border: Color::srgb(0.62, 0.93, 0.76),
        },
        pressed: ButtonColors {
            background: Color::srgb(0.18, 0.60, 0.39),
            text: MINIMAL_ON_GREEN,
            border: Color::srgb(0.12, 0.45, 0.29),
        },
        focused: ButtonColors {
            background: MINIMAL_GREEN,
            text: MINIMAL_ON_GREEN,
            border: MINIMAL_FOCUS,
        },
        disabled: MINIMAL_DISABLED,
    },
    secondary_button: MINIMAL_CONTROL,
    control: MINIMAL_CONTROL,
};

const ARCADE_PANEL: Color = Color::srgb(0.04, 0.03, 0.08);
const ARCADE_PANEL_RAISED: Color = Color::srgb(0.11, 0.08, 0.19);
const ARCADE_TEXT: Color = Color::srgb(1.0, 1.0, 1.0);
const ARCADE_MUTED: Color = Color::srgb(0.76, 0.74, 0.88);
const ARCADE_MAGENTA: Color = Color::srgb(1.0, 0.25, 0.75);
const ARCADE_CYAN: Color = Color::srgb(0.20, 0.95, 1.0);
const ARCADE_INK: Color = Color::srgb(0.05, 0.0, 0.08);
const ARCADE_FOCUS: Color = Color::srgb(1.0, 1.0, 0.30);
const ARCADE_DISABLED: ButtonColors = ButtonColors {
    background: Color::srgb(0.18, 0.16, 0.24),
    text: Color::srgb(0.70, 0.68, 0.78),
    border: Color::srgb(0.30, 0.28, 0.38),
};
const ARCADE_CONTROL: ButtonStates = ButtonStates {
    default: ButtonColors {
        background: ARCADE_PANEL_RAISED,
        text: ARCADE_TEXT,
        border: ARCADE_CYAN,
    },
    hover: ButtonColors {
        background: Color::srgb(0.18, 0.12, 0.32),
        text: ARCADE_TEXT,
        border: ARCADE_MAGENTA,
    },
    pressed: ButtonColors {
        background: ARCADE_PANEL,
        text: ARCADE_CYAN,
        border: ARCADE_MAGENTA,
    },
    focused: ButtonColors {
        background: ARCADE_PANEL_RAISED,
        text: ARCADE_TEXT,
        border: ARCADE_FOCUS,
    },
    disabled: ARCADE_DISABLED,
};

/// Retro Arcade: near-black panels with a hard offset shadow, neon magenta and cyan, square
/// borders, and a pixel face.
pub const ARCADE: Theme = Theme {
    id: ThemeId::Arcade,
    layout: HudLayout::Cards,
    palette: Palette {
        backdrop_dim: Color::srgba(0.0, 0.0, 0.03, 0.70),
        surface: ARCADE_PANEL,
        surface_raised: ARCADE_PANEL_RAISED,
        surface_text: ARCADE_TEXT,
        muted_text: ARCADE_MUTED,
        accent: ARCADE_MAGENTA,
        accent_text: ARCADE_INK,
        secondary: ARCADE_CYAN,
        secondary_text: ARCADE_INK,
        focus_ring: ARCADE_FOCUS,
        danger: Color::srgb(1.0, 0.35, 0.35),
        timing: TimingColors {
            early: ARCADE_CYAN,
            ideal: Color::srgb(0.30, 1.0, 0.40),
            late: Color::srgb(1.0, 0.60, 0.15),
            foul: Color::srgb(0.80, 0.78, 0.90),
            miss: Color::srgb(1.0, 0.40, 0.50),
            home_run: Color::srgb(1.0, 0.95, 0.20),
        },
    },
    type_tokens: TypeTokens {
        heading_font: FontFace::Pixel,
        body_font: FontFace::Default,
        numeral_font: FontFace::Pixel,
        sizes: TypeScale {
            display: 56.0,
            heading: 34.0,
            title: 24.0,
            body: 19.0,
            caption: 14.0,
        },
    },
    space: Space {
        xs: 4.0,
        sm: 8.0,
        md: 12.0,
        lg: 20.0,
        xl: 30.0,
    },
    edges: Edges {
        radius: 0.0,
        border_width: 3.0,
        strip_width: 0.0,
        shadow_offset: 4.0,
        focus_ring_width: 3.0,
        border_color: ARCADE_CYAN,
        edge_highlight: ARCADE_MAGENTA,
    },
    primary_button: ButtonStates {
        default: ButtonColors {
            background: ARCADE_MAGENTA,
            text: ARCADE_INK,
            border: ARCADE_MAGENTA,
        },
        hover: ButtonColors {
            background: Color::srgb(1.0, 0.48, 0.85),
            text: ARCADE_INK,
            border: ARCADE_CYAN,
        },
        pressed: ButtonColors {
            background: Color::srgb(0.55, 0.05, 0.40),
            text: ARCADE_TEXT,
            border: ARCADE_MAGENTA,
        },
        focused: ButtonColors {
            background: ARCADE_MAGENTA,
            text: ARCADE_INK,
            border: ARCADE_FOCUS,
        },
        disabled: ARCADE_DISABLED,
    },
    secondary_button: ARCADE_CONTROL,
    control: ARCADE_CONTROL,
};

/// The theme the interface is drawn with; kept in sync with `PlayerSettings.theme`.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ActiveTheme(pub ThemeId);

impl ActiveTheme {
    pub fn tokens(&self) -> &'static Theme {
        Theme::get(self.0)
    }
}

pub fn sync_active_theme(settings: Res<PlayerSettings>, mut active: ResMut<ActiveTheme>) {
    if settings.is_changed() {
        active.set_if_neq(ActiveTheme(settings.theme));
    }
}

/// CSS hex for a token color: `#rrggbb`, or `#rrggbbaa` when translucent.
pub fn css_hex(color: Color) -> String {
    let srgba = color.to_srgba();
    let byte = |channel: f32| (channel.clamp(0.0, 1.0) * 255.0).round() as u8;
    let rgb = format!(
        "#{:02x}{:02x}{:02x}",
        byte(srgba.red),
        byte(srgba.green),
        byte(srgba.blue)
    );
    if srgba.alpha < 1.0 {
        format!("{rgb}{:02x}", byte(srgba.alpha))
    } else {
        rgb
    }
}

/// The CSS custom properties the web shell's loading and failure page mirrors (research R11).
pub fn css_variables(theme: &Theme) -> Vec<(&'static str, String)> {
    let palette = theme.palette;
    vec![
        ("--backdrop-dim", css_hex(palette.backdrop_dim)),
        ("--surface", css_hex(palette.surface)),
        ("--surface-raised", css_hex(palette.surface_raised)),
        ("--surface-text", css_hex(palette.surface_text)),
        ("--muted-text", css_hex(palette.muted_text)),
        ("--accent", css_hex(palette.accent)),
        ("--accent-text", css_hex(palette.accent_text)),
        ("--focus-ring", css_hex(palette.focus_ring)),
        ("--danger", css_hex(palette.danger)),
        ("--border-color", css_hex(theme.edges.border_color)),
        ("--edge-highlight", css_hex(theme.edges.edge_highlight)),
        ("--radius", format!("{}px", theme.edges.radius)),
        ("--border-width", format!("{}px", theme.edges.border_width)),
        ("--strip-width", format!("{}px", theme.edges.strip_width)),
        (
            "--shadow-offset",
            format!("{}px", theme.edges.shadow_offset),
        ),
    ]
}

/// Field colors from `src/presentation/stadium.rs` that HUD surfaces can sit over.
pub const FIELD_DARKEST: Color = Color::srgb(0.08, 0.23, 0.21);
pub const FIELD_LIGHTEST: Color = Color::srgb(0.96, 0.96, 0.91);

/// WCAG 2.x relative luminance of an opaque color.
pub fn relative_luminance(color: Color) -> f32 {
    let linear = LinearRgba::from(color);
    0.2126 * linear.red + 0.7152 * linear.green + 0.0722 * linear.blue
}

/// WCAG contrast ratio between two opaque colors (1.0 to 21.0).
pub fn contrast_ratio(a: Color, b: Color) -> f32 {
    let (a, b) = (relative_luminance(a), relative_luminance(b));
    let (light, dark) = if a > b { (a, b) } else { (b, a) };
    (light + 0.05) / (dark + 0.05)
}

/// Composites a possibly translucent color over an opaque background in sRGB space.
pub fn blend_over(foreground: Color, background: Color) -> Color {
    let (fg, bg) = (foreground.to_srgba(), background.to_srgba());
    let alpha = fg.alpha;
    Color::srgb(
        fg.red * alpha + bg.red * (1.0 - alpha),
        fg.green * alpha + bg.green * (1.0 - alpha),
        fg.blue * alpha + bg.blue * (1.0 - alpha),
    )
}

/// The opaque colors a translucent surface can end up as: directly over the field (HUD) or over
/// the dimmed field (menus), for the darkest and lightest field colors.
pub fn composited_backgrounds(theme: &Theme, surface: Color) -> [Color; 4] {
    let dims = [
        blend_over(theme.palette.backdrop_dim, FIELD_DARKEST),
        blend_over(theme.palette.backdrop_dim, FIELD_LIGHTEST),
    ];
    [
        blend_over(surface, FIELD_DARKEST),
        blend_over(surface, FIELD_LIGHTEST),
        blend_over(surface, dims[0]),
        blend_over(surface, dims[1]),
    ]
}

/// The lowest contrast `text` reaches on `surface` over any field background.
pub fn min_contrast_on(theme: &Theme, text: Color, surface: Color) -> f32 {
    composited_backgrounds(theme, surface)
        .into_iter()
        .map(|background| contrast_ratio(text, background))
        .fold(f32::INFINITY, f32::min)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NORMAL_TEXT: f32 = 4.5;
    const LARGE_TEXT_OR_SHAPE: f32 = 3.0;

    fn implemented_themes() -> Vec<&'static Theme> {
        ThemeId::ALL.into_iter().map(Theme::get).collect()
    }

    /// The custom properties declared in the first CSS rule whose selector list contains
    /// `selector`, from `web/index.html`.
    fn css_rule(html: &str, selector: &str) -> Vec<(String, String)> {
        let start = html
            .match_indices('{')
            .find(|(index, _)| {
                let head = &html[..*index];
                // Selectors start after the previous rule, tag, or comment.
                let after = |found: Option<usize>, width: usize| found.map_or(0, |at| at + width);
                let begin = after(head.rfind(['}', '>']), 1).max(after(head.rfind("*/"), 2));
                let selectors = &head[begin..];
                selectors.split(',').any(|part| part.trim() == selector)
            })
            .map(|(index, _)| index + 1)
            .unwrap_or_else(|| panic!("no CSS rule for {selector}"));
        let body = &html[start..start + html[start..].find('}').expect("rule closes")];
        body.split(';')
            .filter_map(|declaration| declaration.split_once(':'))
            .map(|(name, value)| (name.trim().to_owned(), value.trim().to_owned()))
            .filter(|(name, _)| name.starts_with("--"))
            .collect()
    }

    #[test]
    fn web_shell_variables_match_the_tokens_for_every_theme() {
        let html = include_str!("../../web/index.html");
        let mut rules = vec![(":root".to_owned(), &BALLPARK)];
        for theme in implemented_themes() {
            let selector = format!("[data-theme=\"{}\"]", theme.id.storage_name());
            rules.push((selector, theme));
        }
        for (selector, theme) in rules {
            let selector = selector.as_str();
            let declared = css_rule(html, selector);
            for (name, value) in css_variables(theme) {
                let found = declared
                    .iter()
                    .find(|(declared_name, _)| declared_name == name)
                    .unwrap_or_else(|| panic!("{selector} lacks {name}"));
                assert_eq!(found.1, value, "{selector} {name}");
            }
        }
    }

    #[test]
    fn every_bundled_face_has_a_small_file_and_a_handle() {
        /// Research R4: each subset is at most 40 KB.
        const MAX_SUBSET_BYTES: u64 = 40 * 1024;
        assert_eq!(FontFace::Default.asset_path(), None);
        let mut handles = Vec::new();
        for face in FontFace::BUNDLED {
            let path = face.asset_path().expect("bundled faces have files");
            let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("assets")
                .join(path);
            let bytes = std::fs::metadata(&file)
                .unwrap_or_else(|_| panic!("{face:?}: {} missing", file.display()))
                .len();
            assert!(bytes <= MAX_SUBSET_BYTES, "{face:?} is {bytes} bytes");
            handles.push((face, Handle::<Font>::default()));
        }
        let fonts = GameFonts::from_handles(&handles);
        assert!(fonts.display.is_some() && fonts.condensed.is_some() && fonts.pixel.is_some());
        assert!(
            GameFonts::from_handles(&[]).display.is_none(),
            "built-in face until loaded"
        );
        for theme in implemented_themes() {
            let faces = [
                theme.type_tokens.heading_font,
                theme.type_tokens.body_font,
                theme.type_tokens.numeral_font,
            ];
            for face in faces {
                assert!(face == FontFace::Default || FontFace::BUNDLED.contains(&face));
            }
        }
    }

    #[test]
    fn web_shell_declares_and_precaches_every_bundled_face() {
        let html = include_str!("../../web/index.html");
        let worker = include_str!("../../web/service-worker.js");
        for face in FontFace::BUNDLED {
            let path = face.asset_path().unwrap();
            assert!(
                html.contains(&format!("url(\"assets/{path}\")")),
                "@font-face for {path}"
            );
            assert!(
                worker.contains(&format!("\"./assets/{path}\"")),
                "service worker precaches {path}"
            );
        }
    }

    /// Spec 012 T015: the game opens offline only if every sound it loads is in the list, and a
    /// file no longer there would stop the list from being saved at all.
    #[test]
    fn the_offline_list_names_every_sound_the_game_loads_and_no_other() {
        use crate::presentation::animation::SoundCue;
        let worker = include_str!("../../web/service-worker.js");
        let mut listed: Vec<&str> = worker
            .lines()
            .filter_map(|line| line.trim().strip_prefix("\"./assets/"))
            .filter_map(|line| line.strip_suffix("\","))
            .filter(|path| path.starts_with("audio/"))
            .collect();
        let mut loaded: Vec<&str> = SoundCue::ALL.iter().map(|cue| cue.asset_path()).collect();
        let mut files: Vec<String> = std::fs::read_dir(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/audio"),
        )
        .unwrap()
        .map(|entry| format!("audio/{}", entry.unwrap().file_name().to_string_lossy()))
        .collect();
        listed.sort_unstable();
        loaded.sort_unstable();
        files.sort_unstable();
        assert_eq!(listed, loaded);
        assert_eq!(files, loaded, "no unused sound in assets/audio");
    }

    #[test]
    fn css_hex_is_lowercase_and_carries_alpha_only_when_translucent() {
        assert_eq!(css_hex(Color::srgb(1.0, 0.5, 0.0)), "#ff8000");
        assert_eq!(css_hex(Color::srgba(0.0, 0.0, 0.0, 0.5)), "#00000080");
    }

    #[test]
    fn ballpark_is_implemented_and_the_default() {
        let themes = implemented_themes();
        assert!(themes.iter().any(|theme| theme.id == ThemeId::Ballpark));
        assert_eq!(ActiveTheme::default().tokens().id, ThemeId::Ballpark);
        for theme in &themes {
            assert_eq!(Theme::get(theme.id).id, theme.id);
        }
    }

    #[test]
    fn all_four_themes_are_implemented_and_distinct() {
        let themes = implemented_themes();
        assert_eq!(themes.len(), 4);
        for (index, theme) in themes.iter().enumerate() {
            assert_eq!(theme.id, ThemeId::ALL[index]);
            for other in &themes[index + 1..] {
                assert_ne!(theme.palette, other.palette, "{:?}", theme.id);
            }
        }
        assert_eq!(
            Theme::get(ThemeId::Minimal).type_tokens.heading_font,
            FontFace::Default
        );
        assert!(Theme::get(ThemeId::Broadcast).edges.strip_width > 0.0);
        assert!(Theme::get(ThemeId::Arcade).edges.shadow_offset > 0.0);
    }

    #[test]
    fn every_theme_defines_ordered_type_space_and_edges() {
        for theme in implemented_themes() {
            let sizes = theme.type_tokens.sizes;
            assert!(
                sizes.display > sizes.heading
                    && sizes.heading > sizes.title
                    && sizes.title > sizes.body
                    && sizes.body > sizes.caption
                    && sizes.caption > 0.0,
                "{:?} type order",
                theme.id
            );
            for (size, reference) in [
                (sizes.display, 64.0),
                (sizes.heading, 40.0),
                (sizes.title, 26.0),
                (sizes.body, 20.0),
                (sizes.caption, 15.0),
            ] {
                assert!(
                    (size / reference - 1.0).abs() <= 0.2,
                    "{:?} size {size} strays more than 20% from {reference}",
                    theme.id
                );
            }
            let space = theme.space;
            assert!(
                0.0 < space.xs
                    && space.xs < space.sm
                    && space.sm < space.md
                    && space.md < space.lg
                    && space.lg < space.xl,
                "{:?} spacing order",
                theme.id
            );
            let edges = theme.edges;
            assert!(edges.radius >= 0.0 && edges.border_width >= 0.0);
            assert!(edges.strip_width >= 0.0 && edges.shadow_offset >= 0.0);
            assert!(edges.focus_ring_width >= 2.0, "{:?} focus ring", theme.id);
            assert!(
                theme.palette.backdrop_dim.alpha() > 0.0
                    && theme.palette.backdrop_dim.alpha() < 1.0,
                "{:?} backdrop must dim, not hide, the field",
                theme.id
            );
        }
    }

    #[test]
    fn text_and_accent_meet_contrast_on_every_surface() {
        for theme in implemented_themes() {
            let palette = theme.palette;
            for surface in [palette.surface, palette.surface_raised] {
                for (name, text) in [
                    ("surface_text", palette.surface_text),
                    ("muted_text", palette.muted_text),
                    // Accent is also text: the controls list keys and scoreboard numerals.
                    ("accent", palette.accent),
                ] {
                    let ratio = min_contrast_on(theme, text, surface);
                    assert!(ratio >= NORMAL_TEXT, "{:?} {name}: {ratio:.2}", theme.id);
                }
                for kind in TimingKind::ALL {
                    let ratio = min_contrast_on(theme, palette.timing.get(kind), surface);
                    assert!(
                        ratio >= NORMAL_TEXT,
                        "{:?} timing {kind:?}: {ratio:.2}",
                        theme.id
                    );
                }
                let danger = min_contrast_on(theme, palette.danger, surface);
                assert!(
                    danger >= LARGE_TEXT_OR_SHAPE,
                    "{:?} danger heading",
                    theme.id
                );
            }
            let accent = min_contrast_on(theme, palette.accent_text, palette.accent);
            assert!(
                accent >= NORMAL_TEXT,
                "{:?} accent_text: {accent:.2}",
                theme.id
            );
            let secondary = min_contrast_on(theme, palette.secondary_text, palette.secondary);
            assert!(
                secondary >= NORMAL_TEXT,
                "{:?} secondary_text: {secondary:.2}",
                theme.id
            );
        }
    }

    #[test]
    fn focus_ring_stands_out_from_surface_and_backdrop() {
        for theme in implemented_themes() {
            let ring = theme.palette.focus_ring;
            let on_surface = min_contrast_on(theme, ring, theme.palette.surface);
            assert!(
                on_surface >= LARGE_TEXT_OR_SHAPE,
                "{:?}: {on_surface:.2}",
                theme.id
            );
            for field in [FIELD_DARKEST, FIELD_LIGHTEST] {
                let dim = blend_over(theme.palette.backdrop_dim, field);
                let ratio = contrast_ratio(ring, dim);
                assert!(
                    ratio >= LARGE_TEXT_OR_SHAPE,
                    "{:?} on backdrop: {ratio:.2}",
                    theme.id
                );
            }
        }
    }

    #[test]
    fn button_states_are_readable_and_pairwise_distinct() {
        for theme in implemented_themes() {
            for kind in ButtonKind::ALL {
                let states = theme.buttons(kind);
                for state in ButtonState::ALL {
                    let colors = states.get(state);
                    let ratio = min_contrast_on(theme, colors.text, colors.background);
                    assert!(
                        ratio >= NORMAL_TEXT,
                        "{:?} {kind:?} {state:?}: {ratio:.2}",
                        theme.id
                    );
                }
                for (index, a) in ButtonState::ALL.iter().enumerate() {
                    for b in &ButtonState::ALL[index + 1..] {
                        assert_ne!(
                            states.get(*a),
                            states.get(*b),
                            "{:?} {kind:?} {a:?} and {b:?} look the same",
                            theme.id
                        );
                    }
                }
                assert_ne!(
                    states.focused.border, states.default.border,
                    "{:?} {kind:?} focus must change the outline",
                    theme.id
                );
            }
        }
    }

    #[test]
    fn six_timing_colors_are_distinct() {
        for theme in implemented_themes() {
            let colors: Vec<_> = TimingKind::ALL
                .iter()
                .map(|kind| theme.palette.timing.get(*kind))
                .collect();
            for (index, a) in colors.iter().enumerate() {
                for b in &colors[index + 1..] {
                    assert_ne!(a, b, "{:?} timing colors repeat", theme.id);
                }
            }
        }
    }

    #[test]
    fn contrast_helpers_match_wcag_reference_values() {
        let black = Color::srgb(0.0, 0.0, 0.0);
        let white = Color::srgb(1.0, 1.0, 1.0);
        assert!((contrast_ratio(black, white) - 21.0).abs() < 0.01);
        assert!((contrast_ratio(white, white) - 1.0).abs() < 0.001);
        let half = blend_over(Color::srgba(1.0, 1.0, 1.0, 0.5), black);
        assert!((half.to_srgba().red - 0.5).abs() < 0.001);
    }

    #[test]
    fn home_runs_use_the_home_run_color_whatever_the_timing() {
        assert_eq!(
            TimingKind::of(TimingClass::Ideal, Outcome::HomeRun),
            TimingKind::HomeRun
        );
        assert_eq!(
            TimingKind::of(TimingClass::Late, Outcome::InPlay),
            TimingKind::Late
        );
        assert_eq!(
            TimingKind::of(TimingClass::Miss, Outcome::Miss),
            TimingKind::Miss
        );
    }
}
