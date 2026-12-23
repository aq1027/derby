# The Trial's Shapes and Colors

The numbers that the plan's trial ended with (2026-12-22), kept as a starting point for T007, T013, T014 and T023. They are not the
design: the rules are in [contracts/players-look.md](contracts/players-look.md), and every shape is tuned on the sheet of poses.
Known to be unfinished: the shoulders, the glove (a plain ball with a thumb, no pocket), and the catcher's gear and mitt, which were
not tried.

## How to read the shapes

Sizes are in the figures' units, each shape in the frame of the joint it hangs on, with +Y up, +Z to the front and +X to the
figure's left.

- `ring(y, x, z)`: a height, a half-width, and one depth for front and back. `oval(y, x, front, back)`: the same with two depths.
- `loft(rings)`: the smooth skin over the rings, closed with a flat end at both ends.
- `at(shape, v)`: moved by `v`. `join(a, others)`: one mesh of them all.

| Shape | Joint |
|---|---|
| `torso` | Spine |
| `pelvis`, `belt` | Pelvis |
| `neck_and_head`, `helmet`, `cap` | Neck |
| `sleeve`, `upper_arm` | Shoulder |
| `forearm`, `cuff`, `hand`, `glove` | Elbow |
| `fist` | Grip, at `BAT_BOTTOM_HAND` and `BAT_TOP_HAND` |
| `thigh` | Hip |
| `shin`, `sock`, `shoe` | Knee |

```rust
/// A limb from `a` (radius) down to `-length`, round at both ends; `mid` are (share, radius).
pub fn limb(top: f32, mid: &[(f32, f32)], bottom: f32, length: f32) -> Mesh {
    let mut rings = Vec::new();
    for k in 1..=5 {
        let (s, c) = (k as f32 / 5.0 * FRAC_PI_2).sin_cos();
        rings.push(ring(top * c, top * s, top * s));
    }
    for (share, r) in mid {
        rings.push(ring(-share * length, *r, *r));
    }
    for k in 0..5 {
        let (s, c) = (k as f32 / 5.0 * FRAC_PI_2).sin_cos();
        rings.push(ring(-length - bottom * s, bottom * c, bottom * c));
    }
    loft(&rings)
}
pub fn ball(x: f32, y: f32, z: f32) -> Mesh {
    let r: Vec<Ring> = (1..10)
        .map(|k| {
            let (s, c) = (k as f32 / 10.0 * PI).sin_cos();
            ring(y * c, x * s, z * s)
        })
        .collect();
    loft(&r)
}
pub fn torso() -> Mesh {
    let body = loft(&[
        ring(0.575, 0.056, 0.058),
        oval(0.556, 0.080, 0.066, 0.072),
        oval(0.542, 0.135, 0.070, 0.080),
        oval(0.524, 0.205, 0.076, 0.082),
        oval(0.495, 0.250, 0.084, 0.086),
        oval(0.45, 0.262, 0.102, 0.100),
        oval(0.40, 0.238, 0.120, 0.112),
        oval(0.33, 0.212, 0.128, 0.116),
        oval(0.25, 0.192, 0.126, 0.114),
        oval(0.16, 0.174, 0.120, 0.110),
        oval(0.08, 0.164, 0.118, 0.112),
    ]);
    // Round at the waist joint, so it can turn and lean over the belt.
    join(body, vec![at(ball(0.165, 0.11, 0.118), Vec3::Y * 0.07)])
}
pub fn pelvis() -> Mesh {
    loft(&[
        ring(0.075, 0.165, 0.12),
        oval(0.04, 0.175, 0.122, 0.125),
        oval(-0.02, 0.188, 0.12, 0.135),
        oval(-0.07, 0.185, 0.11, 0.13),
        oval(-0.11, 0.15, 0.09, 0.10),
        oval(-0.135, 0.08, 0.06, 0.06),
    ])
}
pub fn belt() -> Mesh {
    loft(&[ring(0.105, 0.160, 0.115), ring(0.104, 0.172, 0.125), ring(0.070, 0.174, 0.127), ring(0.069, 0.160, 0.115)])
}
pub fn neck_and_head() -> Mesh {
    // Above the neck joint: neck, jaw, cheeks, crown.
    let head = loft(&[
        oval(0.292, 0.03, 0.03, 0.04),
        oval(0.28, 0.058, 0.06, 0.075),
        oval(0.25, 0.080, 0.088, 0.102),
        oval(0.20, 0.088, 0.100, 0.110),
        oval(0.15, 0.085, 0.100, 0.103),
        oval(0.105, 0.077, 0.098, 0.080),
        oval(0.07, 0.062, 0.095, 0.055),
        oval(0.05, 0.045, 0.085, 0.04),
        oval(0.042, 0.02, 0.05, 0.02),
    ]);
    let neck = loft(&[ring(0.10, 0.05, 0.05), ring(0.03, 0.052, 0.054), ring(-0.04, 0.062, 0.062)]);
    let nose = at(
        loft(&[ring(0.03, 0.006, 0.01), ring(0.0, 0.012, 0.018), ring(-0.022, 0.017, 0.026), ring(-0.032, 0.012, 0.014)]),
        Vec3::new(0.0, 0.165, 0.098),
    );
    let ear = |x: f32| at(ball(0.012, 0.030, 0.019), Vec3::new(x, 0.165, -0.008));
    join(head, vec![neck, nose, ear(0.088), ear(-0.088)])
}
fn dome(rx: f32, ry: f32, rz: f32, low: f32, y: f32, z: f32) -> Mesh {
    let mut r: Vec<Ring> = (1..=9)
        .map(|k| {
            let (s, c) = (k as f32 / 9.0 * FRAC_PI_2).sin_cos();
            ring(ry * c, rx * s, rz * s)
        })
        .collect();
    r.push(ring(-low, rx * 1.0, rz * 1.0));
    r.push(ring(-low - 0.002, rx * 0.9, rz * 0.9));
    at(loft(&r), Vec3::new(0.0, y, z))
}
fn brim(rx: f32, reach: f32, y: f32, z: f32, tilt: f32) -> Mesh {
    at(
        loft(&[
            oval(0.006, rx * 0.95, reach * 0.97, 0.02),
            oval(0.0, rx, reach, 0.02),
            oval(-0.006, rx * 0.95, reach * 0.97, 0.02),
        ])
        .rotated_by(Quat::from_rotation_x(tilt)),
        Vec3::new(0.0, y, z),
    )
}
pub fn helmet() -> Mesh {
    let shell = dome(0.106, 0.118, 0.128, 0.035, 0.215, -0.004);
    let flap = at(
        loft(&[
            ring(0.05, 0.012, 0.05),
            ring(0.0, 0.014, 0.058),
            ring(-0.05, 0.013, 0.05),
            ring(-0.085, 0.010, 0.034),
            ring(-0.095, 0.004, 0.015),
        ])
        .rotated_by(Quat::from_rotation_z(0.06)),
        Vec3::new(0.098, 0.175, 0.0),
    );
    join(shell, vec![flap, brim(0.088, 0.095, 0.196, 0.095, 0.16)])
}
pub fn cap() -> Mesh {
    join(dome(0.098, 0.105, 0.118, 0.02, 0.212, -0.004), vec![brim(0.080, 0.095, 0.202, 0.092, 0.2)])
}
pub fn sleeve() -> Mesh {
    let mut r = Vec::new();
    for k in 1..=5 {
        let (s, c) = (k as f32 / 5.0 * FRAC_PI_2).sin_cos();
        r.push(ring(0.076 * c, 0.076 * s, 0.076 * s));
    }
    r.extend([ring(-0.08, 0.075, 0.075), ring(-0.17, 0.073, 0.073), ring(-0.195, 0.074, 0.074), ring(-0.196, 0.05, 0.05)]);
    loft(&r)
}
pub fn upper_arm() -> Mesh {
    limb(0.05, &[(0.4, 0.052), (0.75, 0.047)], 0.044, 0.30)
}
pub fn forearm() -> Mesh {
    limb(0.0432, &[(0.15, 0.047), (0.35, 0.048), (0.7, 0.038), (0.92, 0.032)], 0.030, 0.29)
}
pub fn cuff() -> Mesh {
    at(
        loft(&[
            ring(0.03, 0.03, 0.03),
            ring(0.029, 0.036, 0.036),
            ring(-0.01, 0.037, 0.037),
            ring(-0.05, 0.043, 0.036),
            ring(-0.07, 0.03, 0.03),
        ]),
        Vec3::NEG_Y * 0.265,
    )
}
pub fn fist() -> Mesh {
    // Round the handle, which runs along +Z of the grip.
    loft(&[
        ring(0.047, 0.026, 0.026),
        ring(0.044, 0.044, 0.046),
        ring(0.03, 0.050, 0.053),
        ring(0.0, 0.052, 0.055),
        ring(-0.03, 0.050, 0.053),
        ring(-0.044, 0.044, 0.046),
        ring(-0.047, 0.026, 0.026),
    ])
    .rotated_by(Quat::from_rotation_x(FRAC_PI_2))
}
pub fn hand() -> Mesh {
    at(join(ball(0.043, 0.060, 0.030), vec![at(ball(0.014, 0.035, 0.014), Vec3::new(0.0, 0.0, 0.028))]), Vec3::NEG_Y * 0.34)
}
pub fn thigh() -> Mesh {
    limb(0.092, &[(0.15, 0.095), (0.4, 0.088), (0.75, 0.072)], 0.066, 0.42)
}
pub fn shin() -> Mesh {
    let mut r = Vec::new();
    for k in 1..=5 {
        let (s, c) = (k as f32 / 5.0 * FRAC_PI_2).sin_cos();
        r.push(ring(0.066 * c, 0.066 * s, 0.066 * s));
    }
    r.extend([
        ring(-0.06, 0.066, 0.066),
        oval(-0.14, 0.066, 0.062, 0.072),
        oval(-0.22, 0.060, 0.056, 0.064),
        ring(-0.27, 0.056, 0.058),
        ring(-0.271, 0.04, 0.04),
    ]);
    loft(&r)
}
pub fn sock() -> Mesh {
    loft(&[
        ring(-0.2, 0.045, 0.045),
        oval(-0.27, 0.047, 0.045, 0.052),
        ring(-0.36, 0.037, 0.039),
        ring(-0.44, 0.036, 0.042),
        ring(-0.46, 0.03, 0.03),
    ])
}
pub fn shoe() -> Mesh {
    // Lofted along the foot, then laid down: ring y runs heel to toe.
    let m = loft(&[
        ring(0.13, 0.02, 0.012),
        ring(0.122, 0.038, 0.024),
        ring(0.09, 0.048, 0.030),
        ring(0.04, 0.048, 0.034),
        ring(-0.02, 0.041, 0.040),
        ring(-0.08, 0.040, 0.042),
        ring(-0.115, 0.034, 0.036),
        ring(-0.128, 0.02, 0.02),
    ]);
    at(m.rotated_by(Quat::from_rotation_x(FRAC_PI_2)), Vec3::new(0.0, -0.462, 0.05))
}
pub fn glove() -> Mesh {
    join(
        at(ball(0.10, 0.12, 0.045), Vec3::new(0.0, -0.36, 0.04)),
        vec![at(ball(0.035, 0.075, 0.035), Vec3::new(0.0, -0.33, 0.075))],
    )
}
```

## Colors (sRGB)

| Team color | Value | Skin tone | Value |
|---|---|---|---|
| Blue (today's) | 0.08, 0.15, 0.71 | Fair | 0.93, 0.76, 0.64 |
| Red (today's) | 0.72, 0.17, 0.10 | Light (today's) | 0.80, 0.60, 0.45 |
| Green | 0.05, 0.38, 0.17 | Tan | 0.66, 0.45, 0.30 |
| Purple | 0.32, 0.12, 0.55 | Brown | 0.45, 0.28, 0.18 |
| Orange | 0.90, 0.40, 0.05 | Dark | 0.26, 0.16, 0.11 |
| Black | 0.05, 0.05, 0.06 | | |

The roughness and reflectance are in [research.md](research.md) R4.
