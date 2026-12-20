//! Role components and the one restyle system.
//!
//! Interface entities say what they are (a surface, heading text, a primary button) and the
//! restyle system paints them from the active theme. Switching the theme or interface size
//! restyles entities in place, so nothing is respawned and no entrance animation or sound replays.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::text::FontSize;

use super::widgets::WidgetState;
use crate::presentation::theme::{
    ActiveTheme, ButtonKind, GameFonts, Theme, TimingKind, TypeSize, blend_over, zones,
};

/// A painted container.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum SurfaceRole {
    /// Full-screen dim behind menu panels.
    Backdrop,
    /// Panel and HUD background.
    Surface,
    /// Table header, stepper track, sample preview.
    Raised,
    /// Highlight such as the NEW BEST badge.
    Accent,
    /// Second highlight, such as Broadcast's red tag blocks.
    Secondary,
    /// Warning fill in the theme's danger red, such as the load meter's over part.
    Danger,
    /// Lit load-meter segment in the tap part: the theme's ideal green faded into the track, a
    /// soft color for a low load.
    LoadLow,
    /// Lit load-meter segment in the perfect part: the theme's ideal green.
    LoadGood,
    /// A meter mark, such as the load meter's part notches: the theme's main text color, so it
    /// stands apart from every fill.
    Mark,
    /// Unlit bar segment: a flat raised-color block with no frame or rounding, so a row
    /// of them reads as an empty bar rather than as outlined glyphs.
    Track,
    /// Layout-only container: no fill and no border.
    Clear,
}

/// A spacing token from the theme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpaceSize {
    Xs,
    Sm,
    Md,
    Lg,
    Xl,
}

impl SpaceSize {
    pub fn of(self, theme: &Theme) -> f32 {
        let space = theme.space;
        match self {
            SpaceSize::Xs => space.xs,
            SpaceSize::Sm => space.sm,
            SpaceSize::Md => space.md,
            SpaceSize::Lg => space.lg,
            SpaceSize::Xl => space.xl,
        }
    }
}

/// Padding and child gap from spacing tokens.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpacingRole {
    pub padding: Option<SpaceSize>,
    pub gap: Option<SpaceSize>,
    /// A wider gap between columns than between rows, where a grid needs one.
    pub column_gap: Option<SpaceSize>,
}

impl SpacingRole {
    pub const fn padded(padding: SpaceSize, gap: SpaceSize) -> Self {
        Self {
            padding: Some(padding),
            gap: Some(gap),
            column_gap: None,
        }
    }

    pub const fn gap(gap: SpaceSize) -> Self {
        Self {
            padding: None,
            gap: Some(gap),
            column_gap: None,
        }
    }

    /// Like [`Self::padded`], with `column_gap` between columns instead of `gap`.
    pub const fn with_column_gap(self, column_gap: SpaceSize) -> Self {
        Self {
            column_gap: Some(column_gap),
            ..self
        }
    }
}

/// Which theme face a text uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaceRole {
    Heading,
    Body,
    Numeral,
}

/// Text color role.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextTone {
    Primary,
    Muted,
    Accent,
    OnAccent,
    OnSecondary,
    Danger,
    Timing(TimingKind),
}

/// Styled text outside buttons.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextRole {
    pub size: TypeSize,
    pub tone: TextTone,
    pub face: FaceRole,
}

impl TextRole {
    pub const fn new(size: TypeSize, tone: TextTone, face: FaceRole) -> Self {
        Self { size, tone, face }
    }

    pub const fn body(tone: TextTone) -> Self {
        Self::new(TypeSize::Body, tone, FaceRole::Body)
    }
}

/// A fixed size from spacing tokens, for bars and tracks that have no text to size them. Only
/// read on entities that also carry a [`SurfaceRole`].
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct SizeRole {
    pub width: Option<SpaceSize>,
    pub height: Option<SpaceSize>,
}

/// Shape of a timing-meter marker; each timing class has its own so the meter never relies on
/// color alone (FR-016).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MarkerShape {
    Circle,
    Diamond,
    Square,
    Bar,
}

impl MarkerShape {
    pub fn of(kind: TimingKind) -> Self {
        match kind {
            TimingKind::Early => MarkerShape::Circle,
            TimingKind::Ideal | TimingKind::HomeRun => MarkerShape::Diamond,
            TimingKind::Late => MarkerShape::Square,
            TimingKind::Foul | TimingKind::Miss => MarkerShape::Bar,
        }
    }

    /// Width and height as spacing tokens.
    fn size(self) -> (SpaceSize, SpaceSize) {
        match self {
            MarkerShape::Bar => (SpaceSize::Xs, SpaceSize::Xl),
            MarkerShape::Circle | MarkerShape::Diamond | MarkerShape::Square => {
                (SpaceSize::Lg, SpaceSize::Lg)
            }
        }
    }
}

/// A timing-meter marker or band filled with a timing color.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct MarkerRole {
    pub kind: TimingKind,
    pub shape: MarkerShape,
}

/// A button, stepper arrow, or toggle; colors follow its [`WidgetState`].
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct ButtonRole {
    pub kind: ButtonKind,
}

/// Text inside a button; its color follows the parent button's state.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct ButtonLabel {
    pub size: TypeSize,
}

fn font(theme: &Theme, fonts: &GameFonts, role: FaceRole, size: TypeSize) -> TextFont {
    let face = match role {
        FaceRole::Heading => theme.type_tokens.heading_font,
        FaceRole::Body => theme.type_tokens.body_font,
        FaceRole::Numeral => theme.type_tokens.numeral_font,
    };
    TextFont {
        font: fonts.source(face),
        font_size: FontSize::Px(theme.type_tokens.sizes.get(size)),
        ..default()
    }
}

pub fn text_color(theme: &Theme, tone: TextTone) -> Color {
    let palette = theme.palette;
    match tone {
        TextTone::Primary => palette.surface_text,
        TextTone::Muted => palette.muted_text,
        TextTone::Accent => palette.accent,
        TextTone::OnAccent => palette.accent_text,
        TextTone::OnSecondary => palette.secondary_text,
        TextTone::Danger => palette.danger,
        TextTone::Timing(kind) => palette.timing.get(kind),
    }
}

/// How much of the ideal green the tap part's soft fill keeps over the track.
const LOAD_LOW_STRENGTH: f32 = 0.5;

fn surface_colors(theme: &Theme, role: SurfaceRole) -> (Color, Color) {
    let palette = theme.palette;
    let border = theme.edges.border_color;
    match role {
        SurfaceRole::Backdrop => (palette.backdrop_dim, Color::NONE),
        SurfaceRole::Surface => (palette.surface, border),
        SurfaceRole::Raised => (palette.surface_raised, border),
        SurfaceRole::Accent => (palette.accent, palette.accent),
        SurfaceRole::Secondary => (palette.secondary, palette.secondary),
        SurfaceRole::Danger => (palette.danger, palette.danger),
        SurfaceRole::LoadLow => {
            let soft = blend_over(
                palette.timing.ideal.with_alpha(LOAD_LOW_STRENGTH),
                palette.surface_raised,
            );
            (soft, soft)
        }
        SurfaceRole::LoadGood => (palette.timing.ideal, palette.timing.ideal),
        SurfaceRole::Mark => (palette.surface_text, palette.surface_text),
        SurfaceRole::Track => (palette.surface_raised, palette.surface_raised),
        SurfaceRole::Clear => (Color::NONE, Color::NONE),
    }
}

/// Theme edge treatments a surface gets: Broadcast's colored left strip and Arcade's hard
/// offset shadow. Only main surfaces (panels and HUD boxes) carry them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EdgeTreatment {
    pub strip: f32,
    pub shadow_offset: f32,
}

impl EdgeTreatment {
    /// The shadow to draw; empty when the theme has none, so switching themes clears it.
    fn shadow(self, theme: &Theme) -> BoxShadow {
        if self.shadow_offset <= 0.0 {
            return BoxShadow::default();
        }
        let offset = Val::Px(self.shadow_offset);
        BoxShadow::new(
            theme.edges.edge_highlight,
            offset,
            offset,
            Val::ZERO,
            Val::ZERO,
        )
    }
}

pub fn edge_treatment(theme: &Theme, role: SurfaceRole) -> EdgeTreatment {
    if role == SurfaceRole::Surface {
        EdgeTreatment {
            strip: theme.edges.strip_width,
            shadow_offset: theme.edges.shadow_offset,
        }
    } else {
        EdgeTreatment {
            strip: 0.0,
            shadow_offset: 0.0,
        }
    }
}

fn set_if_changed<T: PartialEq>(target: &mut Mut<T>, value: T) {
    if **target != value {
        **target = value;
    }
}

type SurfaceQuery<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        Ref<'static, SurfaceRole>,
        Option<Ref<'static, SpacingRole>>,
        Option<Ref<'static, SizeRole>>,
        &'static mut Node,
        &'static mut BackgroundColor,
        &'static mut BorderColor,
    ),
    Without<ButtonRole>,
>;

type ButtonQuery<'w, 's> = Query<
    'w,
    's,
    (
        Ref<'static, ButtonRole>,
        Ref<'static, WidgetState>,
        &'static mut Node,
        &'static mut BackgroundColor,
        &'static mut BorderColor,
        Option<&'static Children>,
    ),
    Without<SurfaceRole>,
>;

type LabelQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static ButtonLabel,
        &'static mut TextFont,
        &'static mut TextColor,
    ),
    Without<TextRole>,
>;

type MarkerQuery<'w, 's> = Query<
    'w,
    's,
    (
        Ref<'static, MarkerRole>,
        &'static mut Node,
        &'static mut BackgroundColor,
        &'static mut UiTransform,
    ),
    (Without<SurfaceRole>, Without<ButtonRole>),
>;

type SpacingQuery<'w, 's> = Query<
    'w,
    's,
    (Ref<'static, SpacingRole>, &'static mut Node),
    (
        Without<SurfaceRole>,
        Without<ButtonRole>,
        Without<MarkerRole>,
    ),
>;

type TextQuery<'w, 's> = Query<
    'w,
    's,
    (
        Ref<'static, TextRole>,
        &'static mut TextFont,
        &'static mut TextColor,
    ),
    Without<ButtonLabel>,
>;

/// Every role-tagged entity the restyle system paints.
#[derive(SystemParam)]
pub struct RoleQueries<'w, 's> {
    surfaces: SurfaceQuery<'w, 's>,
    spacing: SpacingQuery<'w, 's>,
    texts: TextQuery<'w, 's>,
    buttons: ButtonQuery<'w, 's>,
    labels: LabelQuery<'w, 's>,
    markers: MarkerQuery<'w, 's>,
}

/// Applies theme tokens to role-tagged entities when the theme, fonts, or `UiScale` change,
/// when a role is added or changed, or when a button's state changes.
pub fn restyle(
    mut commands: Commands,
    active: Res<ActiveTheme>,
    fonts: Res<GameFonts>,
    ui_scale: Option<Res<UiScale>>,
    roles: RoleQueries,
) {
    let RoleQueries {
        mut surfaces,
        mut spacing,
        mut texts,
        mut buttons,
        mut labels,
        mut markers,
    } = roles;
    let theme = active.tokens();
    let force = active.is_changed()
        || fonts.is_changed()
        || ui_scale.as_ref().is_some_and(|scale| scale.is_changed());
    let px = Val::Px;

    let apply_spacing = |node: &mut Node, role: &SpacingRole| {
        if let Some(padding) = role.padding {
            node.padding = UiRect::all(px(padding.of(theme)));
        }
        if let Some(gap) = role.gap {
            node.row_gap = px(gap.of(theme));
            node.column_gap = px(gap.of(theme));
        }
        if let Some(column_gap) = role.column_gap {
            node.column_gap = px(column_gap.of(theme));
        }
    };

    for (entity, role, spacing_role, size_role, mut node, mut background, mut border) in
        &mut surfaces
    {
        let spacing_changed = spacing_role.as_ref().is_some_and(|role| role.is_changed());
        let size_changed = size_role.as_ref().is_some_and(|role| role.is_changed());
        if !(force || role.is_changed() || spacing_changed || size_changed) {
            continue;
        }
        if let Some(spacing_role) = &spacing_role {
            apply_spacing(&mut node, spacing_role);
        }
        if let Some(size_role) = &size_role {
            if let Some(width) = size_role.width {
                node.width = px(width.of(theme));
            }
            if let Some(height) = size_role.height {
                node.height = px(height.of(theme));
            }
        }
        let (fill, edge) = surface_colors(theme, *role);
        let edges = edge_treatment(theme, *role);
        set_if_changed(&mut background, BackgroundColor(fill));
        let mut border_color = BorderColor::all(edge);
        if edges.strip > 0.0 {
            border_color.left = theme.edges.edge_highlight;
        }
        set_if_changed(&mut border, border_color);
        let framed = matches!(*role, SurfaceRole::Surface | SurfaceRole::Raised);
        let width = if framed {
            theme.edges.border_width
        } else {
            0.0
        };
        let radius = if matches!(
            *role,
            SurfaceRole::Backdrop | SurfaceRole::Clear | SurfaceRole::Track
        ) {
            0.0
        } else {
            theme.edges.radius
        };
        node.border = UiRect::all(px(width));
        if edges.strip > 0.0 {
            node.border.left = px(edges.strip);
        }
        node.border_radius = BorderRadius::all(px(radius));
        commands.entity(entity).try_insert(edges.shadow(theme));
    }

    for (role, mut node) in &mut spacing {
        if force || role.is_changed() {
            apply_spacing(&mut node, &role);
        }
    }

    for (role, mut text_font, mut color) in &mut texts {
        if !(force || role.is_changed()) {
            continue;
        }
        *text_font = font(theme, &fonts, role.face, role.size);
        set_if_changed(&mut color, TextColor(text_color(theme, role.tone)));
    }

    for (role, state, mut node, mut background, mut border, children) in &mut buttons {
        if !(force || role.is_changed() || state.is_changed()) {
            continue;
        }
        let colors = theme.buttons(role.kind).get(state.button_state());
        set_if_changed(&mut background, BackgroundColor(colors.background));
        set_if_changed(&mut border, BorderColor::all(colors.border));
        node.border = UiRect::all(px(theme.edges.border_width));
        node.border_radius = BorderRadius::all(px(theme.edges.radius));
        node.padding = UiRect::axes(px(theme.space.lg), px(theme.space.sm));
        for child in children.into_iter().flatten() {
            if let Ok((label, mut text_font, mut color)) = labels.get_mut(*child) {
                *text_font = font(theme, &fonts, FaceRole::Body, label.size);
                set_if_changed(&mut color, TextColor(colors.text));
            }
        }
    }

    for (role, mut node, mut background, mut transform) in &mut markers {
        if !(force || role.is_changed()) {
            continue;
        }
        let (width, height) = role.shape.size();
        node.width = px(width.of(theme));
        node.height = px(height.of(theme));
        node.border_radius = match role.shape {
            MarkerShape::Circle => BorderRadius::all(Val::Percent(zones::HALF)),
            MarkerShape::Diamond | MarkerShape::Square | MarkerShape::Bar => BorderRadius::ZERO,
        };
        let rotation = match role.shape {
            MarkerShape::Diamond => Rot2::FRAC_PI_4,
            MarkerShape::Circle | MarkerShape::Square | MarkerShape::Bar => Rot2::IDENTITY,
        };
        set_if_changed(
            &mut background,
            BackgroundColor(theme.palette.timing.get(role.kind)),
        );
        // Markers center on their `left` position.
        set_if_changed(
            &mut transform,
            UiTransform {
                translation: Val2::new(Val::Percent(-zones::HALF), Val::Percent(-zones::HALF)),
                rotation,
                ..UiTransform::IDENTITY
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::*;
    use bevy::text::FontSize;

    use super::{
        ButtonLabel, ButtonRole, FaceRole, SurfaceRole, TextRole, TextTone, restyle, surface_colors,
    };
    use crate::platform::persistence::ThemeId;
    use crate::presentation::theme::{
        ActiveTheme, BALLPARK, ButtonKind, ButtonState, GameFonts, Theme, TypeSize, contrast_ratio,
    };
    use crate::presentation::ui::widgets::WidgetState;

    fn app() -> App {
        let mut app = App::new();
        app.init_resource::<ActiveTheme>()
            .init_resource::<GameFonts>()
            .add_systems(Update, restyle);
        app
    }

    /// Straight-line distance between two colors in sRGB, 0 (same) to about 1.7.
    fn rgb_distance(a: Color, b: Color) -> f32 {
        let (a, b) = (a.to_srgba(), b.to_srgba());
        ((a.red - b.red).powi(2) + (a.green - b.green).powi(2) + (a.blue - b.blue).powi(2)).sqrt()
    }

    #[test]
    fn load_meter_parts_and_notches_read_apart_in_every_theme() {
        for id in ThemeId::ALL {
            let theme = Theme::get(id);
            let fill = |role| surface_colors(theme, role).0;
            let track = fill(SurfaceRole::Track);
            let low = fill(SurfaceRole::LoadLow);
            let good = fill(SurfaceRole::LoadGood);
            let over = fill(SurfaceRole::Danger);
            let mark = fill(SurfaceRole::Mark);
            // Lit stands out from unlit, and the soft part is darker than the green one, so the
            // fill also reads in grayscale.
            let lit_contrast = contrast_ratio(low, track);
            assert!(
                lit_contrast >= 2.0,
                "{id:?} soft vs track {lit_contrast:.2}"
            );
            let step = contrast_ratio(good, low);
            assert!(step >= 1.5, "{id:?} green vs soft {step:.2}");
            for (name, a, b) in [
                ("soft/green", low, good),
                ("green/red", good, over),
                ("soft/red", low, over),
                ("notch/soft", mark, low),
                ("notch/green", mark, good),
                ("notch/red", mark, over),
            ] {
                let apart = rgb_distance(a, b);
                assert!(apart >= 0.3, "{id:?} {name} only {apart:.2} apart");
            }
        }
    }

    #[test]
    fn roles_are_painted_from_tokens_when_added() {
        let mut app = app();
        let panel = app
            .world_mut()
            .spawn((
                SurfaceRole::Surface,
                Node::default(),
                BackgroundColor::default(),
                BorderColor::default(),
            ))
            .id();
        let heading = app
            .world_mut()
            .spawn((
                Text::new("Paused"),
                TextRole::new(TypeSize::Heading, TextTone::Primary, FaceRole::Heading),
            ))
            .id();
        app.update();

        let world = app.world();
        assert_eq!(
            world.get::<BackgroundColor>(panel).unwrap().0,
            BALLPARK.palette.surface
        );
        assert_eq!(
            world.get::<TextFont>(heading).unwrap().font_size,
            FontSize::Px(BALLPARK.type_tokens.sizes.heading)
        );
        assert_eq!(
            world.get::<TextColor>(heading).unwrap().0,
            BALLPARK.palette.surface_text
        );
    }

    #[test]
    fn button_colors_follow_widget_state_and_label() {
        let mut app = app();
        let button = app
            .world_mut()
            .spawn((
                ButtonRole {
                    kind: ButtonKind::Primary,
                },
                WidgetState::default(),
                Node::default(),
                BackgroundColor::default(),
                BorderColor::default(),
            ))
            .with_child((
                Text::new("Start"),
                ButtonLabel {
                    size: TypeSize::Body,
                },
            ))
            .id();
        app.update();
        assert_eq!(
            app.world().get::<BackgroundColor>(button).unwrap().0,
            BALLPARK.primary_button.get(ButtonState::Default).background
        );

        app.world_mut()
            .get_mut::<WidgetState>(button)
            .unwrap()
            .hovered = true;
        app.update();
        assert_eq!(
            app.world().get::<BackgroundColor>(button).unwrap().0,
            BALLPARK.primary_button.get(ButtonState::Hover).background
        );
        let label = app.world().get::<Children>(button).unwrap()[0];
        assert_eq!(
            app.world().get::<TextColor>(label).unwrap().0,
            BALLPARK.primary_button.get(ButtonState::Hover).text
        );
    }

    #[test]
    fn broadcast_strip_and_arcade_shadow_follow_the_theme() {
        let mut app = app();
        let panel = app
            .world_mut()
            .spawn((
                SurfaceRole::Surface,
                Node::default(),
                BackgroundColor::default(),
                BorderColor::default(),
            ))
            .id();
        let raised = app
            .world_mut()
            .spawn((
                SurfaceRole::Raised,
                Node::default(),
                BackgroundColor::default(),
                BorderColor::default(),
            ))
            .id();
        let shadow = |app: &App, entity| app.world().get::<BoxShadow>(entity).cloned();

        app.world_mut().resource_mut::<ActiveTheme>().0 = ThemeId::Broadcast;
        app.update();
        let broadcast = ActiveTheme(ThemeId::Broadcast).tokens();
        let node = app.world().get::<Node>(panel).unwrap();
        assert_eq!(node.border.left, Val::Px(broadcast.edges.strip_width));
        assert_eq!(node.border.right, Val::Px(broadcast.edges.border_width));
        assert_eq!(
            app.world().get::<BorderColor>(panel).unwrap().left,
            broadcast.edges.edge_highlight
        );
        assert_eq!(
            app.world().get::<Node>(raised).unwrap().border.left,
            Val::Px(broadcast.edges.border_width),
            "only main surfaces get the strip"
        );
        assert!(shadow(&app, panel).unwrap().is_empty());

        app.world_mut().resource_mut::<ActiveTheme>().0 = ThemeId::Arcade;
        app.update();
        let arcade = ActiveTheme(ThemeId::Arcade).tokens();
        let drawn = shadow(&app, panel).unwrap();
        assert_eq!(drawn.len(), 1);
        assert_eq!(drawn[0].x_offset, Val::Px(arcade.edges.shadow_offset));
        assert_eq!(drawn[0].blur_radius, Val::ZERO, "a hard shadow");
        assert_eq!(drawn[0].color, arcade.edges.edge_highlight);
        assert!(shadow(&app, raised).unwrap().is_empty());

        app.world_mut().resource_mut::<ActiveTheme>().0 = ThemeId::Ballpark;
        app.update();
        assert!(shadow(&app, panel).unwrap().is_empty(), "cleared on switch");
        assert_eq!(
            app.world().get::<Node>(panel).unwrap().border.left,
            Val::Px(BALLPARK.edges.border_width)
        );
    }

    #[test]
    fn theme_switch_restyles_in_place() {
        let mut app = app();
        let panel = app
            .world_mut()
            .spawn((
                SurfaceRole::Raised,
                Node::default(),
                BackgroundColor::default(),
                BorderColor::default(),
            ))
            .id();
        app.update();
        app.world_mut().resource_mut::<ActiveTheme>().0 = ThemeId::Arcade;
        app.update();
        assert_eq!(
            app.world().get::<BackgroundColor>(panel).unwrap().0,
            ActiveTheme(ThemeId::Arcade).tokens().palette.surface_raised
        );
        assert!(
            app.world().get_entity(panel).is_ok(),
            "restyled, not respawned"
        );
    }
}
