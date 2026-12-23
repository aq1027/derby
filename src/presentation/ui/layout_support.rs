//! Test support: the whole interface laid out by Bevy's own layout and text systems, with the
//! bundled fonts, so a test can measure what fits without a browser.

use bevy::camera::{ComputedCameraValues, RenderTargetInfo};
use bevy::prelude::*;
use bevy::window::{PrimaryWindow, WindowResolution};

use super::settings::{BatPicture, BatterPicture};
use super::{GameplayUiPlugin, UiScreen, screens::MenuScreen, widgets::UiButton};
use crate::app::{AssetsReady, build_app};
use crate::platform::persistence::PlayerSettings;
use crate::presentation::animation::PlaySound;
use crate::presentation::theme::{FontFace, GameFonts};
use crate::presentation::touch::InputMode;

/// The window shapes every screen must fit: the smallest desktop window, and phones held sideways.
pub const SCREENS: [(u32, u32, bool); 4] = [
    (960, 540, false),
    (844, 390, true),
    (863, 360, true),
    (740, 360, true),
];

/// The window shapes Settings must fit in every tab (spec 011 FR-012): [`SCREENS`], computer
/// windows, and tablets held sideways.
pub const FIT_LIST: [(u32, u32, bool); 9] = [
    SCREENS[0],
    SCREENS[1],
    SCREENS[2],
    SCREENS[3],
    (1280, 720, false),
    (1366, 768, false),
    (1920, 1080, false),
    (1024, 640, true),
    (1194, 834, true),
];

/// The game on its title, laid out in a window of this size, with touch controls or without.
pub fn laid_out_app(width: u32, height: u32, touch: bool, settings: PlayerSettings) -> App {
    let mut app = build_app();
    app.add_plugins((
        AssetPlugin::default(),
        bevy::input::InputPlugin,
        bevy::image::ImagePlugin::default(),
        bevy::image::TextureAtlasPlugin,
        bevy::text::TextPlugin,
        bevy::ui::UiPlugin,
    ))
    .add_message::<PlaySound>()
    .add_plugins(GameplayUiPlugin)
    .insert_resource(InputMode::new(touch))
    .insert_resource(settings);
    let fonts: Vec<(FontFace, Handle<Font>)> = FontFace::BUNDLED
        .into_iter()
        .map(|face| {
            let path = face.asset_path().expect("a bundled face has a file");
            let bytes = std::fs::read(format!("assets/{path}")).expect("the font file");
            let font = Font::from_bytes(bytes);
            (
                face,
                app.world_mut().resource_mut::<Assets<Font>>().add(font),
            )
        })
        .collect();
    app.insert_resource(GameFonts::from_handles(&fonts));
    app.world_mut().spawn((
        Camera2d,
        Camera {
            computed: ComputedCameraValues {
                target_info: Some(RenderTargetInfo {
                    physical_size: UVec2::new(width, height),
                    scale_factor: 1.0,
                }),
                ..default()
            },
            ..default()
        },
    ));
    app.world_mut().spawn((
        Window {
            resolution: WindowResolution::new(width, height),
            ..default()
        },
        PrimaryWindow,
    ));
    app.finish();
    app.cleanup();
    app.world_mut().write_message(AssetsReady);
    settle(&mut app);
    app
}

/// Runs enough frames for styles, text and layout to catch up with a change.
pub fn settle(app: &mut App) {
    for _ in 0..4 {
        app.update();
    }
}

/// Where a laid-out node is drawn, in pixels.
pub fn drawn_rect(world: &World, entity: Entity) -> Rect {
    let node = world.get::<ComputedNode>(entity).expect("a UI node");
    let center = world.get::<UiGlobalTransform>(entity).expect("laid out");
    Rect::from_center_size(center.translation, node.size())
}

/// `root`'s shown descendants, depth first.
pub fn shown_descendants(world: &World, root: Entity) -> Vec<Entity> {
    let mut found = Vec::new();
    let mut stack = vec![root];
    while let Some(entity) = stack.pop() {
        if world
            .get::<Node>(entity)
            .is_some_and(|node| node.display == Display::None)
        {
            continue;
        }
        found.push(entity);
        if let Some(children) = world.get::<Children>(entity) {
            stack.extend(children.iter().rev());
        }
    }
    found
}

/// Checks that a menu's panel and everything in it is on the screen and that no two buttons or
/// texts, nor the two pictures, run into each other.
pub fn assert_menu_fits(app: &mut App, screen: UiScreen, context: &str) {
    let world = app.world_mut();
    let window = world.query::<&Window>().single(world).expect("a window");
    let window = Rect::new(0.0, 0.0, window.width(), window.height());
    let root = world
        .query::<(Entity, &MenuScreen)>()
        .iter(world)
        .find(|(_, menu)| menu.0 == screen)
        .map(|(entity, _)| entity)
        .expect("the menu");
    let world = app.world();
    let panel = world.get::<Children>(root).expect("a panel")[0];
    let inside = |outer: Rect, inner: Rect| {
        inner.min.cmpge(outer.min - 0.5).all() && inner.max.cmple(outer.max + 0.5).all()
    };
    let panel_rect = drawn_rect(world, panel);
    assert!(inside(window, panel_rect), "{context}: {panel_rect:?}");
    let mut pieces: Vec<(Rect, String)> = Vec::new();
    for entity in shown_descendants(world, panel) {
        let rect = drawn_rect(world, entity);
        let text = world.get::<Text>(entity).map(|text| text.0.clone());
        let in_button = world
            .get::<ChildOf>(entity)
            .is_some_and(|parent| world.get::<UiButton>(parent.parent()).is_some());
        let name = match (&text, world.get::<UiButton>(entity)) {
            (Some(text), _) if !text.is_empty() && !in_button => text.clone(),
            (_, Some(button)) => format!("{:?}", button.action),
            _ if world.get::<BatPicture>(entity).is_some() => "the bat's picture".to_owned(),
            _ if world.get::<BatterPicture>(entity).is_some() => "the batter's picture".to_owned(),
            _ => continue,
        };
        assert!(
            inside(panel_rect, rect),
            "{context}: {name:?} at {rect:?} leaves the panel {panel_rect:?}"
        );
        for (other, other_name) in &pieces {
            let shared = rect.intersect(*other);
            assert!(
                shared.width() < 0.5 || shared.height() < 0.5,
                "{context}: {name:?} covers {other_name:?}"
            );
        }
        pieces.push((rect, name));
    }
    assert!(pieces.len() > 3, "{context}: the menu is laid out");
}
