//! The batter's bat (spec 012 contracts/bat-look.md): a turned shape, made in code from a short list
//! of widths along the bat, the finishes of every bat, and the picture of one that Settings shows.

use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::platform::persistence::{
    AluminumColor, AluminumShape, BatMaterial, PlayerSettings, WoodColor,
};

/// How far the knob goes below the bottom hand's end of the bat, in lengths of the bat.
pub const KNOB_DEPTH: f32 = 0.05;
/// The knob's radius where it is widest.
pub const KNOB_RADIUS: f32 = 0.042;
/// Where the grip part ends and the body begins.
pub const GRIP_END: f32 = 0.30;

/// Where the knob has narrowed to the handle.
const KNOB_END: f32 = -0.016;
/// The handle's radius at the grip part's end, where the taper starts from.
const HANDLE_RADIUS: f32 = 0.027;
const BARREL_RADIUS: f32 = 0.055;
const TAPER_START: f32 = 0.34;
const TAPER_END: f32 = 0.70;
/// Where a two-piece bat's barrel meets its handle, and the radius on either side.
const LIP: f32 = 0.42;
const LIP_HANDLE_RADIUS: f32 = 0.0285;
const LIP_BARREL_RADIUS: f32 = 0.037;
/// Where the barrel starts to close.
const ROUNDING_START: f32 = 0.95;

const TAPER_STEPS: usize = 10;
const ROUNDING_STEPS: usize = 6;
/// Flat sides round the bat. A multiple of four, so the bat is its own mirror image.
const SIDES: u32 = 20;
/// Two neighbouring slopes closer than this (cosine of the angle between them, about 40 degrees)
/// are shaded as one smooth surface; others keep their edge.
const SMOOTH_BELOW: f32 = 0.76;

/// One point of a shape list (data-model.md `Bat look`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Width {
    /// Along the bat, from the bottom hand's end (0) to the barrel's (1).
    pub along: f32,
    pub radius: f32,
}

const fn width(along: f32, radius: f32) -> Width {
    Width { along, radius }
}

/// The one-piece bat, from the knob to the rounded end: a smooth swell from handle to barrel.
pub fn one_piece() -> Vec<Width> {
    let handle = width(TAPER_START, HANDLE_RADIUS);
    let mut swell = vec![handle];
    swell.extend(eased(handle, width(TAPER_END, BARREL_RADIUS)));
    turned_bat(&swell)
}

/// The two-piece bat: the barrel starts at a lip all the way round, then swells as the one-piece's.
pub fn two_piece() -> Vec<Width> {
    let lip = width(LIP, LIP_BARREL_RADIUS);
    let mut swell = vec![
        width(TAPER_START, HANDLE_RADIUS),
        width(LIP, LIP_HANDLE_RADIUS),
        lip,
    ];
    swell.extend(eased(lip, width(TAPER_END, BARREL_RADIUS)));
    turned_bat(&swell)
}

/// The widths after `from`, up to `to`, easing out of the one and into the other.
fn eased(from: Width, to: Width) -> impl Iterator<Item = Width> {
    (1..=TAPER_STEPS).map(move |step| {
        let share = step as f32 / TAPER_STEPS as f32;
        width(
            from.along + (to.along - from.along) * share,
            from.radius + (to.radius - from.radius) * share * share * (3.0 - 2.0 * share),
        )
    })
}

/// A whole bat: the knob and handle, `swell` up to the barrel, and the barrel with its rounded end.
fn turned_bat(swell: &[Width]) -> Vec<Width> {
    let mut widths = vec![
        width(-KNOB_DEPTH, 0.0),
        width(-KNOB_DEPTH, 0.030),
        width(-0.046, 0.038),
        width(-0.040, KNOB_RADIUS),
        width(-0.030, KNOB_RADIUS),
        width(-0.022, 0.036),
        width(KNOB_END, 0.029),
        width(0.0, 0.026),
        width(0.15, 0.025),
        width(GRIP_END, HANDLE_RADIUS),
    ];
    widths.extend(swell);
    widths.push(width(ROUNDING_START, BARREL_RADIUS));
    widths.extend((1..ROUNDING_STEPS).map(|step| {
        let (sin, cos) = (step as f32 / ROUNDING_STEPS as f32 * FRAC_PI_2).sin_cos();
        width(
            ROUNDING_START + (1.0 - ROUNDING_START) * sin,
            BARREL_RADIUS * cos,
        )
    }));
    widths.push(width(1.0, 0.0));
    widths
}

/// The bat's radius at a distance along it, the wider where the list has two, and 0 past its ends.
pub fn radius_at(widths: &[Width], along: f32) -> f32 {
    widths
        .windows(2)
        .filter(|pair| (pair[0].along..=pair[1].along).contains(&along))
        .map(|pair| {
            let length = pair[1].along - pair[0].along;
            if length == 0.0 {
                return pair[0].radius.max(pair[1].radius);
            }
            let share = (along - pair[0].along) / length;
            pair[0].radius + (pair[1].radius - pair[0].radius) * share
        })
        .fold(0.0, f32::max)
}

// --- The finishes (contracts/bat-look.md `Finish`) ---

/// How one part of the bat takes the light. The same in every theme.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Finish {
    pub color: Color,
    /// 0 for wood and the grip, 1 for metal.
    pub metallic: f32,
    /// From a sharp line of light (0) to none (1).
    pub roughness: f32,
    /// How much of the light bounces off before it takes the color, from none (0) to the game's
    /// usual (0.5). More than a little turns a dark wood pale. Metal does not use it.
    pub reflectance: f32,
}

impl Finish {
    pub fn material(self) -> StandardMaterial {
        StandardMaterial {
            base_color: self.color,
            metallic: self.metallic,
            perceptual_roughness: self.roughness,
            reflectance: self.reflectance,
            ..default()
        }
    }
}

/// The black tape round an aluminum bat's handle.
const GRIP_TAPE: Finish = Finish {
    color: Color::srgb(0.05, 0.05, 0.055),
    metallic: 0.0,
    roughness: 0.85,
    reflectance: WOOD_REFLECTANCE,
};
/// A dull shine, so that the wood keeps its color in the light.
const WOOD_REFLECTANCE: f32 = 0.15;

/// A bat as it is drawn: its material, in that material's color, and an aluminum one's shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BatLook {
    Wood(WoodColor),
    Aluminum(AluminumColor, AluminumShape),
}

impl BatLook {
    /// Every bat there is.
    pub fn all() -> Vec<Self> {
        let woods = WoodColor::ALL.map(BatLook::Wood);
        let metals = AluminumColor::ALL
            .into_iter()
            .flat_map(|color| AluminumShape::ALL.map(|shape| BatLook::Aluminum(color, shape)));
        woods.into_iter().chain(metals).collect()
    }

    /// The bat picked in the settings.
    pub fn of(settings: &PlayerSettings) -> Self {
        match settings.bat {
            BatMaterial::Wood => BatLook::Wood(settings.wood_color),
            BatMaterial::Aluminum => {
                BatLook::Aluminum(settings.aluminum_color, settings.aluminum_shape)
            }
        }
    }

    /// Picks this bat in the settings.
    #[cfg(test)]
    pub fn pick(self, settings: &mut PlayerSettings) {
        match self {
            BatLook::Wood(color) => {
                settings.bat = BatMaterial::Wood;
                settings.wood_color = color;
            }
            BatLook::Aluminum(color, shape) => {
                settings.bat = BatMaterial::Aluminum;
                settings.aluminum_color = color;
                settings.aluminum_shape = shape;
            }
        }
    }

    /// Its shape list. A wood bat is always one piece.
    pub fn widths(self) -> Vec<Width> {
        match self {
            BatLook::Aluminum(_, AluminumShape::TwoPiece) => two_piece(),
            BatLook::Wood(_) | BatLook::Aluminum(_, AluminumShape::OnePiece) => one_piece(),
        }
    }

    /// The finish of the grip part and of the body: one wood from end to end, or tape and metal.
    pub fn finishes(self) -> [Finish; 2] {
        match self {
            BatLook::Wood(color) => [wood(color); 2],
            BatLook::Aluminum(color, _) => [GRIP_TAPE, aluminum(color)],
        }
    }
}

fn wood(name: WoodColor) -> Finish {
    let (color, roughness) = match name {
        WoodColor::Natural => (Color::srgb(0.86, 0.71, 0.46), 0.5),
        WoodColor::Brown => (Color::srgb(0.36, 0.20, 0.09), 0.65),
        WoodColor::Cherry => (Color::srgb(0.36, 0.09, 0.055), 0.65),
        WoodColor::Mahogany => (Color::srgb(0.21, 0.055, 0.04), 0.7),
        WoodColor::Walnut => (Color::srgb(0.20, 0.12, 0.07), 0.7),
        WoodColor::Black => (Color::srgb(0.018, 0.018, 0.02), 0.7),
    };
    Finish {
        color,
        metallic: 0.0,
        roughness,
        // Black has only its shine to show, and any more of it is the gray of the backdrop.
        reflectance: if name == WoodColor::Black {
            0.05
        } else {
            WOOD_REFLECTANCE
        },
    }
}

fn aluminum(color: AluminumColor) -> Finish {
    let color = match color {
        AluminumColor::Silver => Color::srgb(0.80, 0.82, 0.85),
        AluminumColor::Black => Color::srgb(0.12, 0.12, 0.14),
        AluminumColor::Blue => Color::srgb(0.10, 0.28, 0.75),
        AluminumColor::Red => Color::srgb(0.75, 0.08, 0.10),
    };
    Finish {
        color,
        metallic: 1.0,
        roughness: 0.3,
        reflectance: 0.5,
    }
}

// --- The meshes ---

/// The bat's two meshes, along +Z of the `Grip` joint: the grip part, knob included, and the body.
pub fn bat_meshes(widths: &[Width]) -> [Mesh; 2] {
    let cut = widths
        .iter()
        .position(|width| width.along >= GRIP_END)
        .expect("a bat is longer than its grip");
    let slopes = slopes(widths);
    [
        turned(&widths[..=cut], &slopes[..cut]),
        turned(&widths[cut..], &slopes[cut..]),
    ]
}

/// The outward direction (away from the middle line, along the bat) at both ends of each stretch
/// between two widths, blended with its neighbour's where the surface is smooth.
fn slopes(widths: &[Width]) -> Vec<[Vec2; 2]> {
    let flat: Vec<Vec2> = widths
        .windows(2)
        .map(|pair| {
            let along = pair[1].along - pair[0].along;
            let out = pair[1].radius - pair[0].radius;
            Vec2::new(along, -out).normalize()
        })
        .collect();
    let blend = |own: Vec2, other: Option<&Vec2>| match other {
        Some(other) if own.dot(*other) > SMOOTH_BELOW => (own + other).normalize(),
        _ => own,
    };
    (0..flat.len())
        .map(|at| {
            let before = at.checked_sub(1).and_then(|before| flat.get(before));
            [blend(flat[at], before), blend(flat[at], flat.get(at + 1))]
        })
        .collect()
}

/// Spins a list of widths round the bat's middle line. The mesh has a `Cuboid`'s attributes and
/// index type, so it draws with the graphics program the figures already use (research R3).
fn turned(widths: &[Width], slopes: &[[Vec2; 2]]) -> Mesh {
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();
    for (pair, slope) in widths.windows(2).zip(slopes) {
        let first = positions.len() as u32;
        for side in 0..=SIDES {
            // The last side is the first again, to the last digit, so the seam is closed.
            let (sin, cos) = ((side % SIDES) as f32 / SIDES as f32 * TAU).sin_cos();
            for (width, out) in pair.iter().zip(slope) {
                positions.push([cos * width.radius, sin * width.radius, width.along]);
                normals.push([cos * out.x, sin * out.x, out.y]);
            }
        }
        for side in 0..SIDES {
            let corner = first + side * 2;
            // A stretch that starts or ends on the middle line has one triangle to a side.
            if pair[0].radius > 0.0 {
                indices.extend([corner, corner + 2, corner + 1]);
            }
            if pair[1].radius > 0.0 {
                indices.extend([corner + 1, corner + 2, corner + 3]);
            }
        }
    }
    let uvs = vec![[0.0_f32, 0.0]; positions.len()];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_indices(Indices::U32(indices))
}

// --- The picture (contracts/customization-tab.md `The picture`) ---

/// The picture's size in dots: enough to be sharp on a large screen and on a phone's fine one.
pub const PICTURE_SIZE: UVec2 = UVec2::new(960, 112);
/// Dots to a length of the bat; the bat with its edge just fits, from the knob to the barrel's end.
const PICTURE_SCALE: f32 = 900.0;
/// The lighter edge all round, so that a black bat shows on a dark panel.
pub const PICTURE_EDGE_DOTS: f32 = 4.0;
pub const PICTURE_EDGE_COLOR: Vec3 = Vec3::new(0.62, 0.66, 0.72);
/// Looks to a dot, each way, so that slopes and curves are smooth.
const PICTURE_LOOKS: u32 = 3;

/// Where a distance across the picture, in dots, is along the bat.
fn picture_along(across: f32) -> f32 {
    let middle = (1.0 - KNOB_DEPTH) * 0.5;
    middle + (across - PICTURE_SIZE.x as f32 * 0.5) / PICTURE_SCALE
}

/// The color, from 0 to 1, of a finish lit from above. `down` goes from -1 at the top of the lying
/// bat to 1 at the bottom.
fn lit(finish: Finish, down: f32) -> Vec3 {
    let toward = (1.0 - down * down).max(0.0).sqrt();
    // One bright line on darker metal, a soft one on wood, next to none on the tape.
    let (shade, sun, sharpness, strength) = if finish.metallic > 0.0 {
        (0.3, 0.5, 24, 0.75)
    } else {
        (0.4, 0.6, 12, 0.35 * (1.0 - finish.roughness))
    };
    let light = shade + sun * (toward * 0.75 - down * 0.65).max(0.0);
    let shine = (toward * 0.82 - down * 0.57).max(0.0).powi(sharpness) * strength;
    let color = finish.color.to_srgba().to_vec3();
    (color * light + shine).min(Vec3::ONE)
}

/// A picture of the bat lying down, knob to the left, on nothing. It is made from the same shape list
/// and the same colors as the bat in the batter's hands, so the two cannot differ.
pub fn bat_picture(look: BatLook) -> Image {
    let widths = look.widths();
    let looks = PICTURE_LOOKS as f32;
    let columns = (PICTURE_SIZE.x * PICTURE_LOOKS) as usize;
    let along = |column: usize| picture_along((column as f32 + 0.5) / looks);
    let bat: Vec<f32> = (0..columns)
        .map(|column| radius_at(&widths, along(column)) * PICTURE_SCALE)
        .collect();
    // The edge is as far from the bat everywhere: past its ends too.
    let reach = (PICTURE_EDGE_DOTS * looks) as usize;
    let edge: Vec<f32> = (0..columns)
        .map(|column| {
            let near = column.saturating_sub(reach)..(column + reach + 1).min(columns);
            near.filter(|&other| bat[other] > 0.0)
                .map(|other| {
                    let apart = other.abs_diff(column) as f32 / looks;
                    let left = PICTURE_EDGE_DOTS.powi(2) - apart * apart;
                    bat[other] + left.max(0.0).sqrt()
                })
                .fold(0.0, f32::max)
        })
        .collect();

    let [grip, body] = look.finishes();
    let mut dots = Vec::with_capacity((PICTURE_SIZE.x * PICTURE_SIZE.y * 4) as usize);
    for y in 0..PICTURE_SIZE.y {
        for x in 0..PICTURE_SIZE.x {
            let (mut color, mut covered) = (Vec3::ZERO, 0.0);
            for look in 0..PICTURE_LOOKS * PICTURE_LOOKS {
                let column = (x * PICTURE_LOOKS + look % PICTURE_LOOKS) as usize;
                let across = y as f32 + ((look / PICTURE_LOOKS) as f32 + 0.5) / looks;
                let down = across - PICTURE_SIZE.y as f32 * 0.5;
                if down.abs() >= edge[column] {
                    continue;
                }
                covered += 1.0;
                color += if down.abs() >= bat[column] {
                    PICTURE_EDGE_COLOR
                } else {
                    let finish = if along(column) < GRIP_END { grip } else { body };
                    lit(finish, down / bat[column])
                };
            }
            let color = (color / f32::max(covered, 1.0) * 255.0).round();
            let cover = (covered / (looks * looks) * 255.0).round();
            dots.extend([color.x as u8, color.y as u8, color.z as u8, cover as u8]);
        }
    }
    picture(PICTURE_SIZE, dots)
}

/// A picture for the interface from its dots, four bytes each: red, green, blue and cover.
pub fn picture(size: UVec2, dots: Vec<u8>) -> Image {
    Image::new(
        Extent3d {
            width: size.x,
            height: size.y,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        dots,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

#[cfg(test)]
pub(crate) mod tests {
    use std::collections::HashMap;

    use super::*;
    use crate::presentation::figures::{
        BAT_BARREL_THICKNESS, BAT_BOTTOM_HAND, BAT_HANDLE_SHARE, BAT_HANDLE_THICKNESS, BAT_LENGTH,
        HAND_SIZE,
    };

    pub(crate) fn points(mesh: &Mesh, attribute: bevy::mesh::MeshVertexAttribute) -> Vec<Vec3> {
        let values = mesh.attribute(attribute).expect("the attribute");
        let values = values.as_float3().expect("three numbers");
        values.iter().map(|&value| value.into()).collect()
    }

    pub(crate) fn triangles(mesh: &Mesh) -> Vec<[usize; 3]> {
        let indices: Vec<usize> = mesh.indices().expect("indices").iter().collect();
        indices.chunks(3).map(|t| [t[0], t[1], t[2]]).collect()
    }

    // --- Spec 012 T002: the shape list (data-model.md `Bat look`) ---

    #[test]
    fn the_shape_runs_from_the_knob_to_a_closed_end_and_never_goes_back() {
        for widths in [one_piece(), two_piece()] {
            assert_eq!(widths[0], width(-KNOB_DEPTH, 0.0));
            assert_eq!(*widths.last().unwrap(), width(BAT_LENGTH, 0.0));
            for pair in widths.windows(2) {
                assert!(pair[0].along <= pair[1].along, "{pair:?}");
            }
            // Closed in the middle too: no gap from end to end.
            assert!(widths[1..widths.len() - 1].iter().all(|w| w.radius > 0.0));
        }
    }

    #[test]
    fn past_the_knob_the_shape_is_inside_todays_two_boxes() {
        for widths in [one_piece(), two_piece()] {
            for step in 0..=2_000 {
                let along = KNOB_END + (BAT_LENGTH - KNOB_END) * step as f32 / 2_000.0;
                let thickness = if along <= BAT_LENGTH * BAT_HANDLE_SHARE {
                    BAT_HANDLE_THICKNESS
                } else {
                    BAT_BARREL_THICKNESS
                };
                let radius = radius_at(&widths, along);
                assert!(radius <= thickness * 0.5 + 1e-6, "{along}: {radius}");
            }
        }
    }

    #[test]
    fn the_knob_shows_below_the_bottom_hand_and_is_narrower_than_it() {
        let widths = one_piece();
        let widest = widths
            .iter()
            .filter(|width| width.along < 0.0)
            .map(|width| width.radius)
            .fold(0.0, f32::max);
        assert_eq!(widest, KNOB_RADIUS);
        assert!(widest > HANDLE_RADIUS, "it stands out from the handle");
        assert!(widest < HAND_SIZE * 0.5);
        // Past the hand's lower side.
        const { assert!(-KNOB_DEPTH < BAT_BOTTOM_HAND - HAND_SIZE * 0.5) };
    }

    /// Steeper than any smooth taper: a lip (contracts/bat-look.md `Shape`).
    fn steps_in(widths: &[Width]) -> usize {
        widths
            .windows(2)
            .filter(|pair| pair[0].along >= KNOB_END && pair[1].along <= ROUNDING_START)
            .filter(|pair| {
                let rise = pair[1].radius - pair[0].radius;
                rise.abs() > 0.3 * (pair[1].along - pair[0].along)
            })
            .count()
    }

    #[test]
    fn the_one_piece_bat_swells_with_no_step() {
        let widths = one_piece();
        assert_eq!(steps_in(&widths), 0);
        let taper: Vec<_> = widths
            .iter()
            .filter(|width| (GRIP_END..=TAPER_END).contains(&width.along))
            .collect();
        assert!(
            taper
                .windows(2)
                .all(|pair| pair[0].radius <= pair[1].radius)
        );
    }

    // --- Spec 012 T024: the two-piece body (contracts/bat-look.md `Shape`) ---

    #[test]
    fn the_two_piece_bat_has_one_lip_between_the_grip_and_the_barrel() {
        let widths = two_piece();
        assert_eq!(steps_in(&widths), 1);
        assert_eq!(steps_in(&one_piece()), 0);
        let [before, after] = [LIP - 0.002, LIP + 0.002].map(|along| radius_at(&widths, along));
        assert!(after - before > 0.007, "{before} to {after}");
        assert!((GRIP_END..TAPER_END).contains(&LIP));
        // It only swells, and away from the lip it is the one-piece bat.
        let body = widths
            .iter()
            .filter(|w| (GRIP_END..=TAPER_END).contains(&w.along))
            .collect::<Vec<_>>();
        assert!(body.windows(2).all(|pair| pair[0].radius <= pair[1].radius));
        let outside = |widths: Vec<Width>| {
            let mut kept = widths;
            kept.retain(|w| w.along <= GRIP_END || w.along >= TAPER_END);
            kept
        };
        assert_eq!(outside(two_piece()), outside(one_piece()));
    }

    /// So one grip part serves both, and only the body is made twice.
    #[test]
    fn both_shapes_have_the_same_grip_part() {
        let grip = |widths: &[Width]| {
            let [grip, _] = bat_meshes(widths);
            [Mesh::ATTRIBUTE_POSITION, Mesh::ATTRIBUTE_NORMAL].map(|each| points(&grip, each))
        };
        assert_eq!(grip(&one_piece()), grip(&two_piece()));
    }

    #[test]
    fn wood_is_always_one_piece_and_aluminum_is_as_picked() {
        for look in BatLook::all() {
            let two = matches!(look, BatLook::Aluminum(_, AluminumShape::TwoPiece));
            assert_eq!(look.widths(), if two { two_piece() } else { one_piece() });
        }
        let settings = PlayerSettings {
            aluminum_shape: AluminumShape::TwoPiece,
            ..PlayerSettings::default()
        };
        assert_eq!(BatLook::of(&settings).widths(), one_piece());
    }

    #[test]
    fn every_look_is_listed_once_and_can_be_picked() {
        let looks = BatLook::all();
        assert_eq!(looks.len(), 6 + 4 * 2);
        for (index, look) in looks.iter().enumerate() {
            assert!(!looks[index + 1..].contains(look), "{look:?}");
            let mut settings = PlayerSettings::default();
            look.pick(&mut settings);
            assert_eq!(BatLook::of(&settings), *look);
        }
    }

    // --- Spec 012 T002: the mesh ---

    /// Every edge has a triangle on both sides, over the two parts together.
    #[test]
    fn the_two_parts_together_are_closed_and_face_outward() {
        for widths in [one_piece(), two_piece()] {
            assert_closed_and_facing_outward(&bat_meshes(&widths));
        }
    }

    /// The spec 013 bodies are held to it too.
    pub(crate) fn assert_closed_and_facing_outward(meshes: &[Mesh]) {
        let mut edges: HashMap<[[i32; 3]; 2], i32> = HashMap::new();
        let mut volume = 0.0;
        for mesh in meshes {
            let positions = points(mesh, Mesh::ATTRIBUTE_POSITION);
            let normals = points(mesh, Mesh::ATTRIBUTE_NORMAL);
            for corners in triangles(mesh) {
                let at = corners.map(|corner| positions[corner]);
                let facing = (at[1] - at[0]).cross(at[2] - at[0]);
                assert!(facing.length() > 0.0, "a triangle with no size: {at:?}");
                volume += at[0].dot(at[1].cross(at[2])) / 6.0;
                for corner in corners {
                    assert!((normals[corner].length() - 1.0).abs() < 1e-4);
                    assert!(normals[corner].dot(facing) > 0.0, "{at:?}");
                }
                let key = at.map(|point| (point * 1e5).round().as_ivec3().to_array());
                for (from, to) in [(0, 1), (1, 2), (2, 0)] {
                    // An edge used once each way comes to 0.
                    let (edge, way) = if key[from] < key[to] {
                        ([key[from], key[to]], 1)
                    } else {
                        ([key[to], key[from]], -1)
                    };
                    *edges.entry(edge).or_default() += way;
                }
            }
        }
        assert!(edges.values().all(|&ways| ways == 0), "a gap in the skin");
        assert!(volume > 0.0, "inside out");
    }

    /// A left-handed batter holds the same mesh (spec 011 research R2).
    #[test]
    fn each_part_is_its_own_mirror_image() {
        for mesh in [one_piece(), two_piece()]
            .iter()
            .flat_map(|widths| bat_meshes(widths))
        {
            let positions = points(&mesh, Mesh::ATTRIBUTE_POSITION);
            for position in &positions {
                let mirror = Vec3::new(-position.x, position.y, position.z);
                assert!(
                    positions.iter().any(|other| other.distance(mirror) < 1e-6),
                    "{position}"
                );
            }
        }
    }

    /// The same graphics program as the boxes, so nothing is built at the first pitch (research R3).
    #[test]
    fn the_bat_has_a_boxs_layout() {
        let layout = |mesh: &Mesh| {
            let mut attributes: Vec<_> = mesh
                .attributes()
                .map(|(attribute, _)| (attribute.name, attribute.format))
                .collect();
            attributes.sort_by_key(|(name, _)| *name);
            let wide = matches!(mesh.indices(), Some(Indices::U32(_)));
            (attributes, wide, mesh.primitive_topology())
        };
        let cuboid = Mesh::from(Cuboid::default());
        for mesh in [one_piece(), two_piece()]
            .iter()
            .flat_map(|widths| bat_meshes(widths))
        {
            assert_eq!(layout(&mesh), layout(&cuboid));
            assert_eq!(mesh.asset_usage, cuboid.asset_usage);
        }
    }

    /// The parts meet where the grip ends, whatever the two are made of.
    #[test]
    fn the_grip_part_ends_where_the_body_begins() {
        for widths in [one_piece(), two_piece()] {
            let [grip, body] = bat_meshes(&widths).map(|mesh| {
                let along = points(&mesh, Mesh::ATTRIBUTE_POSITION)
                    .into_iter()
                    .map(|point| point.z);
                along.fold((f32::MAX, f32::MIN), |(low, high), z| {
                    (low.min(z), high.max(z))
                })
            });
            assert_eq!(grip, (-KNOB_DEPTH, GRIP_END));
            assert_eq!(body, (GRIP_END, BAT_LENGTH));
        }
    }

    // --- Spec 012 T008: the finishes (contracts/bat-look.md `Finish`) ---

    #[test]
    fn wood_is_one_dull_color_and_aluminum_is_shiny_metal_with_a_black_grip() {
        for look in BatLook::all() {
            let [grip, body] = look.finishes();
            match look {
                BatLook::Wood(_) => {
                    assert_eq!(grip, body, "{look:?}: one color");
                    assert_eq!(body.metallic, 0.0, "{look:?}");
                    assert!(body.roughness >= 0.5, "{look:?}: a dull shine");
                }
                BatLook::Aluminum(..) => {
                    assert_eq!(body.metallic, 1.0, "{look:?}");
                    assert!(body.roughness <= 0.35, "{look:?}: a bright line");
                    assert_eq!(grip.metallic, 0.0);
                    assert!(grip.roughness > 0.8, "no shine");
                    assert!(grip.color.to_srgba().to_vec3().max_element() < 0.1, "black");
                }
            }
        }
        let default = BatLook::of(&PlayerSettings::default());
        assert_eq!(default, BatLook::Wood(WoodColor::Natural));
    }

    #[test]
    fn a_bats_look_is_its_own_materials_color() {
        for wood_color in WoodColor::ALL {
            for aluminum_color in AluminumColor::ALL {
                let mut settings = PlayerSettings {
                    wood_color,
                    aluminum_color,
                    ..PlayerSettings::default()
                };
                assert_eq!(BatLook::of(&settings), BatLook::Wood(wood_color));
                settings.bat = BatMaterial::Aluminum;
                assert_eq!(
                    BatLook::of(&settings),
                    BatLook::Aluminum(aluminum_color, AluminumShape::OnePiece)
                );
            }
        }
    }

    // --- Spec 012 T009: the picture (contracts/customization-tab.md `The picture`) ---

    /// The picture's dots, by row and column, as color (0 to 1) and cover.
    struct Dots(Vec<u8>);

    impl Dots {
        fn of(look: BatLook) -> Self {
            let picture = bat_picture(look);
            assert_eq!(picture.size(), PICTURE_SIZE);
            Self(picture.data.expect("dots"))
        }

        fn at(&self, x: u32, y: u32) -> (Vec3, f32) {
            let start = ((y * PICTURE_SIZE.x + x) * 4) as usize;
            let part = |offset: usize| f32::from(self.0[start + offset]) / 255.0;
            (Vec3::new(part(0), part(1), part(2)), part(3))
        }

        /// The dots of a column that are at least half covered.
        fn height(&self, x: u32) -> usize {
            let rows = 0..PICTURE_SIZE.y;
            rows.filter(|&y| self.at(x, y).1 >= 0.5).count()
        }
    }

    /// The column at a distance along the bat.
    fn column(along: f32) -> u32 {
        let near = |x: &u32| ((picture_along(*x as f32 + 0.5) - along).abs() * 1e6) as u32;
        (0..PICTURE_SIZE.x).min_by_key(near).unwrap()
    }

    #[test]
    fn the_picture_has_the_grips_color_in_the_grip_and_the_barrels_in_the_barrel() {
        for look in BatLook::all() {
            let dots = Dots::of(look);
            for (along, finish) in [0.15, 0.85].into_iter().zip(look.finishes()) {
                // Below the middle, clear of the line of light.
                let below = radius_at(&look.widths(), along) * PICTURE_SCALE * 0.6;
                let y = (PICTURE_SIZE.y as f32 * 0.5 + below) as u32;
                let (shown, cover) = dots.at(column(along), y);
                assert_eq!(cover, 1.0, "{look:?} at {along}");
                let color = finish.color.to_srgba().to_vec3();
                let light = shown.dot(color) / color.length_squared();
                assert!((0.4..1.0).contains(&light), "{look:?} at {along}: {light}");
                assert!(
                    shown.distance(color * light) < 0.015,
                    "{look:?} at {along}: {shown}, not {color}"
                );
            }
        }
    }

    #[test]
    fn metal_has_a_brighter_line_of_light_than_wood() {
        let brightest = |look| {
            let dots = Dots::of(look);
            let rows = 20..PICTURE_SIZE.y - 20;
            rows.map(|y| dots.at(column(0.85), y).0.min_element())
                .fold(0.0, f32::max)
        };
        let metal = brightest(BatLook::Aluminum(
            AluminumColor::Black,
            AluminumShape::OnePiece,
        ));
        let wood = brightest(BatLook::Wood(WoodColor::Black));
        assert!(metal > 0.6, "{metal}");
        assert!(wood < 0.3, "{wood}");
    }

    #[test]
    fn the_picture_lies_knob_to_the_left_with_round_ends() {
        let dots = Dots::of(BatLook::Wood(WoodColor::Natural));
        let [knob, handle, barrel] = [-0.035, 0.1, 0.85].map(|along| dots.height(column(along)));
        assert!(handle < knob && knob < barrel, "{handle} {knob} {barrel}");
        // The barrel closes a little more with every step to its end.
        let end: Vec<usize> = [0.95, 0.97, 0.985, 0.995]
            .map(|along| dots.height(column(along)))
            .to_vec();
        assert!(end.windows(2).all(|pair| pair[0] > pair[1]), "{end:?}");
        assert!(*end.last().unwrap() < barrel * 3 / 4, "{end:?}");
        let first = dots.height(column(-KNOB_DEPTH));
        assert!(first < knob, "the knob is round too: {first} {knob}");
        // The whole bat is in the picture, with nothing cut off.
        let (last_x, last_y) = (PICTURE_SIZE.x - 1, PICTURE_SIZE.y - 1);
        for x in 0..=last_x {
            assert_eq!((dots.at(x, 0).1, dots.at(x, last_y).1), (0.0, 0.0), "{x}");
        }
        assert_eq!((dots.height(0), dots.height(last_x)), (0, 0));
    }

    #[test]
    fn the_picture_shows_the_lip_of_a_two_piece_bat_only() {
        for color in AluminumColor::ALL {
            for shape in AluminumShape::ALL {
                let dots = Dots::of(BatLook::Aluminum(color, shape));
                let [before, after] =
                    [LIP - 0.006, LIP + 0.006].map(|along| dots.height(column(along)));
                let step = after - before;
                match shape {
                    AluminumShape::OnePiece => assert!(step <= 2, "{color:?}: {step}"),
                    AluminumShape::TwoPiece => assert!(step >= 12, "{color:?}: {step}"),
                }
            }
        }
    }

    /// Wherever the bat meets the panel, the lighter edge is between them.
    #[test]
    fn a_lighter_edge_goes_all_round() {
        for look in BatLook::all() {
            let dots = Dots::of(look);
            let is_edge = |x: u32, y: u32| {
                let (color, cover) = dots.at(x, y);
                cover > 0.0 && color.distance(PICTURE_EDGE_COLOR) < 0.01
            };
            let mut outermost = 0;
            for y in 1..PICTURE_SIZE.y - 1 {
                for x in 1..PICTURE_SIZE.x - 1 {
                    let around = [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)];
                    let by_the_panel = around.iter().any(|&(x, y)| dots.at(x, y).1 == 0.0);
                    if dots.at(x, y).1 > 0.0 && by_the_panel {
                        outermost += 1;
                        assert!(is_edge(x, y), "{look:?} at {x}, {y}");
                    }
                }
            }
            assert!(outermost > 2 * 940, "{look:?}: {outermost}");
            // And it is only an edge: just inside it is the bat.
            let top = (0..PICTURE_SIZE.y).filter(|&y| is_edge(column(0.85), y));
            assert!((6..=12).contains(&top.count()), "{look:?}: top and bottom");
        }
    }

    #[test]
    fn every_bat_has_its_own_picture_the_same_every_time() {
        let looks = BatLook::all();
        let pictures: Vec<_> = looks.iter().map(|look| Dots::of(*look).0).collect();
        for (index, picture) in pictures.iter().enumerate() {
            assert!(pictures[index + 1..].iter().all(|other| other != picture));
        }
        assert!(Dots::of(looks[0]).0 == pictures[0]);
    }
}
