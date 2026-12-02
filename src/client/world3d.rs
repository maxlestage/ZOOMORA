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

/// A small deterministic hash, for the scenery.
fn rnd(seed: u32) -> f32 {
    let mut x = seed.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x % 10_000) as f32 / 10_000.0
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
    sphere: Geometry,
    sphere_lo: Geometry,
    cube: Geometry,
    cone: Geometry,
    cylinder: Geometry,
    torus: Geometry,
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
        scene[*g].rotation.y = t * 1.6 + i as f32;
    }
}

// ----- Worlds ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq)]
enum Prop {
    Buildings,
    Candy,
    Mushrooms,
    Pines,
    Palms,
    Planets,
    Pumpkins,
    Coral,
}

#[derive(Clone, Copy, PartialEq)]
enum Fx {
    Confetti,
    Fall,
    Float,
    Rise,
    Twinkle,
}

pub struct Theme {
    ground: u32,
    road: (u32, u32),
    line: u32,
    palette: [u32; 4],
    train: u32,
    sun: u32,
    prop: Prop,
    fx: (Fx, u32),
    light: f32,
}

/// One theme per world, in the order of `content::WORLDS`.
pub const THEMES: [Theme; 8] = [
    Theme {
        ground: 0x9be7c4,
        road: (0x5b4f8f, 0x51467f),
        line: 0xffffff,
        palette: [0xff8fc0, 0x8f82ff, 0x6ec3ff, 0xffd23f],
        train: 0xff5fa2,
        sun: 0xffd23f,
        prop: Prop::Buildings,
        fx: (Fx::Confetti, 0xffd23f),
        light: 2.6,
    },
    Theme {
        ground: 0xffc9e4,
        road: (0x9c5f3c, 0x8a5232),
        line: 0xfff7d6,
        palette: [0xff5fa2, 0x6ec3ff, 0x4fd8b0, 0xffd23f],
        train: 0x6ec3ff,
        sun: 0xffffff,
        prop: Prop::Candy,
        fx: (Fx::Fall, 0xff8fc0),
        light: 2.6,
    },
    Theme {
        ground: 0x2e7d5b,
        road: (0x4a3b2a, 0x3f3224),
        line: 0xb8ffda,
        palette: [0xe63946, 0xff8a3d, 0xc9a7ff, 0x4fd8b0],
        train: 0xffd23f,
        sun: 0xc9f7ff,
        prop: Prop::Mushrooms,
        fx: (Fx::Float, 0xd4ff7a),
        light: 1.4,
    },
    Theme {
        ground: 0xf2f9ff,
        road: (0x9fb9d6, 0x93aecb),
        line: 0xffffff,
        palette: [0x2f8f6b, 0x3aa37a, 0xcfe6ff, 0xffffff],
        train: 0xe63946,
        sun: 0xffffff,
        prop: Prop::Pines,
        fx: (Fx::Fall, 0xffffff),
        light: 2.4,
    },
    Theme {
        ground: 0xffe4a1,
        road: (0x3fb6c8, 0x35a3b4),
        line: 0xffffff,
        palette: [0x3fd0b5, 0x8b5a2b, 0xff8a3d, 0x29c2ff],
        train: 0xff8a3d,
        sun: 0xffd23f,
        prop: Prop::Palms,
        fx: (Fx::Rise, 0xffffff),
        light: 2.8,
    },
    Theme {
        ground: 0x241552,
        road: (0x3b2a8c, 0x31237a),
        line: 0x6ef0ff,
        palette: [0xff8fc0, 0x6ec3ff, 0xffd23f, 0x4fd8b0],
        train: 0x8f82ff,
        sun: 0xff8fc0,
        prop: Prop::Planets,
        fx: (Fx::Twinkle, 0xffffff),
        light: 1.3,
    },
    Theme {
        ground: 0x2a1a3f,
        road: (0x3d2b55, 0x34244a),
        line: 0xff8a3d,
        palette: [0xff8a3d, 0x4a3b6b, 0x7c6a9e, 0x9be15d],
        train: 0x7c6a9e,
        sun: 0xfff4c2,
        prop: Prop::Pumpkins,
        fx: (Fx::Float, 0xff8a3d),
        light: 1.2,
    },
    Theme {
        ground: 0xf5d78e,
        road: (0x2a7fb5, 0x2472a3),
        line: 0xbff3ff,
        palette: [0xff7aa2, 0xffa64d, 0xc9a7ff, 0x4fd8b0],
        train: 0xffd23f,
        sun: 0xbff3ff,
        prop: Prop::Coral,
        fx: (Fx::Rise, 0xffffff),
        light: 1.8,
    },
];

/// Builds one piece of scenery for `theme`, at the origin of a new group.
fn build_prop(scene: &mut Scene, shapes: &Shapes, theme: &Theme, seed: u32) -> ObjectId {
    let g = group(scene, None);
    let r = |k: u32| rnd(seed * 7 + k);
    let pick = |k: u32| theme.palette[(r(k) * 4.0) as usize % 4];
    let s = &shapes.sphere;
    match theme.prop {
        Prop::Buildings => {
            let (w, h, d) = (1.8 + r(1) * 1.6, 3.0 + r(2) * 6.0, 1.8 + r(3) * 1.4);
            part(
                scene,
                g,
                &shapes.cube,
                standard(pick(4), 0.6),
                [0.0, h / 2.0, 0.0],
                [w, h, d],
                [0.0; 3],
                true,
            );
            let rows = (h / 1.1) as i32;
            for i in 0..rows {
                let lit = r(10 + i as u32) > 0.35;
                let m = if lit {
                    glow(0xfff1a8)
                } else {
                    standard(0x3b2f6b, 0.3)
                };
                for side in [-1.0_f32, 1.0] {
                    part(
                        scene,
                        g,
                        &shapes.cube,
                        m.clone(),
                        [side * (w / 2.0 + 0.01), 0.8 + i as f32 * 1.1, 0.0],
                        [0.02, 0.45, d * 0.7],
                        [0.0; 3],
                        false,
                    );
                }
            }
            part(
                scene,
                g,
                &shapes.cube,
                standard(0xffffff, 0.5),
                [0.0, h + 0.1, 0.0],
                [w + 0.2, 0.2, d + 0.2],
                [0.0; 3],
                false,
            );
        }
        Prop::Candy => {
            if r(1) > 0.5 {
                let h = 2.2 + r(2) * 1.8;
                part(
                    scene,
                    g,
                    &shapes.cylinder,
                    standard(0xffffff, 0.4),
                    [0.0, h / 2.0, 0.0],
                    [0.08, h, 0.08],
                    [0.0; 3],
                    true,
                );
                part(
                    scene,
                    g,
                    &shapes.cylinder,
                    standard(pick(3), 0.25),
                    [0.0, h + 0.5, 0.0],
                    [0.8, 0.22, 0.8],
                    [FRAC_PI_2, 0.0, 0.0],
                    true,
                );
                part(
                    scene,
                    g,
                    &shapes.torus,
                    standard(0xffffff, 0.3),
                    [0.0, h + 0.5, 0.0],
                    [0.5, 0.5, 0.9],
                    [0.0; 3],
                    false,
                );
            } else {
                part(
                    scene,
                    g,
                    &shapes.cylinder,
                    standard(0xd99a6c, 0.6),
                    [0.0, 0.5, 0.0],
                    [0.8, 1.0, 0.8],
                    [0.0; 3],
                    true,
                );
                part(
                    scene,
                    g,
                    s,
                    standard(pick(3), 0.45),
                    [0.0, 1.1, 0.0],
                    [0.95, 0.65, 0.95],
                    [0.0; 3],
                    true,
                );
                part(
                    scene,
                    g,
                    s,
                    glow(0xe63946),
                    [0.0, 1.85, 0.0],
                    [0.18; 3],
                    [0.0; 3],
                    false,
                );
            }
        }
        Prop::Mushrooms => {
            let h = 0.8 + r(1) * 1.8;
            part(
                scene,
                g,
                &shapes.cylinder,
                standard(0xfff3e0, 0.7),
                [0.0, h / 2.0, 0.0],
                [0.25, h, 0.25],
                [0.0; 3],
                true,
            );
            let cap = pick(2);
            part(
                scene,
                g,
                s,
                MeshStandardMaterial::new()
                    .color(cap)
                    .emissive(cap)
                    .roughness(0.5),
                [0.0, h, 0.0],
                [1.0 + r(3) * 0.4, 0.55, 1.0 + r(3) * 0.4],
                [0.0; 3],
                true,
            );
            for i in 0..5 {
                let a = i as f32 * 1.3 + r(4) * 2.0;
                part(
                    scene,
                    g,
                    &shapes.sphere_lo,
                    glow(0xffffff),
                    [a.cos() * 0.6, h + 0.32, a.sin() * 0.6],
                    [0.11; 3],
                    [0.0; 3],
                    false,
                );
            }
        }
        Prop::Pines => {
            let h = 2.5 + r(1) * 2.5;
            part(
                scene,
                g,
                &shapes.cylinder,
                standard(0x8b5a2b, 0.8),
                [0.0, 0.4, 0.0],
                [0.2, 0.8, 0.2],
                [0.0; 3],
                true,
            );
            for i in 0..3 {
                let k = i as f32;
                let w = 1.3 - k * 0.32;
                part(
                    scene,
                    g,
                    &shapes.cone,
                    standard(pick(1 + i), 0.7),
                    [0.0, 0.9 + k * h * 0.25, 0.0],
                    [w, h * 0.4, w],
                    [0.0; 3],
                    true,
                );
                part(
                    scene,
                    g,
                    &shapes.cone,
                    standard(0xffffff, 0.8),
                    [0.0, 1.05 + k * h * 0.25 + h * 0.08, 0.0],
                    [w * 0.55, h * 0.18, w * 0.55],
                    [0.0; 3],
                    false,
                );
            }
        }
        Prop::Palms => {
            let h = 3.2 + r(1) * 2.0;
            let lean = (r(2) - 0.5) * 0.5;
            part(
                scene,
                g,
                &shapes.cylinder,
                standard(0x9c6b3c, 0.8),
                [lean * h * 0.5, h / 2.0, 0.0],
                [0.16, h, 0.16],
                [0.0, 0.0, -lean],
                true,
            );
            for i in 0..6 {
                let a = i as f32 / 6.0 * TAU;
                part(
                    scene,
                    g,
                    s,
                    standard(0x2fbf71, 0.6),
                    [lean * h + a.cos() * 0.8, h + 0.1, a.sin() * 0.8],
                    [0.95, 0.12, 0.32],
                    [0.0, -a, -0.35],
                    true,
                );
            }
            part(
                scene,
                g,
                s,
                standard(0x7a4a24, 0.6),
                [lean * h, h - 0.15, 0.2],
                [0.18; 3],
                [0.0; 3],
                false,
            );
        }
        Prop::Planets => {
            let size = 0.6 + r(1) * 1.2;
            let y = 2.0 + r(2) * 5.0;
            part(
                scene,
                g,
                s,
                MeshStandardMaterial::new()
                    .color(pick(3))
                    .emissive(pick(3))
                    .roughness(0.5),
                [0.0, y, 0.0],
                [size; 3],
                [0.0; 3],
                false,
            );
            if r(4) > 0.4 {
                part(
                    scene,
                    g,
                    &shapes.torus,
                    glow(0xffd23f),
                    [0.0, y, 0.0],
                    [size * 1.6, size * 1.6, size * 0.5],
                    [1.2, 0.3, 0.0],
                    false,
                );
            }
            part(
                scene,
                g,
                &shapes.cone,
                standard(0x3b2a8c, 0.6),
                [0.0, 0.5, 0.0],
                [0.6, 1.0 + r(5), 0.6],
                [0.0; 3],
                true,
            );
        }
        Prop::Pumpkins => {
            if r(1) > 0.4 {
                let k = 0.6 + r(2) * 0.6;
                part(
                    scene,
                    g,
                    s,
                    MeshStandardMaterial::new()
                        .color(0xff8a3d)
                        .emissive(0x6b2a00)
                        .roughness(0.5),
                    [0.0, 0.45 * k, 0.0],
                    [0.7 * k, 0.5 * k, 0.7 * k],
                    [0.0; 3],
                    true,
                );
                part(
                    scene,
                    g,
                    &shapes.cylinder,
                    standard(0x4f7a2a, 0.7),
                    [0.0, 0.95 * k, 0.0],
                    [0.07, 0.25, 0.07],
                    [0.0; 3],
                    false,
                );
                for x in [-0.22, 0.22] {
                    part(
                        scene,
                        g,
                        &shapes.cone,
                        glow(0xffd23f),
                        [x * k, 0.5 * k, 0.66 * k],
                        [0.09, 0.12, 0.02],
                        [FRAC_PI_2, 0.0, 0.0],
                        false,
                    );
                }
            } else {
                part(
                    scene,
                    g,
                    &shapes.cylinder,
                    standard(0x3a2a4f, 0.9),
                    [0.0, 1.5, 0.0],
                    [0.14, 3.0, 0.14],
                    [0.0, 0.0, 0.1],
                    true,
                );
                for i in 0..3 {
                    let a = i as f32 * 2.1;
                    part(
                        scene,
                        g,
                        &shapes.cylinder,
                        standard(0x3a2a4f, 0.9),
                        [a.cos() * 0.4, 2.4 + i as f32 * 0.25, a.sin() * 0.4],
                        [0.06, 1.0, 0.06],
                        [a.sin() * 0.9, 0.0, a.cos() * 0.9],
                        false,
                    );
                }
            }
        }
        Prop::Coral => {
            for i in 0..3 {
                let k = i as f32;
                let h = 0.8 + r(i) * 1.8;
                let c = pick(5 + i);
                part(
                    scene,
                    g,
                    &shapes.cylinder,
                    standard(c, 0.6),
                    [k * 0.35 - 0.35, h / 2.0, r(9 + i) * 0.4],
                    [0.15, h, 0.15],
                    [0.0, 0.0, (k - 1.0) * 0.3],
                    true,
                );
                part(
                    scene,
                    g,
                    s,
                    glow(c),
                    [k * 0.35 - 0.35 + (k - 1.0) * h * -0.3, h, r(9 + i) * 0.4],
                    [0.2; 3],
                    [0.0; 3],
                    false,
                );
            }
        }
    }
    g
}

/// The view of the camera.
#[derive(Clone, Copy, PartialEq)]
pub enum View {
    /// Behind the hero, for playing.
    Chase,
    /// Slowly swinging around, for the show.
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
    tiles: Vec<ObjectId>,
    dashes: Vec<ObjectId>,
    props: Vec<(ObjectId, f32, f32)>,
    clouds: Vec<(ObjectId, f32)>,
    fx: Vec<(ObjectId, [f32; 3])>,
    coins: Pool,
    barriers: Pool,
    bars: Pool,
    trains: Pool,
    view: View,
    shake: f32,
}

impl World3D {
    pub fn new(theme: usize, hero: usize, view: View) -> World3D {
        let shapes = Shapes::new();
        let mut scene = Scene::new();
        let placeholder = scene.add(Group::new());
        let mut world = World3D {
            scene,
            camera: PerspectiveCamera::new(55.0, 1.0, 0.1, 200.0),
            shapes,
            theme,
            hero_index: hero,
            hero_holder: placeholder,
            rig: Rig {
                root: placeholder,
                body: placeholder,
                feet: [placeholder; 2],
                arms: [placeholder; 2],
                ears: Vec::new(),
                tail: None,
                wings: Vec::new(),
                spin: Vec::new(),
            },
            tiles: Vec::new(),
            dashes: Vec::new(),
            props: Vec::new(),
            clouds: Vec::new(),
            fx: Vec::new(),
            coins: Pool { items: Vec::new() },
            barriers: Pool { items: Vec::new() },
            bars: Pool { items: Vec::new() },
            trains: Pool { items: Vec::new() },
            view,
            shake: 0.0,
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
        if hero == self.hero_index {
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

    fn build(&mut self) {
        let theme = &THEMES[self.theme];
        let scene = &mut self.scene;
        *scene = Scene::new();
        scene.background = None;
        let shapes = &self.shapes;

        scene.add(HemisphereLight::new(
            0xffffff,
            theme.ground,
            theme.light * 0.55,
        ));
        let sun = scene.add(DirectionalLight::new(0xfff4e0, theme.light));
        scene[sun].position.set(6.0, 12.0, 6.0);
        scene[sun].cast_shadow = true;
        scene[sun].shadow.extent = Some(16.0);
        scene[sun].shadow.map_size = 1024;

        // Ground, road, dashes.
        let ground = scene.add(Mesh::new(
            PlaneGeometry::new(160.0, 200.0),
            standard(theme.ground, 0.95),
        ));
        scene[ground].rotation.x = -FRAC_PI_2;
        scene[ground].position.set(0.0, -0.02, -60.0);
        scene[ground].receive_shadow = true;
        self.tiles.clear();
        let count = ((SPAN + BEHIND) / 4.0) as usize;
        for i in 0..count {
            let c = if i % 2 == 0 {
                theme.road.0
            } else {
                theme.road.1
            };
            let t = scene.add(Mesh::new(shapes.cube.clone(), standard(c, 0.8)));
            scene[t].scale.set(LANE * 3.2, 0.1, 4.0);
            scene[t].receive_shadow = true;
            self.tiles.push(t);
        }
        // Side rails.
        for side in [-1.0_f32, 1.0] {
            let rail = scene.add(Mesh::new(shapes.cube.clone(), standard(0xffffff, 0.4)));
            scene[rail].scale.set(0.18, 0.25, SPAN + BEHIND);
            scene[rail]
                .position
                .set(side * LANE * 1.65, 0.1, -(SPAN - BEHIND) / 2.0);
            scene[rail].receive_shadow = true;
        }
        self.dashes.clear();
        for i in 0..(count * 2) {
            let d = scene.add(Mesh::new(shapes.cube.clone(), glow(theme.line)));
            let lane = if i % 2 == 0 { -0.5 } else { 0.5 };
            scene[d].scale.set(0.12, 0.02, 1.6);
            scene[d].position.set(lane * LANE, 0.06, 0.0);
            self.dashes.push(d);
        }

        // Scenery on both sides.
        self.props.clear();
        for i in 0..22u32 {
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            let id = build_prop(scene, shapes, theme, i + self.theme as u32 * 101);
            let x = side * (LANE * 1.65 + 2.6 + rnd(i * 3 + 1) * 5.0);
            let slot = i as f32 / 22.0 * (SPAN + BEHIND) + rnd(i) * 2.0;
            scene[id].rotation.y = rnd(i * 5) * TAU;
            self.props.push((id, x, slot));
        }

        // Sky: the sun (or a moon), clouds.
        let sky = scene.add(Mesh::new(shapes.sphere.clone(), glow(theme.sun)));
        scene[sky].position.set(26.0, 26.0, -110.0);
        scene[sky].scale.set(7.0, 7.0, 7.0);
        self.clouds.clear();
        if !matches!(theme.prop, Prop::Planets | Prop::Coral) {
            for i in 0..6u32 {
                let c = group(scene, None);
                for k in 0..4u32 {
                    let r = 1.0 + rnd(i * 9 + k) * 1.2;
                    part(
                        scene,
                        c,
                        &shapes.sphere_lo,
                        standard(0xffffff, 1.0).emissive(0x404050),
                        [k as f32 * 1.3 - 2.0, rnd(i + k * 4) * 0.8, 0.0],
                        [r, r * 0.8, r],
                        [0.0; 3],
                        false,
                    );
                }
                scene[c].position.set(
                    (rnd(i * 2) - 0.5) * 70.0,
                    11.0 + rnd(i * 3) * 8.0,
                    -30.0 - rnd(i * 7) * 60.0,
                );
                self.clouds.push((c, rnd(i * 11) * 0.6 + 0.3));
            }
        }

        // Weather.
        self.fx.clear();
        for i in 0..36u32 {
            let p = scene.add(Mesh::new(shapes.sphere_lo.clone(), glow(theme.fx.1)));
            let s = 0.05 + rnd(i * 13) * 0.08;
            scene[p].scale.set(s, s, s);
            if theme.fx.0 == Fx::Confetti {
                scene[p].scale.set(0.12, 0.04, 0.08);
                if let Some(m) = scene[p].mesh_mut() {
                    m.material = glow(theme.palette[i as usize % 4]).into();
                }
            }
            let seed = [(rnd(i) - 0.5) * 24.0, rnd(i * 2) * 10.0, -rnd(i * 3) * 50.0];
            self.fx.push((p, seed));
        }

        // The pools of things on the track.
        let mk = |scene: &mut Scene, n: usize, f: &dyn Fn(&mut Scene) -> ObjectId| Pool {
            items: (0..n).map(|_| f(scene)).collect(),
        };
        self.coins = mk(scene, 40, &|scene| {
            let g = group(scene, None);
            part(
                scene,
                g,
                &shapes.cylinder,
                MeshStandardMaterial::new()
                    .color(0xffd23f)
                    .emissive(0x7a5200)
                    .metalness(0.7)
                    .roughness(0.25),
                [0.0; 3],
                [0.42, 0.1, 0.42],
                [FRAC_PI_2, 0.0, 0.0],
                true,
            );
            part(
                scene,
                g,
                &shapes.cylinder,
                glow(0xffe680),
                [0.0, 0.0, 0.0],
                [0.26, 0.12, 0.26],
                [FRAC_PI_2, 0.0, 0.0],
                false,
            );
            g
        });
        self.barriers = mk(scene, 12, &|scene| {
            let g = group(scene, None);
            for x in [-0.85, 0.85] {
                part(
                    scene,
                    g,
                    &shapes.cube,
                    standard(0x2b2440, 0.5),
                    [x, 0.5, 0.0],
                    [0.14, 1.0, 0.14],
                    [0.0; 3],
                    true,
                );
            }
            for i in 0..4 {
                let c = if i % 2 == 0 { 0xff5fa2 } else { 0xffffff };
                part(
                    scene,
                    g,
                    &shapes.cube,
                    standard(c, 0.45),
                    [-0.675 + i as f32 * 0.45, 0.78, 0.0],
                    [0.45, 0.42, 0.16],
                    [0.0; 3],
                    true,
                );
            }
            g
        });
        self.bars = mk(scene, 12, &|scene| {
            let g = group(scene, None);
            for x in [-0.95, 0.95] {
                part(
                    scene,
                    g,
                    &shapes.cube,
                    standard(0x2b2440, 0.5),
                    [x, 1.45, 0.0],
                    [0.16, 2.9, 0.16],
                    [0.0; 3],
                    true,
                );
            }
            for i in 0..5 {
                let c = if i % 2 == 0 { 0xffd23f } else { 0x2b2440 };
                part(
                    scene,
                    g,
                    &shapes.cube,
                    standard(c, 0.45),
                    [-0.8 + i as f32 * 0.4, 2.55, 0.0],
                    [0.4, 0.55, 0.2],
                    [0.0; 3],
                    true,
                );
            }
            g
        });
        let train_c = theme.train;
        self.trains = mk(scene, 10, &|scene| {
            let g = group(scene, None);
            let len = Kind::Train.length();
            part(
                scene,
                g,
                &shapes.cube,
                standard(train_c, 0.4).metalness(0.2),
                [0.0, 1.75, -len / 2.0],
                [1.9, 3.1, len],
                [0.0; 3],
                true,
            );
            part(
                scene,
                g,
                &shapes.cylinder,
                standard(0xffffff, 0.4),
                [0.0, 3.3, -len / 2.0],
                [0.95, len, 0.3],
                [FRAC_PI_2, 0.0, 0.0],
                true,
            );
            part(
                scene,
                g,
                &shapes.cube,
                glow(0xbff3ff),
                [0.0, 2.45, 0.02],
                [1.5, 0.9, 0.05],
                [0.0; 3],
                false,
            );
            for side in [-1.0_f32, 1.0] {
                part(
                    scene,
                    g,
                    &shapes.cube,
                    glow(0xbff3ff),
                    [side * 0.96, 2.45, -len / 2.0],
                    [0.04, 0.7, len * 0.85],
                    [0.0; 3],
                    false,
                );
                part(
                    scene,
                    g,
                    &shapes.sphere,
                    glow(0xffd23f),
                    [side * 0.6, 0.9, 0.04],
                    [0.16, 0.16, 0.06],
                    [0.0; 3],
                    false,
                );
            }
            part(
                scene,
                g,
                &shapes.cube,
                standard(0x2b2440, 0.6),
                [0.0, 0.2, -len / 2.0],
                [1.95, 0.4, len],
                [0.0; 3],
                false,
            );
            g
        });
        for pool in [&self.coins, &self.barriers, &self.bars, &self.trains] {
            pool.hide(scene);
        }

        // The hero.
        self.hero_holder = group(scene, None);
        self.rig = build_hero(scene, shapes, self.hero_holder, &HEROES[self.hero_index]);
    }

    /// Places everything for the state of `game`, at `t` seconds.
    pub fn update(&mut self, game: &Game, t: f32, dt: f32) {
        let scene = &mut self.scene;
        let dist = game.distance;
        let total = SPAN + BEHIND;
        // The track flows towards the camera.
        let wrap = |slot: f32| -((slot - dist).rem_euclid(total) - BEHIND);
        for (i, tile) in self.tiles.iter().enumerate() {
            let z = wrap(i as f32 * 4.0);
            scene[*tile].position.set(0.0, -0.05, z);
        }
        for (i, dash) in self.dashes.iter().enumerate() {
            let z = wrap((i / 2) as f32 * 4.0);
            scene[*dash].position.z = z;
        }
        for (id, x, slot) in &self.props {
            let z = wrap(*slot);
            // Grows from the horizon instead of popping in.
            let grow = ((-z - (SPAN - 14.0)) / 14.0).clamp(0.0, 1.0);
            let k = 1.0 - grow * grow;
            let o = &mut scene[*id];
            o.position.set(*x, 0.0, z);
            o.scale.set(k, k, k);
            o.visible = k > 0.02;
        }
        for (id, speed) in &self.clouds {
            let o = &mut scene[*id];
            o.position.x += speed * dt;
            if o.position.x > 40.0 {
                o.position.x = -40.0;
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
            if thing.taken || thing.z > SPAN - 6.0 {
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
                        .map(|id| (*id, if over { 2.2 } else { 0.9 }))
                }
                Kind::Barrier => {
                    b += 1;
                    self.barriers.items.get(b - 1).map(|id| (*id, 0.0))
                }
                Kind::Bar => {
                    r += 1;
                    self.bars.items.get(r - 1).map(|id| (*id, 0.0))
                }
                Kind::Train => {
                    tr += 1;
                    self.trains.items.get(tr - 1).map(|id| (*id, 0.0))
                }
            };
            if let Some((id, y)) = slot {
                let o = &mut scene[id];
                o.visible = true;
                o.position.set(
                    x,
                    y + if thing.kind == Kind::Coin {
                        (t * 4.0 + z).sin() * 0.12
                    } else {
                        0.0
                    },
                    z,
                );
                o.scale.set(k, k, k);
                if thing.kind == Kind::Coin {
                    o.rotation.y = t * 4.0 + z * 0.3;
                }
            }
        }

        // The hero.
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
            o.position.set(hx, 0.0, 0.0);
            o.rotation.y = PI - (game.lane as f32 - game.x) * 0.5;
        }
        animate(scene, &self.rig, anim, t);

        // The camera.
        self.shake = (self.shake - dt).max(0.0);
        let jitter = self.shake * 0.6;
        let cam = &mut self.camera;
        match self.view {
            View::Chase => {
                cam.position.set(
                    hx * 0.55 + (t * 60.0).sin() * jitter,
                    3.6 + game.y * 0.25,
                    7.4,
                );
                cam.look_at([hx * 0.3, 1.1, -10.0]);
            }
            View::Showcase => {
                // Behind the hero, swinging gently from one side to the other.
                let a = (t * 0.22).sin() * 0.42;
                let d = 9.6;
                cam.position.set(
                    hx * 0.5 + a.sin() * d,
                    4.5 + (t * 0.35).sin() * 0.35,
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
