//! ZOOMORA in 3D, with Paquets' scene engine (WebGL 2): the heroes built from rounded
//! shapes, the eight worlds (track, scenery, weather) and the camera. Used by the home
//! diorama, the worlds explorer, the playable demo and the locker room turntable.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use paquets::scene::*;

use crate::content::{HEROES, Hero, Species};
use crate::game::{Game, Kind, State};

/// Width of a lane, in metres.
pub const LANE: f32 = 2.2;
/// How far the track is drawn ahead.
const SPAN: f32 = 76.0;
/// How far behind the hero the track goes on.
const BEHIND: f32 = 10.0;

fn hex(color: &str) -> u32 {
    u32::from_str_radix(color.trim_start_matches('#'), 16).unwrap_or(0xff00ff)
}

fn standard(color: u32, roughness: f32) -> MeshStandardMaterial {
    MeshStandardMaterial::new()
        .color(color)
        .roughness(roughness)
}

fn glow(color: u32) -> MeshStandardMaterial {
    MeshStandardMaterial::new()
        .color(color)
        .emissive(color)
        .roughness(0.4)
}

/// Shared geometries (the renderer uploads each one once).
pub struct Shapes {
    pub(crate) sphere: Geometry,
    pub(crate) sphere_lo: Geometry,
    pub(crate) cube: Geometry,
    pub(crate) cone: Geometry,
    pub(crate) cylinder: Geometry,
    pub(crate) torus: Geometry,
    pub(crate) tex: super::textures::Textures,
}

impl Shapes {
    pub fn new() -> Shapes {
        Shapes {
            sphere: SphereGeometry::new(1.0, 32, 20),
            sphere_lo: SphereGeometry::new(1.0, 12, 8),
            cube: BoxGeometry::new(1.0, 1.0, 1.0),
            cone: ConeGeometry::new(1.0, 1.0, 24),
            cylinder: CylinderGeometry::new(1.0, 1.0, 1.0, 24),
            torus: TorusGeometry::new(1.0, 0.28, 12, 40),
            tex: super::textures::Textures::new(),
        }
    }
}

/// Adds a mesh under `parent`, placed and scaled.
#[allow(clippy::too_many_arguments)]
fn part(
    scene: &mut Scene,
    parent: ObjectId,
    geometry: &Geometry,
    material: MeshStandardMaterial,
    pos: [f32; 3],
    scale: [f32; 3],
    rot: [f32; 3],
    shadow: bool,
) -> ObjectId {
    let id = scene.add_to(parent, Mesh::new(geometry.clone(), material));
    let o = &mut scene[id];
    o.position.set(pos[0], pos[1], pos[2]);
    o.scale.set(scale[0], scale[1], scale[2]);
    o.rotation.set(rot[0], rot[1], rot[2]);
    o.cast_shadow = shadow;
    id
}

fn group(scene: &mut Scene, parent: Option<ObjectId>) -> ObjectId {
    match parent {
        Some(p) => scene.add_to(p, Group::new()),
        None => scene.add(Group::new()),
    }
}

// ----- Heroes ---------------------------------------------------------------------------

/// What a hero is doing.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Anim {
    Idle,
    Run,
    /// Jumping, with the height in metres.
    Jump(f32),
    Slide,
    Fall,
    Win,
}

impl Anim {
    /// The animation named by the locker room (`idle`, `run`…).
    pub fn parse(name: &str, t: f32) -> Anim {
        match name {
            "run" => Anim::Run,
            "jump" => Anim::Jump(((t * 2.6).sin().max(0.0)) * 1.4),
            "slide" => Anim::Slide,
            "fall" => Anim::Fall,
            "win" => Anim::Win,
            _ => Anim::Idle,
        }
    }
}

/// The moving parts of a hero.
pub struct Rig {
    pub root: ObjectId,
    body: ObjectId,
    feet: [ObjectId; 2],
    arms: [ObjectId; 2],
    ears: Vec<ObjectId>,
    tail: Option<ObjectId>,
    wings: Vec<ObjectId>,
    spin: Vec<ObjectId>,
}

/// Builds a hero, facing `+z`, standing on `y = 0`, about 1.7 m tall.
pub fn build_hero(scene: &mut Scene, shapes: &Shapes, parent: ObjectId, hero: &Hero) -> Rig {
    let (body_c, belly_c, accent_c) = (hex(hero.colors.0), hex(hero.colors.1), hex(hero.colors.2));
    let ink = 0x2b2440;
    let dark = hex(&crate::art::darker(hero.colors.0));
    let root = group(scene, Some(parent));
    let body = group(scene, Some(root));
    scene[body].position.y = 0.95;
    let s = &shapes.sphere;
    let robot = hero.species == Species::Robot;
    let limbs = match hero.species {
        Species::Panda => ink,
        Species::Robot => dark,
        _ => body_c,
    };
    let feet_c = if hero.species == Species::Panda {
        ink
    } else {
        dark
    };

    // Body and belly.
    if robot {
        part(
            scene,
            body,
            &shapes.cube,
            standard(body_c, 0.35).metalness(0.4),
            [0.0, 0.0, 0.0],
            [1.5, 1.45, 1.3],
            [0.0; 3],
            true,
        );
        part(
            scene,
            body,
            &shapes.cube,
            standard(belly_c, 0.5),
            [0.0, -0.32, 0.62],
            [0.8, 0.36, 0.1],
            [0.0; 3],
            false,
        );
        part(
            scene,
            body,
            &shapes.cube,
            standard(ink, 0.2),
            [0.0, 0.18, 0.64],
            [1.1, 0.62, 0.08],
            [0.0; 3],
            false,
        );
        for x in [-0.25, 0.25] {
            part(
                scene,
                body,
                &shapes.cube,
                glow(accent_c),
                [x, 0.2, 0.69],
                [0.18, 0.24, 0.04],
                [0.0; 3],
                false,
            );
        }
        for (i, c) in [accent_c, 0xff5fa2, 0xffd23f].into_iter().enumerate() {
            part(
                scene,
                body,
                s,
                glow(c),
                [-0.22 + i as f32 * 0.22, -0.32, 0.68],
                [0.06; 3],
                [0.0; 3],
                false,
            );
        }
    } else {
        let (sx, sy) = if hero.species == Species::Monster {
            (0.88, 0.86)
        } else {
            (0.82, 0.78)
        };
        part(
            scene,
            body,
            s,
            standard(body_c, 0.55),
            [0.0; 3],
            [sx, sy, 0.76],
            [0.0; 3],
            true,
        );
        part(
            scene,
            body,
            s,
            standard(belly_c, 0.6),
            [0.0, -0.22, 0.38],
            [0.5, 0.42, 0.42],
            [0.0; 3],
            false,
        );
    }

    // The face.
    let eye_y = 0.16;
    match hero.species {
        Species::Monster => {
            part(
                scene,
                body,
                s,
                standard(0xffffff, 0.3),
                [0.0, 0.2, 0.6],
                [0.3, 0.32, 0.2],
                [0.0; 3],
                false,
            );
            part(
                scene,
                body,
                s,
                standard(ink, 0.2),
                [0.03, 0.2, 0.75],
                [0.15, 0.16, 0.08],
                [0.0; 3],
                false,
            );
            part(
                scene,
                body,
                s,
                glow(0xffffff),
                [0.08, 0.27, 0.81],
                [0.05; 3],
                [0.0; 3],
                false,
            );
        }
        Species::Robot => {}
        Species::Night => {
            for x in [-0.27, 0.27] {
                part(
                    scene,
                    body,
                    s,
                    glow(accent_c),
                    [x, eye_y, 0.66],
                    [0.16, 0.18, 0.1],
                    [0.0; 3],
                    false,
                );
                part(
                    scene,
                    body,
                    s,
                    standard(ink, 0.2),
                    [x * 0.95, eye_y, 0.74],
                    [0.06, 0.12, 0.05],
                    [0.0; 3],
                    false,
                );
            }
        }
        _ => {
            if hero.species == Species::Panda {
                for x in [-0.27_f32, 0.27] {
                    part(
                        scene,
                        body,
                        s,
                        standard(ink, 0.6),
                        [x, eye_y, 0.6],
                        [0.2, 0.24, 0.12],
                        [0.0, 0.0, -x.signum() * 0.4],
                        false,
                    );
                }
            }
            let iris = if hero.species == Species::Panda {
                0.09
            } else {
                0.12
            };
            for x in [-0.27, 0.27] {
                part(
                    scene,
                    body,
                    s,
                    standard(ink, 0.15),
                    [x, eye_y, 0.64],
                    [iris, iris * 1.25, 0.08],
                    [0.0; 3],
                    false,
                );
                part(
                    scene,
                    body,
                    s,
                    glow(0xffffff),
                    [x + 0.04, eye_y + 0.06, 0.71],
                    [0.04; 3],
                    [0.0; 3],
                    false,
                );
            }
        }
    }
    if !robot {
        for x in [-0.5, 0.5] {
            part(
                scene,
                body,
                s,
                standard(0xff7aa2, 0.7).opacity(0.75).transparent(true),
                [x, -0.05, 0.57],
                [0.11, 0.06, 0.04],
                [0.0; 3],
                false,
            );
        }
        let nose = match hero.species {
            Species::Rabbit | Species::Cat => 0xff7aa2,
            _ => ink,
        };
        if !matches!(hero.species, Species::Monster | Species::Night) {
            part(
                scene,
                body,
                s,
                standard(nose, 0.3),
                [0.0, 0.0, 0.76],
                [0.06, 0.05, 0.04],
                [0.0; 3],
                false,
            );
        }
    }

    // Ears, horns, antenna…
    let mut ears = Vec::new();
    let mut tail = None;
    let mut wings = Vec::new();
    let mut spin = Vec::new();
    let pivot = |scene: &mut Scene, x: f32, y: f32| {
        let g = group(scene, Some(body));
        scene[g].position.set(x, y, 0.0);
        g
    };
    match hero.species {
        Species::Fox | Species::Cat | Species::Night => {
            let h = match hero.species {
                Species::Night => 0.7,
                Species::Fox => 0.55,
                _ => 0.42,
            };
            for side in [-1.0_f32, 1.0] {
                let g = pivot(scene, side * 0.45, 0.55);
                part(
                    scene,
                    g,
                    &shapes.cone,
                    standard(body_c, 0.55),
                    [0.0, h / 2.0, 0.0],
                    [0.22, h, 0.14],
                    [0.0, 0.0, -side * 0.28],
                    true,
                );
                let inner = if hero.species == Species::Cat {
                    0xffb4c6
                } else {
                    ink
                };
                part(
                    scene,
                    g,
                    &shapes.cone,
                    standard(inner, 0.6),
                    [0.0, h * 0.42, 0.07],
                    [0.12, h * 0.6, 0.06],
                    [0.0, 0.0, -side * 0.28],
                    false,
                );
                ears.push(g);
            }
        }
        Species::Rabbit => {
            for side in [-1.0_f32, 1.0] {
                let g = pivot(scene, side * 0.24, 0.6);
                part(
                    scene,
                    g,
                    s,
                    standard(body_c, 0.55),
                    [0.0, 0.42, 0.0],
                    [0.15, 0.52, 0.1],
                    [0.0, 0.0, -side * 0.15],
                    true,
                );
                part(
                    scene,
                    g,
                    s,
                    standard(accent_c, 0.6),
                    [0.0, 0.42, 0.05],
                    [0.08, 0.38, 0.06],
                    [0.0, 0.0, -side * 0.15],
                    false,
                );
                ears.push(g);
            }
        }
        Species::Panda => {
            for side in [-1.0_f32, 1.0] {
                let g = pivot(scene, side * 0.55, 0.55);
                part(
                    scene,
                    g,
                    s,
                    standard(ink, 0.6),
                    [0.0; 3],
                    [0.22, 0.22, 0.14],
                    [0.0; 3],
                    true,
                );
                ears.push(g);
            }
        }
        Species::Monster => {
            for side in [-1.0_f32, 1.0] {
                let g = pivot(scene, side * 0.35, 0.68);
                part(
                    scene,
                    g,
                    &shapes.cone,
                    standard(accent_c, 0.5),
                    [0.0, 0.14, 0.0],
                    [0.12, 0.3, 0.12],
                    [0.0, 0.0, -side * 0.2],
                    true,
                );
                ears.push(g);
            }
        }
        Species::Robot => {
            let g = pivot(scene, 0.0, 0.72);
            part(
                scene,
                g,
                &shapes.cylinder,
                standard(ink, 0.4),
                [0.0, 0.25, 0.0],
                [0.03, 0.5, 0.03],
                [0.0; 3],
                false,
            );
            part(
                scene,
                g,
                s,
                glow(accent_c),
                [0.0, 0.55, 0.0],
                [0.1; 3],
                [0.0; 3],
                false,
            );
            ears.push(g);
        }
        Species::Magic => {
            let g = pivot(scene, 0.0, 0.78);
            part(
                scene,
                g,
                &shapes.cone,
                glow(0xffd23f),
                [0.0, 0.08, 0.0],
                [0.12, 0.25, 0.12],
                [0.0; 3],
                false,
            );
            part(
                scene,
                g,
                &shapes.cone,
                glow(0xffd23f),
                [0.0, -0.06, 0.0],
                [0.12, 0.2, 0.12],
                [PI, 0.0, 0.0],
                false,
            );
            ears.push(g);
            for i in 0..4 {
                let a = i as f32 / 4.0 * TAU;
                let g = pivot(scene, 0.0, 0.0);
                part(
                    scene,
                    g,
                    s,
                    glow(if i % 2 == 0 { 0xffffff } else { accent_c }),
                    [a.cos() * 1.1, 0.2 + (i as f32) * 0.12, a.sin() * 1.1],
                    [0.05; 3],
                    [0.0; 3],
                    false,
                );
                spin.push(g);
            }
        }
    }

    // Tails and wings.
    match hero.species {
        Species::Fox => {
            let g = pivot(scene, 0.0, -0.25);
            scene[g].position.z = -0.6;
            part(
                scene,
                g,
                s,
                standard(body_c, 0.55),
                [0.25, 0.25, -0.35],
                [0.26, 0.26, 0.55],
                [0.6, 0.6, 0.0],
                true,
            );
            part(
                scene,
                g,
                s,
                standard(0xffffff, 0.6),
                [0.42, 0.52, -0.62],
                [0.16, 0.16, 0.2],
                [0.6, 0.6, 0.0],
                false,
            );
            tail = Some(g);
        }
        Species::Rabbit => {
            let g = pivot(scene, 0.0, -0.35);
            part(
                scene,
                g,
                s,
                standard(0xffffff, 0.8),
                [0.0, 0.0, -0.75],
                [0.18; 3],
                [0.0; 3],
                false,
            );
            tail = Some(g);
        }
        Species::Cat => {
            let g = pivot(scene, 0.0, -0.35);
            part(
                scene,
                g,
                &shapes.cylinder,
                standard(body_c, 0.55),
                [0.18, 0.3, -0.72],
                [0.07, 0.75, 0.07],
                [-0.5, 0.0, -0.4],
                true,
            );
            tail = Some(g);
            part(
                scene,
                body,
                &shapes.torus,
                standard(accent_c, 0.6),
                [0.0, -0.42, 0.0],
                [0.62, 0.62, 0.62],
                [FRAC_PI_2, 0.0, 0.0],
                false,
            );
        }
        Species::Panda => {
            part(
                scene,
                body,
                &shapes.cylinder,
                standard(0x7ac74f, 0.6),
                [0.78, -0.1, 0.25],
                [0.06, 1.2, 0.06],
                [0.2, 0.0, 0.3],
                true,
            );
        }
        Species::Night => {
            for side in [-1.0_f32, 1.0] {
                let g = pivot(scene, side * 0.75, 0.0);
                part(
                    scene,
                    g,
                    s,
                    standard(belly_c, 0.5),
                    [side * 0.42, 0.05, -0.1],
                    [0.55, 0.32, 0.05],
                    [0.0, 0.0, side * 0.3],
                    true,
                );
                wings.push(g);
            }
        }
        Species::Magic => {
            for side in [-1.0_f32, 1.0] {
                let g = pivot(scene, side * 0.72, 0.15);
                part(
                    scene,
                    g,
                    s,
                    MeshStandardMaterial::new()
                        .color(0xffffff)
                        .emissive(0x9f7cff)
                        .opacity(0.55)
                        .transparent(true),
                    [side * 0.35, 0.1, -0.2],
                    [0.42, 0.24, 0.04],
                    [0.0, 0.0, side * 0.5],
                    false,
                );
                wings.push(g);
            }
        }
        _ => {}
    }

    // A backpack (a jetpack for Tiko), seen from behind while running.
    let pack = match hero.species {
        Species::Panda => 0x4a8fff,
        Species::Night => 0xffe66d,
        Species::Robot => 0xcfd6ff,
        _ => accent_c,
    };
    if robot {
        for x in [-0.28, 0.28] {
            part(
                scene,
                body,
                &shapes.cylinder,
                standard(pack, 0.3).metalness(0.6),
                [x, 0.0, -0.72],
                [0.2, 0.75, 0.2],
                [0.0; 3],
                true,
            );
            part(
                scene,
                body,
                &shapes.cone,
                glow(0xff9a3d),
                [x, -0.5, -0.72],
                [0.14, 0.32, 0.14],
                [PI, 0.0, 0.0],
                false,
            );
            part(
                scene,
                body,
                &shapes.sphere,
                glow(0xffd23f),
                [x, -0.42, -0.72],
                [0.1; 3],
                [0.0; 3],
                false,
            );
        }
    } else {
        part(
            scene,
            body,
            &shapes.cube,
            standard(pack, 0.45),
            [0.0, 0.0, -0.72],
            [0.5, 0.52, 0.22],
            [0.0; 3],
            true,
        );
        part(
            scene,
            body,
            s,
            standard(pack, 0.45),
            [0.0, 0.26, -0.72],
            [0.25, 0.08, 0.11],
            [0.0; 3],
            false,
        );
        part(
            scene,
            body,
            &shapes.cube,
            standard(dim_hex(pack), 0.5),
            [0.0, -0.1, -0.85],
            [0.36, 0.22, 0.06],
            [0.0; 3],
            false,
        );
        part(
            scene,
            body,
            &shapes.cube,
            glow(0xffffff),
            [0.0, 0.02, -0.885],
            [0.3, 0.025, 0.01],
            [0.0; 3],
            false,
        );
        for x in [-0.32, 0.32] {
            part(
                scene,
                body,
                &shapes.cube,
                standard(dim_hex(pack), 0.5),
                [x, 0.2, 0.05],
                [0.07, 0.7, 0.1],
                [0.0, 0.0, if x < 0.0 { 0.25 } else { -0.25 }],
                false,
            );
        }
        part(
            scene,
            body,
            &shapes.torus,
            standard(0xffd23f, 0.3).metalness(0.6),
            [0.16, -0.24, -0.9],
            [0.05; 3],
            [0.0; 3],
            false,
        );
    }
    // Each hero's accessory.
    match hero.species {
        Species::Fox => {
            for x in [-0.2, 0.2] {
                part(
                    scene,
                    body,
                    &shapes.torus,
                    standard(0xb8742a, 0.3).metalness(0.6),
                    [x, 0.5, 0.6],
                    [0.12, 0.12, 0.3],
                    [-0.35, 0.0, 0.0],
                    false,
                );
                part(
                    scene,
                    body,
                    s,
                    MeshStandardMaterial::new()
                        .color(0x6ec3ff)
                        .emissive(0x1f5a8a)
                        .roughness(0.05)
                        .metalness(0.4),
                    [x, 0.5, 0.6],
                    [0.1, 0.1, 0.04],
                    [-0.35, 0.0, 0.0],
                    false,
                );
            }
        }
        Species::Rabbit => {
            for x in [0.12, 0.36] {
                part(
                    scene,
                    body,
                    &shapes.cone,
                    standard(0xff5fa2, 0.4),
                    [x, 0.66, 0.12],
                    [0.1, 0.18, 0.06],
                    [0.0, 0.0, if x < 0.2 { FRAC_PI_2 } else { -FRAC_PI_2 }],
                    false,
                );
            }
            part(
                scene,
                body,
                s,
                standard(0xff8fc0, 0.4),
                [0.24, 0.66, 0.14],
                [0.06; 3],
                [0.0; 3],
                false,
            );
        }
        Species::Panda => {
            for x in [-0.11, 0.11] {
                part(
                    scene,
                    body,
                    &shapes.cone,
                    standard(0x4a8fff, 0.4),
                    [x, -0.52, 0.55],
                    [0.09, 0.16, 0.05],
                    [0.0, 0.0, if x < 0.0 { -FRAC_PI_2 } else { FRAC_PI_2 }],
                    false,
                );
            }
        }
        Species::Monster => {
            part(
                scene,
                body,
                s,
                standard(0xff5fa2, 0.4),
                [0.0, 0.62, 0.0],
                [0.48, 0.24, 0.48],
                [0.0; 3],
                true,
            );
            part(
                scene,
                body,
                &shapes.cylinder,
                standard(0xffd23f, 0.4),
                [0.0, 0.66, 0.0],
                [0.5, 0.05, 0.5],
                [0.0; 3],
                false,
            );
            part(
                scene,
                body,
                &shapes.cylinder,
                standard(ink, 0.4),
                [0.0, 0.92, 0.0],
                [0.03, 0.2, 0.03],
                [0.0; 3],
                false,
            );
            let prop = group(scene, Some(body));
            scene[prop].position.y = 1.02;
            for (c, a) in [(0x6ec3ff, 0.0_f32), (0x4fd8b0, PI)] {
                part(
                    scene,
                    prop,
                    s,
                    standard(c, 0.4),
                    [a.cos() * 0.22, 0.0, a.sin() * 0.22],
                    [0.22, 0.03, 0.07],
                    [0.0; 3],
                    false,
                );
            }
            spin.push(prop);
        }
        Species::Cat => {
            part(
                scene,
                body,
                &shapes.cylinder,
                standard(0xc9a26b, 0.7),
                [0.0, 0.62, 0.0],
                [0.72, 0.04, 0.72],
                [0.0; 3],
                true,
            );
            part(
                scene,
                body,
                &shapes.cylinder,
                standard(0xd9b47a, 0.7),
                [0.0, 0.78, 0.0],
                [0.4, 0.32, 0.4],
                [0.0; 3],
                true,
            );
            part(
                scene,
                body,
                &shapes.cylinder,
                standard(0xe63946, 0.6),
                [0.0, 0.7, 0.0],
                [0.41, 0.08, 0.41],
                [0.0; 3],
                false,
            );
        }
        Species::Night => {
            part(
                scene,
                body,
                s,
                standard(0x3b2a8c, 0.6),
                [0.0, -0.15, -0.55],
                [0.72, 0.8, 0.22],
                [0.25, 0.0, 0.0],
                true,
            );
            part(
                scene,
                body,
                &shapes.torus,
                glow(0xffe66d),
                [0.0, -0.38, 0.62],
                [0.07, 0.07, 0.3],
                [0.0; 3],
                false,
            );
        }
        Species::Magic => {
            part(
                scene,
                body,
                &shapes.cylinder,
                standard(0x8b5a2b, 0.6),
                [0.98, -0.05, 0.3],
                [0.03, 0.7, 0.03],
                [0.4, 0.0, -0.5],
                false,
            );
            part(
                scene,
                body,
                s,
                glow(0xffd23f),
                [1.15, 0.28, 0.42],
                [0.1; 3],
                [0.0; 3],
                false,
            );
        }
        Species::Robot => {}
    }

    // Arms and feet.
    let arm = |scene: &mut Scene, side: f32| {
        let g = group(scene, Some(body));
        scene[g]
            .position
            .set(side * (if robot { 0.8 } else { 0.78 }), -0.05, 0.05);
        part(
            scene,
            g,
            s,
            standard(limbs, 0.55),
            [side * 0.06, -0.2, 0.0],
            [0.14, 0.24, 0.14],
            [0.0; 3],
            true,
        );
        g
    };
    let arms = [arm(scene, -1.0), arm(scene, 1.0)];
    let foot = |scene: &mut Scene, side: f32| {
        let g = group(scene, Some(root));
        scene[g].position.set(side * 0.34, 0.14, 0.05);
        part(
            scene,
            g,
            s,
            standard(feet_c, 0.6),
            [0.0; 3],
            [0.22, 0.14, 0.3],
            [0.0; 3],
            true,
        );
        g
    };
    let feet = [foot(scene, -1.0), foot(scene, 1.0)];
    Rig {
        root,
        body,
        feet,
        arms,
        ears,
        tail,
        wings,
        spin,
    }
}

/// A darker shade of a color.
fn dim_hex(color: u32) -> u32 {
    let c = |shift: u32| ((((color >> shift) & 0xff) as f32 * 0.72) as u32) << shift;
    c(16) | c(8) | c(0)
}

/// Moves a hero's parts for `anim` at time `t` (seconds).
pub fn animate(scene: &mut Scene, rig: &Rig, anim: Anim, t: f32) {
    let run = (t * 16.0).sin();
    let (mut y, mut sx, mut sy, mut tilt, mut roll) = (0.0, 1.0, 1.0, 0.0, 0.0);
    let (mut feet, mut arms, mut ears) = (0.0, 0.0_f32, (t * 2.0).sin() * 0.05);
    let _ = arms;
    match anim {
        Anim::Idle => {
            let b = (t * 2.4).sin();
            sx = 1.0 + b * 0.02;
            sy = 1.0 - b * 0.02;
            arms = b * 0.12;
            if (t * 0.5).fract() > 0.9 {
                ears = (t * 30.0).sin() * 0.15;
            }
        }
        Anim::Run => {
            y = run.abs() * 0.16;
            tilt = 0.12;
            roll = run * 0.05;
            feet = run;
            arms = run * 0.7;
            ears = run * 0.08;
        }
        Anim::Jump(h) => {
            y = h;
            sy = 1.0 + (h * 0.08).min(0.1);
            sx = 1.0 - (h * 0.05).min(0.06);
            arms = -1.6 * (h / 1.4).min(1.0);
            feet = 0.4;
            tilt = -0.15;
        }
        Anim::Slide => {
            sy = 0.58;
            sx = 1.22;
            y = -0.25;
            tilt = 0.35;
            arms = -1.2;
        }
        Anim::Fall => {
            let p = (t * 0.6).fract();
            roll = (p * 3.0).min(1.0) * 1.35;
            y = if p < 0.33 { (p * 9.0).sin() * 0.4 } else { 0.0 };
            arms = 1.2;
        }
        Anim::Win => {
            let b = (t * 7.0).sin();
            y = b.max(0.0) * 0.55;
            sy = 1.0 + b * 0.04;
            arms = -2.4 + b * 0.3;
            ears = b * 0.15;
        }
    }
    let body = &mut scene[rig.body];
    body.position.y = 0.95 + y;
    body.scale.set(sx, sy, 1.0);
    body.rotation.set(tilt, 0.0, roll);
    for (i, foot) in rig.feet.iter().enumerate() {
        let side = if i == 0 { 1.0 } else { -1.0 };
        let o = &mut scene[*foot];
        o.position.z = 0.05 + feet * side * 0.3;
        o.position.y = 0.14
            + (feet * side).max(0.0) * 0.18
            + if matches!(anim, Anim::Jump(_)) {
                y * 0.85
            } else {
                0.0
            };
        o.rotation.x = -feet * side * 0.4;
    }
    for (i, arm) in rig.arms.iter().enumerate() {
        let side = if i == 0 { 1.0 } else { -1.0 };
        let o = &mut scene[*arm];
        let swing = if matches!(anim, Anim::Run | Anim::Idle) {
            arms * side
        } else {
            arms
        };
        o.rotation.set(
            swing,
            0.0,
            if matches!(anim, Anim::Win | Anim::Jump(_)) {
                -side * 0.5
            } else {
                0.0
            },
        );
    }
    for (i, ear) in rig.ears.iter().enumerate() {
        let side = if i == 0 { 1.0 } else { -1.0 };
        scene[*ear].rotation.z = ears * side;
    }
    if let Some(tail) = rig.tail {
        scene[tail].rotation.y = (t * if anim == Anim::Run { 16.0 } else { 5.0 }).sin() * 0.35;
    }
    for (i, wing) in rig.wings.iter().enumerate() {
        let side = if i == 0 { 1.0 } else { -1.0 };
        scene[*wing].rotation.y = (t * 18.0).sin() * 0.5 * side;
    }
    for (i, g) in rig.spin.iter().enumerate() {
        let speed = if rig.spin.len() == 1 { 18.0 } else { 1.6 };
        scene[*g].rotation.y = t * speed + i as f32;
    }
}

// ----- Worlds ---------------------------------------------------------------------------

use super::scenery::{self, CHUNK, Fx, THEMES};

/// The view of the camera.
#[derive(Clone, Copy, PartialEq)]
pub enum View {
    /// Behind the hero, for playing.
    Chase,
    /// Swinging gently, for the show.
    Showcase,
}

struct Pool {
    items: Vec<ObjectId>,
}

impl Pool {
    fn hide(&self, scene: &mut Scene) {
        for id in &self.items {
            scene[*id].visible = false;
        }
    }
}

/// A world in 3D, with its hero, ready to follow a [`Game`].
pub struct World3D {
    pub scene: Scene,
    pub camera: PerspectiveCamera,
    shapes: Shapes,
    pub theme: usize,
    hero_index: usize,
    hero_holder: ObjectId,
    rig: Rig,
    chunks: Vec<ObjectId>,
    props: Vec<(ObjectId, f32, f32)>,
    clouds: Vec<(ObjectId, f32)>,
    fx: Vec<(ObjectId, [f32; 3])>,
    coins: Pool,
    barriers: Pool,
    bars: Pool,
    trains: Pool,
    view: View,
    shake: f32,
    birds: Vec<(ObjectId, f32, f32)>,
    sea: Vec<(ObjectId, f32, f32)>,
    balloons: Vec<(ObjectId, f32)>,
    dust: Vec<(ObjectId, f32)>,
    dust_timer: f32,
    dust_next: usize,
    sparks: Vec<(ObjectId, [f32; 3], f32)>,
    spark_next: usize,
    trail: Vec<(ObjectId, f32)>,
    trail_timer: f32,
    trail_next: usize,
    fov: f32,
}

impl World3D {
    pub fn new(theme: usize, hero: usize, view: View) -> World3D {
        let shapes = Shapes::new();
        let mut scene = Scene::new();
        let placeholder = scene.add(Group::new());
        let rig = Rig {
            root: placeholder,
            body: placeholder,
            feet: [placeholder; 2],
            arms: [placeholder; 2],
            ears: Vec::new(),
            tail: None,
            wings: Vec::new(),
            spin: Vec::new(),
        };
        let pool = || Pool { items: Vec::new() };
        let mut world = World3D {
            scene,
            camera: PerspectiveCamera::new(55.0, 1.0, 0.1, 260.0),
            shapes,
            theme: theme % THEMES.len(),
            hero_index: hero % HEROES.len(),
            hero_holder: placeholder,
            rig,
            chunks: Vec::new(),
            props: Vec::new(),
            clouds: Vec::new(),
            fx: Vec::new(),
            coins: pool(),
            barriers: pool(),
            bars: pool(),
            trains: pool(),
            view,
            shake: 0.0,
            birds: Vec::new(),
            sea: Vec::new(),
            balloons: Vec::new(),
            dust: Vec::new(),
            dust_timer: 0.0,
            dust_next: 0,
            sparks: Vec::new(),
            spark_next: 0,
            trail: Vec::new(),
            trail_timer: 0.0,
            trail_next: 0,
            fov: 55.0,
        };
        world.build();
        world
    }

    /// Changes the world (rebuilds the scene).
    pub fn set_theme(&mut self, theme: usize) {
        if theme % THEMES.len() != self.theme {
            self.theme = theme % THEMES.len();
            self.build();
        }
    }

    pub fn set_hero(&mut self, hero: usize) {
        if hero % HEROES.len() == self.hero_index {
            return;
        }
        self.hero_index = hero % HEROES.len();
        self.scene.remove(self.rig.root);
        self.rig = build_hero(
            &mut self.scene,
            &self.shapes,
            self.hero_holder,
            &HEROES[self.hero_index],
        );
    }

    pub fn shake(&mut self) {
        self.shake = 0.45;
    }

    /// A burst of sparkles where a gem was picked up, in `lane`.
    pub fn burst(&mut self, lane: i32, y: f32) {
        for k in 0..10u32 {
            let n = self.spark_next;
            self.spark_next += 1;
            let i = n % self.sparks.len().max(1);
            let Some((id, vel, life)) = self.sparks.get_mut(i) else {
                return;
            };
            let a = k as f32 / 10.0 * TAU + scenery::rnd(n as u32) * 0.5;
            *vel = [
                a.cos() * 3.2,
                2.5 + scenery::rnd(n as u32 + 7) * 3.0,
                a.sin() * 2.0 - 1.0,
            ];
            *life = 0.55;
            let o = &mut self.scene[*id];
            o.visible = true;
            o.position.set(lane as f32 * LANE, y, -0.6);
        }
    }

    fn build(&mut self) {
        let theme = &THEMES[self.theme];
        let shapes = &self.shapes;
        let mut scene = Scene::new();
        scene.background = None;

        scene.add(HemisphereLight::new(
            0xffffff,
            theme.ground,
            theme.light * 0.6,
        ));
        let sun = scene.add(DirectionalLight::new(theme.key, theme.light));
        scene[sun].position.set(7.0, 13.0, 5.0);
        scene[sun].cast_shadow = true;
        scene[sun].shadow.extent = Some(18.0);
        scene[sun].shadow.map_size = 2048;
        scene[sun].shadow.radius = 2.0;
        let fill = scene.add(DirectionalLight::new(0xc9b8ff, theme.light * 0.3));
        scene[fill].position.set(-8.0, 4.0, -6.0);
        // A rim light from ahead, so the hero and the trains stand out.
        let rim = scene.add(DirectionalLight::new(0xffd6f0, theme.light * 0.45));
        scene[rim].position.set(2.0, 6.0, -14.0);

        // No ground: the path floats over a sea of clouds, islands far away.
        scenery::horizon(&mut scene, shapes, theme);
        self.sea.clear();
        let foam = scenery::mat(scenery::light(theme.palette[2], 0.82), 1.0)
            .emissive(scenery::dim(scenery::light(theme.palette[2], 0.82), 0.28));
        for i in 0..34u32 {
            let mut k = scenery::Kit::new(shapes);
            for j in 0..4u32 {
                let r = 2.5 + scenery::rnd(i * 13 + j) * 3.5;
                k.add(
                    &foam,
                    scenery::Sh::Low,
                    [
                        j as f32 * 2.8 - 4.0,
                        scenery::rnd(i * 7 + j) * 1.2,
                        (scenery::rnd(i + j * 9) - 0.5) * 3.0,
                    ],
                    [r, r * 0.45, r],
                    [0.0; 3],
                    false,
                );
            }
            let id = k.finish(&mut scene, None);
            let x = (scenery::rnd(i + 700) - 0.5) * 70.0;
            let slot = scenery::rnd(i + 710) * (SPAN + BEHIND + 20.0);
            self.sea.push((id, x, slot));
        }

        // The railway, in pieces that loop.
        self.chunks = (0..((SPAN + BEHIND) / CHUNK).ceil() as u32 + 1)
            .map(|i| {
                scenery::track_chunk(&mut scene, shapes, theme, LANE, i + self.theme as u32 * 13)
            })
            .collect();

        // Scenery on both sides.
        self.props.clear();
        let count = 20u32;
        for i in 0..count {
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            let seed = i + self.theme as u32 * 101;
            let id = scenery::prop(&mut scene, shapes, theme, seed, side);
            let x = side * (LANE * 1.5 + 6.6 + scenery::rnd(i * 3 + 1) * 3.0);
            let slot =
                (i / 2) as f32 / (count / 2) as f32 * (SPAN + BEHIND) + scenery::rnd(i) * 3.0;
            self.props.push((id, x, slot));
        }

        // The sun (or a moon) with a halo, and clouds.
        let sky = scene.add(Mesh::new(shapes.sphere.clone(), glow(theme.sun)));
        scene[sky].position.set(40.0, 38.0, -170.0);
        scene[sky].scale.set(9.0, 9.0, 9.0);
        let halo = scene.add(Mesh::new(
            shapes.sphere.clone(),
            MeshStandardMaterial::new()
                .color(theme.sun)
                .emissive(theme.sun)
                .opacity(0.18)
                .transparent(true),
        ));
        scene[halo].position.set(40.0, 38.0, -172.0);
        scene[halo].scale.set(15.0, 15.0, 15.0);
        self.clouds.clear();
        if !matches!(theme.prop, scenery::Prop::Space | scenery::Prop::Coral) {
            for i in 0..8u32 {
                let mut k = scenery::Kit::new(shapes);
                let white = scenery::mat(0xffffff, 1.0).emissive(0x3a3a4a);
                for j in 0..6u32 {
                    let r = 1.2 + scenery::rnd(i * 9 + j) * 1.6;
                    k.add(
                        &white,
                        scenery::Sh::Low,
                        [
                            j as f32 * 1.4 - 3.5,
                            (scenery::rnd(i + j * 4) - 0.3) * 1.2,
                            scenery::rnd(i + j) * 1.5,
                        ],
                        [r, r * 0.75, r],
                        [0.0; 3],
                        false,
                    );
                }
                let c = k.finish(&mut scene, None);
                scene[c].position.set(
                    (scenery::rnd(i * 2) - 0.5) * 120.0,
                    16.0 + scenery::rnd(i * 3) * 12.0,
                    -50.0 - scenery::rnd(i * 7) * 90.0,
                );
                self.clouds.push((c, scenery::rnd(i * 11) * 0.8 + 0.3));
            }
        }

        // Weather.
        self.fx.clear();
        for i in 0..40u32 {
            let colour = if theme.fx.0 == Fx::Confetti {
                theme.palette[i as usize % 4]
            } else {
                theme.fx.1
            };
            let p = scene.add(Mesh::new(shapes.sphere_lo.clone(), glow(colour)));
            let s = 0.05 + scenery::rnd(i * 13) * 0.08;
            scene[p].scale.set(s, s, s);
            if theme.fx.0 == Fx::Confetti {
                scene[p].scale.set(0.14, 0.03, 0.09);
            }
            let seed = [
                (scenery::rnd(i) - 0.5) * 26.0,
                scenery::rnd(i * 2) * 10.0,
                -scenery::rnd(i * 3) * 50.0,
            ];
            self.fx.push((p, seed));
        }

        // The pools of things on the track.
        self.coins = Pool {
            items: (0..40).map(|_| scenery::coin(&mut scene, shapes)).collect(),
        };
        self.barriers = Pool {
            items: (0..12)
                .map(|_| scenery::barrier(&mut scene, shapes))
                .collect(),
        };
        self.bars = Pool {
            items: (0..12)
                .map(|_| scenery::gantry(&mut scene, shapes))
                .collect(),
        };
        self.trains = Pool {
            items: (0..10)
                .map(|_| scenery::train(&mut scene, shapes, theme, Kind::Train.length()))
                .collect(),
        };
        for pool in [&self.coins, &self.barriers, &self.bars, &self.trains] {
            pool.hide(&mut scene);
        }

        // Birds and balloons.
        self.birds.clear();
        self.balloons.clear();
        if !matches!(theme.prop, scenery::Prop::Space | scenery::Prop::Coral) {
            let ink = scenery::mat(
                if theme.light < 2.0 {
                    0x1b1036
                } else {
                    0x3a3450
                },
                0.8,
            );
            for f in 0..3u32 {
                let mut k = scenery::Kit::new(shapes);
                for b in 0..5u32 {
                    let (bx, by, bz) = (
                        b as f32 * 1.1 - (b % 2) as f32 * 0.3,
                        (b as f32 * 0.7).sin() * 0.6,
                        b as f32 * 0.9,
                    );
                    for side in [-1.0_f32, 1.0] {
                        k.add(
                            &ink,
                            scenery::Sh::Cube,
                            [bx + side * 0.22, by, bz],
                            [0.45, 0.03, 0.12],
                            [0.0, 0.0, side * 0.45],
                            false,
                        );
                    }
                }
                let id = k.finish(&mut scene, None);
                scene[id].position.set(
                    (scenery::rnd(f + 300) - 0.5) * 80.0,
                    12.0 + scenery::rnd(f + 310) * 8.0,
                    -40.0 - scenery::rnd(f + 320) * 40.0,
                );
                self.birds
                    .push((id, 2.0 + scenery::rnd(f + 330) * 2.0, f as f32));
            }
            for i in 0..2u32 {
                let mut k = scenery::Kit::new(shapes);
                let (c1, c2) = (
                    theme.palette[i as usize % 4],
                    theme.palette[(i as usize + 2) % 4],
                );
                k.add(
                    &scenery::mat(c1, 0.5),
                    scenery::Sh::Sphere,
                    [0.0, 0.0, 0.0],
                    [1.6, 1.9, 1.6],
                    [0.0; 3],
                    false,
                );
                for band in 0..3 {
                    let y = -0.9 + band as f32 * 0.9;
                    let rr = (1.0 - (y / 1.9) * (y / 1.9)).sqrt() * 1.62;
                    k.add(
                        &scenery::mat(c2, 0.5),
                        scenery::Sh::Cyl,
                        [0.0, y, 0.0],
                        [rr, 0.28, rr],
                        [0.0; 3],
                        false,
                    );
                }
                k.add(
                    &scenery::mat(0x8b5a2b, 0.8),
                    scenery::Sh::Cube,
                    [0.0, -2.7, 0.0],
                    [0.6, 0.45, 0.6],
                    [0.0; 3],
                    false,
                );
                for (dx, dz) in [(-0.28, -0.28), (0.28, -0.28), (-0.28, 0.28), (0.28, 0.28)] {
                    k.add(
                        &scenery::mat(0x3a3450, 0.6),
                        scenery::Sh::Cube,
                        [dx, -2.05, dz],
                        [0.02, 0.9, 0.02],
                        [0.0; 3],
                        false,
                    );
                }
                let id = k.finish(&mut scene, None);
                scene[id].position.set(
                    if i == 0 { -18.0 } else { 22.0 },
                    14.0 + i as f32 * 5.0,
                    -55.0 - i as f32 * 25.0,
                );
                self.balloons.push((id, i as f32 * 2.0));
            }
        }
        // Dust under the hero's feet.
        self.dust = (0..12)
            .map(|_| {
                let id = scene.add(Mesh::new(
                    shapes.sphere_lo.clone(),
                    standard(0xffffff, 1.0).opacity(0.7).transparent(true),
                ));
                scene[id].visible = false;
                (id, 1.0)
            })
            .collect();

        // Sparkles for the gems, a glowing trail behind the hero.
        self.sparks = (0..30u32)
            .map(|i| {
                let c = if i % 3 == 0 { 0xffffff } else { 0xffd23f };
                let id = scene.add(Mesh::new(shapes.sphere_lo.clone(), glow(c)));
                scene[id].visible = false;
                (id, [0.0; 3], 0.0)
            })
            .collect();
        let tint = u32::from_str_radix(HEROES[self.hero_index].tint().trim_start_matches('#'), 16)
            .unwrap_or(0xff5fa2);
        self.trail = (0..16)
            .map(|_| {
                let id = scene.add(Mesh::new(
                    shapes.sphere_lo.clone(),
                    MeshStandardMaterial::new()
                        .color(tint)
                        .emissive(tint)
                        .opacity(0.38)
                        .transparent(true),
                ));
                scene[id].visible = false;
                (id, 1.0)
            })
            .collect();

        // The hero.
        self.hero_holder = group(&mut scene, None);
        self.rig = build_hero(
            &mut scene,
            shapes,
            self.hero_holder,
            &HEROES[self.hero_index],
        );
        self.scene = scene;
    }

    /// Places everything for the state of `game`, at `t` seconds.
    pub fn update(&mut self, game: &Game, t: f32, dt: f32) {
        let scene = &mut self.scene;
        let dist = game.distance;
        let total = SPAN + BEHIND;
        // The track flows towards the camera.
        let wrap = |slot: f32, span: f32| -((slot - dist).rem_euclid(span) - BEHIND);
        let chunk_span = self.chunks.len() as f32 * CHUNK;
        for (i, chunk) in self.chunks.iter().enumerate() {
            let z = -((i as f32 * CHUNK - dist).rem_euclid(chunk_span) - BEHIND - CHUNK);
            // The living path: each piece rises into place as it comes.
            let far = -(z - CHUNK);
            let rise = ((far - (SPAN - 30.0)) / 26.0).clamp(0.0, 1.0);
            let o = &mut scene[*chunk];
            o.position.set(0.0, -7.0 * rise * rise, z);
            o.rotation.x = rise * 0.25;
        }
        for (id, x, slot) in &self.sea {
            let span = SPAN + BEHIND + 20.0;
            let z = -((*slot - dist * 0.8).rem_euclid(span) - BEHIND - 10.0);
            scene[*id]
                .position
                .set(*x, -9.0 + (t * 0.3 + x).sin() * 0.3, z);
        }
        for (id, x, slot) in &self.props {
            let z = wrap(*slot, total);
            // Grows from the horizon instead of popping in.
            let grow = ((-z - (SPAN - 16.0)) / 16.0).clamp(0.0, 1.0);
            let k = 1.0 - grow * grow;
            let o = &mut scene[*id];
            o.position.set(*x, (t * 0.6 + *slot).sin() * 0.3 - 0.4, z);
            o.scale.set(k, k, k);
            o.visible = k > 0.02;
        }
        for (id, speed) in &self.clouds {
            let o = &mut scene[*id];
            o.position.x += speed * dt;
            if o.position.x > 70.0 {
                o.position.x = -70.0;
            }
        }
        let fx = THEMES[self.theme].fx.0;
        for (i, (id, seed)) in self.fx.iter().enumerate() {
            let fi = i as f32;
            let o = &mut scene[*id];
            let z = -((-seed[2] - dist * 0.6).rem_euclid(50.0)) + 4.0;
            let (x, y) = match fx {
                Fx::Fall | Fx::Confetti => (
                    seed[0] + (t + fi).sin() * 0.6,
                    10.0 - (seed[1] + t * 1.4).rem_euclid(10.0),
                ),
                Fx::Rise => (
                    seed[0] + (t * 0.8 + fi).sin() * 0.4,
                    (seed[1] + t * 1.1).rem_euclid(10.0),
                ),
                Fx::Float => (
                    seed[0] + (t * 0.5 + fi).sin() * 1.2,
                    0.8 + seed[1] * 0.5 + (t * 0.9 + fi).cos() * 0.6,
                ),
                Fx::Twinkle => (seed[0] * 2.0, 4.0 + seed[1] * 1.4),
            };
            o.position.set(x, y, z);
            if fx == Fx::Twinkle {
                let k = 0.04 + ((t * 3.0 + fi).sin() * 0.5 + 0.5) * 0.08;
                o.scale.set(k, k, k);
            }
            if fx == Fx::Confetti {
                o.rotation.set(t * 3.0 + fi, t * 2.0, fi);
            }
        }

        // Things.
        for pool in [&self.coins, &self.barriers, &self.bars, &self.trains] {
            pool.hide(scene);
        }
        let (mut c, mut b, mut r, mut tr) = (0, 0, 0, 0);
        for thing in &game.things {
            // Far ahead, or well behind the hero (a train would fill the camera).
            if thing.taken || thing.z > SPAN - 6.0 || thing.z < -5.0 {
                continue;
            }
            let x = thing.lane as f32 * LANE;
            let z = -thing.z;
            let grow = ((thing.z - (SPAN - 20.0)) / 14.0).clamp(0.0, 1.0);
            let k = 1.0 - grow;
            let slot = match thing.kind {
                Kind::Coin => {
                    let over = game.things.iter().any(|o| {
                        o.kind == Kind::Barrier
                            && o.lane == thing.lane
                            && (o.z - thing.z).abs() < 0.5
                    });
                    c += 1;
                    self.coins
                        .items
                        .get(c - 1)
                        .map(|id| (*id, if over { 2.3 } else { 1.2 }))
                }
                Kind::Barrier => {
                    b += 1;
                    self.barriers
                        .items
                        .get(b - 1)
                        .map(|id| (*id, scenery::PATH_Y))
                }
                Kind::Bar => {
                    r += 1;
                    self.bars.items.get(r - 1).map(|id| (*id, scenery::PATH_Y))
                }
                Kind::Train => {
                    tr += 1;
                    self.trains
                        .items
                        .get(tr - 1)
                        .map(|id| (*id, scenery::PATH_Y))
                }
            };
            if let Some((id, y)) = slot {
                let o = &mut scene[id];
                o.visible = true;
                let bob = if thing.kind == Kind::Coin {
                    (t * 4.0 + z).sin() * 0.12
                } else {
                    0.0
                };
                o.position.set(x, y + bob, z);
                o.scale.set(k, k, k);
                if thing.kind == Kind::Coin {
                    o.rotation.y = t * 4.0 + z * 0.3;
                }
            }
        }

        // Birds, balloons, dust.
        for (id, speed, phase) in &self.birds {
            let o = &mut scene[*id];
            o.position.x += speed * dt;
            o.position.y += (t * 1.5 + phase).sin() * 0.01;
            if o.position.x > 60.0 {
                o.position.x = -60.0;
            }
        }
        for (id, phase) in &self.balloons {
            let o = &mut scene[*id];
            o.position.y += (t * 0.4 + phase).sin() * 0.006;
            o.position.x += 0.15 * dt;
        }
        let running = game.state == State::Running && !game.jumping();
        self.dust_timer -= dt;
        if running && self.dust_timer <= 0.0 && !self.dust.is_empty() {
            self.dust_timer = 0.07;
            let i = self.dust_next % self.dust.len();
            self.dust_next += 1;
            let side = if i.is_multiple_of(2) { -0.3 } else { 0.3 };
            let (id, age) = &mut self.dust[i];
            *age = 0.0;
            let o = &mut scene[*id];
            o.visible = true;
            o.position.set(game.x * LANE + side, 0.35, 0.3);
        }
        for (id, age) in &mut self.dust {
            *age += dt;
            let o = &mut scene[*id];
            if *age > 0.45 {
                o.visible = false;
                continue;
            }
            o.position.z += game.speed * dt * 0.6;
            o.position.y += dt * 0.6;
            let k = (0.07 + *age * 0.45) * (1.0 - *age / 0.45).max(0.0);
            o.scale.set(k, k, k);
        }

        // The hero, running on the rails.
        let anim = match game.state {
            State::Over => Anim::Fall,
            State::Ready => Anim::Idle,
            State::Running if game.slide > 0.0 => Anim::Slide,
            State::Running if game.jumping() => Anim::Jump(game.y),
            State::Running => Anim::Run,
        };
        let hx = game.x * LANE;
        {
            let o = &mut scene[self.hero_holder];
            o.position.set(hx, scenery::PATH_Y, 0.0);
            o.rotation.y = PI - (game.lane as f32 - game.x) * 0.5;
        }
        animate(scene, &self.rig, anim, t);

        // Sparkles fly and fade; the trail follows the hero.
        for (id, vel, life) in &mut self.sparks {
            if *life <= 0.0 {
                continue;
            }
            *life -= dt;
            vel[1] -= 9.0 * dt;
            let o = &mut scene[*id];
            o.position.x += vel[0] * dt;
            o.position.y += vel[1] * dt;
            o.position.z += vel[2] * dt + game.speed * dt * 0.3;
            let k = (*life / 0.55).max(0.0) * 0.12;
            o.scale.set(k, k, k);
            o.visible = *life > 0.0;
        }
        self.trail_timer -= dt;
        if game.state == State::Running && self.trail_timer <= 0.0 && !self.trail.is_empty() {
            self.trail_timer = 0.025;
            let i = self.trail_next % self.trail.len();
            self.trail_next += 1;
            let (id, age) = &mut self.trail[i];
            *age = 0.0;
            let o = &mut scene[*id];
            o.visible = true;
            let body = if game.slide > 0.0 { 0.55 } else { 1.0 };
            o.position.set(hx, scenery::PATH_Y + body + game.y, 0.5);
        }
        for (id, age) in &mut self.trail {
            *age += dt;
            let o = &mut scene[*id];
            if *age > 0.35 {
                o.visible = false;
                continue;
            }
            o.position.z += game.speed * dt;
            let k = 0.2 * (1.0 - *age / 0.35);
            o.scale.set(k, k * 0.8, k);
        }

        // The camera.
        self.shake = (self.shake - dt).max(0.0);
        let jitter = self.shake * 0.6;
        let cam = &mut self.camera;
        match self.view {
            View::Chase => {
                // The view widens with the speed.
                let target = 55.0 + ((game.speed - 15.0) / 17.0).clamp(0.0, 1.0) * 12.0;
                self.fov += (target - self.fov) * (1.0 - (-dt * 3.0).exp());
                cam.fov = self.fov;
                cam.position.set(
                    hx * 0.55 + (t * 60.0).sin() * jitter,
                    4.3 + game.y * 0.25,
                    7.6,
                );
                cam.look_at([hx * 0.3, 1.2, -10.0]);
            }
            View::Showcase => {
                // Behind the hero, swinging gently from one side to the other.
                let a = (t * 0.22).sin() * 0.22;
                let d = 9.6;
                cam.position.set(
                    hx * 0.5 + a.sin() * d,
                    4.4 + (t * 0.35).sin() * 0.25,
                    a.cos() * d,
                );
                cam.look_at([hx * 0.4, 1.6, -10.0]);
            }
        }
    }
}

/// The locker room: one hero on a turning podium.
pub struct Podium {
    pub scene: Scene,
    pub camera: PerspectiveCamera,
    shapes: Shapes,
    hero: usize,
    holder: ObjectId,
    rig: Rig,
    ring: ObjectId,
}

impl Podium {
    pub fn new(hero: usize, tint: u32) -> Podium {
        let shapes = Shapes::new();
        let mut scene = Scene::new();
        scene.background = None;
        scene.add(HemisphereLight::new(0xffffff, 0xffd6f5, 1.6));
        let sun = scene.add(DirectionalLight::new(0xffffff, 2.8));
        scene[sun].position.set(3.0, 6.0, 5.0);
        scene[sun].cast_shadow = true;
        scene[sun].shadow.extent = Some(4.0);
        let rim = scene.add(DirectionalLight::new(0xc9a7ff, 1.4));
        scene[rim].position.set(-4.0, 3.0, -4.0);
        let base = scene.add(Mesh::new(shapes.cylinder.clone(), standard(0xffffff, 0.5)));
        scene[base].scale.set(1.7, 0.3, 1.7);
        scene[base].position.y = -0.15;
        scene[base].receive_shadow = true;
        let ring = scene.add(Mesh::new(shapes.torus.clone(), glow(tint)));
        scene[ring].scale.set(1.72, 1.72, 0.3);
        scene[ring].rotation.x = FRAC_PI_2;
        let holder = group(&mut scene, None);
        let rig = build_hero(&mut scene, &shapes, holder, &HEROES[hero]);
        let mut camera = PerspectiveCamera::new(38.0, 1.0, 0.1, 50.0);
        camera.position.set(0.0, 1.7, 5.6);
        camera.look_at([0.0, 1.0, 0.0]);
        Podium {
            scene,
            camera,
            shapes,
            hero,
            holder,
            rig,
            ring,
        }
    }

    pub fn set_hero(&mut self, hero: usize, tint: u32) {
        if hero != self.hero {
            self.hero = hero;
            self.scene.remove(self.rig.root);
            self.rig = build_hero(&mut self.scene, &self.shapes, self.holder, &HEROES[hero]);
            if let Some(m) = self.scene[self.ring].mesh_mut() {
                m.material = glow(tint).into();
            }
        }
    }

    pub fn update(&mut self, anim: Anim, t: f32) {
        animate(&mut self.scene, &self.rig, anim, t);
        self.scene[self.ring].rotation.z = t;
        self.scene[self.ring].position.y = 0.02 + (t * 2.0).sin() * 0.03;
    }
}
