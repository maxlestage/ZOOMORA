//! The detailed 3D scenery of the eight worlds: the railway track, the buildings, trees,
//! candy, mushrooms, palms, planets, haunted houses, coral, and the trains.
//!
//! Every object is made of many small parts merged into one mesh per material (a
//! [`Kit`]): a building with sixty windows is still only a handful of draws.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use paquets::scene::*;

use super::world3d::Shapes;

/// A small deterministic hash in `[0, 1)`.
pub fn rnd(seed: u32) -> f32 {
    let mut x = seed.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x % 10_000) as f32 / 10_000.0
}

// ----- Merging parts ----------------------------------------------------------------------

#[derive(Default)]
struct Merge {
    pos: Vec<f32>,
    nor: Vec<f32>,
    uv: Vec<f32>,
    idx: Vec<u32>,
}

impl Merge {
    fn add(&mut self, g: &Geometry, p: [f32; 3], s: [f32; 3], r: [f32; 3]) {
        let q = Quaternion::from_euler(Euler::new(r[0], r[1], r[2]));
        let base = (self.pos.len() / 3) as u32;
        for v in g.positions.as_chunks::<3>().0 {
            let local = Vector3::new(v[0] * s[0], v[1] * s[1], v[2] * s[2]).apply_quaternion(q);
            self.pos
                .extend([local.x + p[0], local.y + p[1], local.z + p[2]]);
        }
        let first = base as usize * 3;
        for (i, n) in g.normals.as_chunks::<3>().0.iter().enumerate() {
            let inv = |a: f32, k: f32| if k.abs() < 1e-6 { a } else { a / k };
            let n = Vector3::new(inv(n[0], s[0]), inv(n[1], s[1]), inv(n[2], s[2]))
                .normalize()
                .apply_quaternion(q);
            self.nor.extend([n.x, n.y, n.z]);
            // World-space texture coordinates, from the face's main direction: one tile
            // every two metres on every surface.
            let at = first + i * 3;
            let (x, y, z) = (self.pos[at], self.pos[at + 1], self.pos[at + 2]);
            let (ax, ay, az) = (n.x.abs(), n.y.abs(), n.z.abs());
            let (u, v) = if ay >= ax && ay >= az {
                (x, z)
            } else if ax >= az {
                (z, y)
            } else {
                (x, y)
            };
            self.uv.extend([u * 0.5, v * 0.5]);
        }
        self.idx.extend(g.indices.iter().map(|i| i + base));
    }
}

/// Parts gathered by material, then added to the scene as one mesh per material.
pub struct Kit<'a> {
    pub shapes: &'a Shapes,
    parts: Vec<(MeshStandardMaterial, Merge, bool)>,
}

/// A material from its color and finish.
pub fn mat(color: u32, roughness: f32) -> MeshStandardMaterial {
    MeshStandardMaterial::new()
        .color(color)
        .roughness(roughness)
}

/// A material with one of the shared textures, tinted by `color`.
pub fn textured(color: u32, roughness: f32, texture: &Texture) -> MeshStandardMaterial {
    MeshStandardMaterial::new()
        .color(color)
        .roughness(roughness)
        .map(texture.clone())
}

pub fn metal(color: u32, roughness: f32) -> MeshStandardMaterial {
    MeshStandardMaterial::new()
        .color(color)
        .roughness(roughness)
        .metalness(0.85)
}

pub fn lamp(color: u32) -> MeshStandardMaterial {
    MeshStandardMaterial::new()
        .color(color)
        .emissive(color)
        .roughness(0.4)
}

#[derive(Clone, Copy)]
pub enum Sh {
    Cube,
    Sphere,
    Low,
    Cone,
    Cyl,
    Torus,
}

impl<'a> Kit<'a> {
    pub fn new(shapes: &'a Shapes) -> Kit<'a> {
        Kit {
            shapes,
            parts: Vec::new(),
        }
    }

    fn geometry(&self, sh: Sh) -> Geometry {
        match sh {
            Sh::Cube => self.shapes.cube.clone(),
            Sh::Sphere => self.shapes.sphere.clone(),
            Sh::Low => self.shapes.sphere_lo.clone(),
            Sh::Cone => self.shapes.cone.clone(),
            Sh::Cyl => self.shapes.cylinder.clone(),
            Sh::Torus => self.shapes.torus.clone(),
        }
    }

    /// Adds a part (`shadow`: it casts a shadow).
    #[allow(clippy::too_many_arguments)]
    pub fn add(
        &mut self,
        m: &MeshStandardMaterial,
        sh: Sh,
        p: [f32; 3],
        s: [f32; 3],
        r: [f32; 3],
        shadow: bool,
    ) {
        let g = self.geometry(sh);
        if let Some(entry) = self
            .parts
            .iter_mut()
            .find(|(mm, _, sd)| mm == m && *sd == shadow)
        {
            entry.1.add(&g, p, s, r);
            return;
        }
        let mut merge = Merge::default();
        merge.add(&g, p, s, r);
        self.parts.push((m.clone(), merge, shadow));
    }

    /// A box.
    pub fn bx(&mut self, m: &MeshStandardMaterial, p: [f32; 3], s: [f32; 3]) {
        self.add(m, Sh::Cube, p, s, [0.0; 3], true);
    }

    /// A box that casts no shadow (small details).
    pub fn bd(&mut self, m: &MeshStandardMaterial, p: [f32; 3], s: [f32; 3]) {
        self.add(m, Sh::Cube, p, s, [0.0; 3], false);
    }

    /// Adds the gathered parts under `parent` (a new group when `None`), returns it.
    pub fn finish(self, scene: &mut Scene, parent: Option<ObjectId>) -> ObjectId {
        let g = match parent {
            Some(p) => scene.add_to(p, Group::new()),
            None => scene.add(Group::new()),
        };
        for (m, merge, shadow) in self.parts {
            let geometry = BufferGeometry::new(merge.pos, merge.nor, merge.uv, merge.idx);
            let id = scene.add_to(g, Mesh::new(geometry, m));
            scene[id].cast_shadow = shadow;
            scene[id].receive_shadow = true;
        }
        g
    }
}

// ----- Themes -----------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq)]
pub enum Prop {
    Buildings,
    Candy,
    Forest,
    Snow,
    Palms,
    Space,
    Spooky,
    Coral,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Fx {
    Confetti,
    Fall,
    Float,
    Rise,
    Twinkle,
}

pub struct Theme {
    pub ground: u32,
    pub ground2: u32,
    pub ballast: u32,
    pub sleeper: u32,
    pub curb: u32,
    pub palette: [u32; 4],
    pub train: (u32, u32),
    pub sun: u32,
    pub prop: Prop,
    pub fx: (Fx, u32),
    pub light: f32,
    pub key: u32,
    pub lamp: u32,
    pub hills: u32,
}

/// One theme per world, in the order of `content::WORLDS`.
pub const THEMES: [Theme; 8] = [
    Theme {
        ground: 0x8fd99a,
        ground2: 0xc9c2d9,
        ballast: 0x6e6680,
        sleeper: 0x7a5236,
        curb: 0xe8e2f2,
        palette: [0xff8fc0, 0x8f82ff, 0x6ec3ff, 0xffc94d],
        train: (0xff4f93, 0xffffff),
        sun: 0xffe27a,
        prop: Prop::Buildings,
        fx: (Fx::Confetti, 0xffd23f),
        light: 3.0,
        key: 0xffe6c4,
        lamp: 0xfff1b0,
        hills: 0x9d8fe0,
    },
    Theme {
        ground: 0xffc2e2,
        ground2: 0xfff0d6,
        ballast: 0xa8674a,
        sleeper: 0xfff4e6,
        curb: 0xffffff,
        palette: [0xff5fa2, 0x6ec3ff, 0x4fd8b0, 0xffd23f],
        train: (0x6ec3ff, 0xffffff),
        sun: 0xffffff,
        prop: Prop::Candy,
        fx: (Fx::Fall, 0xff8fc0),
        light: 2.9,
        key: 0xfff0f6,
        lamp: 0xff8fc0,
        hills: 0xff9fd0,
    },
    Theme {
        ground: 0x2f8a5e,
        ground2: 0x23704b,
        ballast: 0x4a3b2a,
        sleeper: 0x6b4a2b,
        curb: 0x5c7f5a,
        palette: [0xe63946, 0xff8a3d, 0xc9a7ff, 0x4fd8b0],
        train: (0xffc94d, 0x2b2440),
        sun: 0xc9f7ff,
        prop: Prop::Forest,
        fx: (Fx::Float, 0xd4ff7a),
        light: 1.7,
        key: 0xc9d8ff,
        lamp: 0xb8ffda,
        hills: 0x1f5a45,
    },
    Theme {
        ground: 0xf4faff,
        ground2: 0xe1eefa,
        ballast: 0x93a9c2,
        sleeper: 0x6b4a2b,
        curb: 0xffffff,
        palette: [0x2f8f6b, 0x3aa37a, 0xcfe6ff, 0xffffff],
        train: (0xe63946, 0xffffff),
        sun: 0xffffff,
        prop: Prop::Snow,
        fx: (Fx::Fall, 0xffffff),
        light: 2.6,
        key: 0xfff6ea,
        lamp: 0xffe3a8,
        hills: 0xd7e9fb,
    },
    Theme {
        ground: 0xffe2a0,
        ground2: 0xf5d18a,
        ballast: 0xcfa46a,
        sleeper: 0x8b5a2b,
        curb: 0xfff3d6,
        palette: [0x2fbf71, 0x8b5a2b, 0xff8a3d, 0x29c2ff],
        train: (0xff8a3d, 0xffffff),
        sun: 0xffd23f,
        prop: Prop::Palms,
        fx: (Fx::Rise, 0xffffff),
        light: 3.1,
        key: 0xfff0d0,
        lamp: 0xffd23f,
        hills: 0x3fd0b5,
    },
    Theme {
        ground: 0x2a1a5e,
        ground2: 0x221449,
        ballast: 0x3b2a8c,
        sleeper: 0x6ef0ff,
        curb: 0x8f82ff,
        palette: [0xff8fc0, 0x6ec3ff, 0xffd23f, 0x4fd8b0],
        train: (0x8f82ff, 0x6ef0ff),
        sun: 0xff8fc0,
        prop: Prop::Space,
        fx: (Fx::Twinkle, 0xffffff),
        light: 1.6,
        key: 0xd8d0ff,
        lamp: 0x6ef0ff,
        hills: 0x3b2a8c,
    },
    Theme {
        ground: 0x2e2045,
        ground2: 0x261a3a,
        ballast: 0x3d2b55,
        sleeper: 0x4a3326,
        curb: 0x5e4a7a,
        palette: [0xff8a3d, 0x4a3b6b, 0x7c6a9e, 0x9be15d],
        train: (0x7c6a9e, 0xff8a3d),
        sun: 0xfff4c2,
        prop: Prop::Spooky,
        fx: (Fx::Float, 0xff8a3d),
        light: 1.4,
        key: 0xb8a8ff,
        lamp: 0xff9a3d,
        hills: 0x2d1b4f,
    },
    Theme {
        ground: 0xf2d38e,
        ground2: 0xe6c47b,
        ballast: 0x2a7fb5,
        sleeper: 0xf7e7c0,
        curb: 0x7fd6e6,
        palette: [0xff7aa2, 0xffa64d, 0xc9a7ff, 0x4fd8b0],
        train: (0xffd23f, 0x2a7fb5),
        sun: 0xbff3ff,
        prop: Prop::Coral,
        fx: (Fx::Rise, 0xffffff),
        light: 2.0,
        key: 0xbff3ff,
        lamp: 0x9ff0ff,
        hills: 0x1f6fa0,
    },
];

// ----- The track -------------------------------------------------------------------------

/// Length of a piece of track.
pub const CHUNK: f32 = 16.0;

/// A piece of railway with three tracks: ballast, sleepers, rails, the walls on the
/// sides, fences, lamps and the edge of the ground. It runs from `z = 0` to `-CHUNK`.
pub fn track_chunk(
    scene: &mut Scene,
    shapes: &Shapes,
    theme: &Theme,
    lane: f32,
    seed: u32,
) -> ObjectId {
    let mut k = Kit::new(shapes);
    let tex = &shapes.tex;
    let ballast = textured(theme.ballast, 0.95, &tex.gravel);
    let ballast2 = textured(dim(theme.ballast, 0.82), 0.95, &tex.gravel);
    let sleeper = textured(theme.sleeper, 0.8, &tex.wood);
    let rail = metal(0xd9dde6, 0.3);
    let rail_base = metal(0x6c6f78, 0.5);
    let curb = textured(theme.curb, 0.7, &tex.concrete);
    let curb2 = textured(dim(theme.curb, 0.85), 0.7, &tex.concrete);
    let side = textured(theme.ground2, 0.9, &tex.paving);
    let dark = mat(0x2b2440, 0.6);
    let glow = lamp(theme.lamp);
    let half = -CHUNK / 2.0;
    for l in [-1.0_f32, 0.0, 1.0] {
        let x = l * lane;
        // The bed of gravel, with a darker strip in the middle.
        k.add(
            &ballast,
            Sh::Cube,
            [x, 0.05, half],
            [lane * 0.96, 0.12, CHUNK],
            [0.0; 3],
            false,
        );
        k.add(
            &ballast2,
            Sh::Cube,
            [x, 0.11, half],
            [lane * 0.55, 0.02, CHUNK],
            [0.0; 3],
            false,
        );
        // Sleepers.
        let mut z = -0.45;
        while z > -CHUNK {
            k.add(
                &sleeper,
                Sh::Cube,
                [x, 0.16, z],
                [1.7, 0.09, 0.3],
                [0.0; 3],
                false,
            );
            z -= 0.9;
        }
        // Two rails on their base plates.
        for r in [-0.55, 0.55] {
            k.add(
                &rail_base,
                Sh::Cube,
                [x + r, 0.22, half],
                [0.16, 0.04, CHUNK],
                [0.0; 3],
                false,
            );
            k.add(
                &rail,
                Sh::Cube,
                [x + r, 0.27, half],
                [0.08, 0.08, CHUNK],
                [0.0; 3],
                false,
            );
        }
    }
    // Low separators between the tracks, with reflectors.
    for l in [-0.5_f32, 0.5] {
        k.add(
            &curb2,
            Sh::Cube,
            [l * lane, 0.1, half],
            [0.16, 0.2, CHUNK],
            [0.0; 3],
            false,
        );
        let mut z = -1.0;
        while z > -CHUNK {
            k.add(
                &glow,
                Sh::Cube,
                [l * lane, 0.22, z],
                [0.08, 0.05, 0.25],
                [0.0; 3],
                false,
            );
            z -= 4.0;
        }
    }
    // The walls along the track, the side paths, fences and lamps.
    for s in [-1.0_f32, 1.0] {
        let wall = s * (lane * 1.5 + 0.25);
        k.add(
            &curb,
            Sh::Cube,
            [wall, 0.35, half],
            [0.5, 0.7, CHUNK],
            [0.0; 3],
            true,
        );
        k.add(
            &curb2,
            Sh::Cube,
            [wall, 0.72, half],
            [0.62, 0.06, CHUNK],
            [0.0; 3],
            false,
        );
        k.add(
            &side,
            Sh::Cube,
            [s * (lane * 1.5 + 2.0), 0.02, half],
            [3.0, 0.06, CHUNK],
            [0.0; 3],
            false,
        );
        // Fence: posts and two rails.
        let fence_x = s * (lane * 1.5 + 3.4);
        let mut z = 0.0;
        while z > -CHUNK {
            k.add(
                &dark,
                Sh::Cube,
                [fence_x, 0.5, z - 0.5],
                [0.07, 1.0, 0.07],
                [0.0; 3],
                false,
            );
            z -= 2.0;
        }
        for y in [0.45, 0.85] {
            k.add(
                &dark,
                Sh::Cube,
                [fence_x, y, half],
                [0.04, 0.05, CHUNK],
                [0.0; 3],
                false,
            );
        }
        // A lamp post every 8 m.
        for (i, z) in [-4.0_f32, -12.0].into_iter().enumerate() {
            let px = s * (lane * 1.5 + 0.8);
            k.add(
                &dark,
                Sh::Cyl,
                [px, 2.1, z],
                [0.07, 4.2, 0.07],
                [0.0; 3],
                true,
            );
            k.add(
                &dark,
                Sh::Cyl,
                [px - s * 0.45, 4.15, z],
                [0.05, 0.9, 0.05],
                [0.0, 0.0, FRAC_PI_2],
                false,
            );
            k.add(
                &dark,
                Sh::Cube,
                [px - s * 0.9, 4.05, z],
                [0.38, 0.12, 0.26],
                [0.0; 3],
                false,
            );
            k.add(
                &glow,
                Sh::Cube,
                [px - s * 0.9, 3.97, z],
                [0.3, 0.05, 0.2],
                [0.0; 3],
                false,
            );
            if rnd(seed * 3 + i as u32) > 0.5 {
                // A little sign on the post.
                k.add(
                    &lamp(theme.palette[(seed as usize + i) % 4]),
                    Sh::Cube,
                    [px, 2.4, z + 0.05],
                    [0.04, 0.5, 0.7],
                    [0.0; 3],
                    false,
                );
            }
        }
        // Murals on the inner face of the wall, cables on top.
        let face = s * (lane * 1.5 + 0.25 - 0.26);
        for m in 0..3u32 {
            let r = rnd(seed * 41 + m * 7 + if s > 0.0 { 3 } else { 0 });
            if r < 0.35 {
                continue;
            }
            let z = -2.5 - m as f32 * 5.0 - r;
            let c1 = theme.palette[((r * 9.0) as usize) % 4];
            let c2 = theme.palette[((r * 13.0) as usize + 1) % 4];
            let paint = MeshStandardMaterial::new()
                .color(c1)
                .emissive(dim(c1, 0.25))
                .roughness(0.6);
            k.add(
                &paint,
                Sh::Cube,
                [face, 0.38, z],
                [0.02, 0.5, 2.2],
                [0.0; 3],
                false,
            );
            k.add(
                &mat(c2, 0.5),
                Sh::Low,
                [face - s * 0.01, 0.42, z - 0.4],
                [0.02, 0.18, 0.4],
                [0.0; 3],
                false,
            );
            k.add(
                &mat(0xffffff, 0.5),
                Sh::Low,
                [face - s * 0.015, 0.36, z + 0.5],
                [0.02, 0.12, 0.3],
                [0.0; 3],
                false,
            );
        }
        k.add(
            &mat(0x3a3450, 0.6),
            Sh::Cube,
            [s * (lane * 1.5 + 0.42), 0.8, half],
            [0.12, 0.08, CHUNK],
            [0.0; 3],
            false,
        );
        k.add(
            &mat(0xff8a3d, 0.6),
            Sh::Cyl,
            [s * (lane * 1.5 + 0.12), 0.79, half],
            [0.04, CHUNK, 0.04],
            [FRAC_PI_2, 0.0, 0.0],
            false,
        );
        // A signal with red and green lights.
        let sx = s * (lane * 1.5 + 0.25);
        k.add(
            &dark,
            Sh::Cyl,
            [sx, 1.4, -14.0],
            [0.05, 1.4, 0.05],
            [0.0; 3],
            false,
        );
        k.add(
            &dark,
            Sh::Cube,
            [sx, 2.2, -14.0],
            [0.22, 0.6, 0.18],
            [0.0; 3],
            false,
        );
        k.add(
            &lamp(0xff3d5a),
            Sh::Low,
            [sx, 2.38, -13.9],
            [0.06; 3],
            [0.0; 3],
            false,
        );
        k.add(
            &lamp(0x4fe08a),
            Sh::Low,
            [sx, 2.08, -13.9],
            [0.06; 3],
            [0.0; 3],
            false,
        );
        // Bushes and flowers on the path.
        for i in 0..4 {
            let r = rnd(seed * 17 + i + if s > 0.0 { 50 } else { 0 });
            let bz = -2.0 - i as f32 * 4.0 - r;
            let bx = s * (lane * 1.5 + 2.4 + r * 0.8);
            let leaf = mat(dim(theme.ground, 0.8), 0.9);
            k.add(
                &leaf,
                Sh::Low,
                [bx, 0.35, bz],
                [0.55, 0.42, 0.55],
                [0.0; 3],
                true,
            );
            k.add(
                &leaf,
                Sh::Low,
                [bx + 0.35, 0.28, bz + 0.2],
                [0.38, 0.3, 0.38],
                [0.0; 3],
                true,
            );
            k.add(
                &lamp(theme.palette[i as usize % 4]),
                Sh::Low,
                [bx, 0.72, bz + 0.1],
                [0.09; 3],
                [0.0; 3],
                false,
            );
        }
    }
    // The overhead line: a portal over the three tracks, wires along each one.
    let steel = metal(0x8a8f9c, 0.4);
    let wire = metal(0x3a3450, 0.5);
    let edge = lane * 1.5 + 0.25;
    for x in [-edge, edge] {
        k.add(
            &steel,
            Sh::Cube,
            [x, 3.0, -8.0],
            [0.18, 6.0, 0.18],
            [0.0; 3],
            true,
        );
        k.add(
            &steel,
            Sh::Cube,
            [x, 0.9, -8.0],
            [0.34, 0.2, 0.34],
            [0.0; 3],
            false,
        );
    }
    k.add(
        &steel,
        Sh::Cube,
        [0.0, 5.9, -8.0],
        [edge * 2.0 + 0.3, 0.18, 0.18],
        [0.0; 3],
        true,
    );
    k.add(
        &steel,
        Sh::Cube,
        [0.0, 5.6, -8.0],
        [edge * 2.0, 0.06, 0.06],
        [0.0; 3],
        false,
    );
    for l in [-1.0_f32, 0.0, 1.0] {
        let x = l * lane;
        k.add(
            &wire,
            Sh::Cube,
            [x, 5.35, -8.0],
            [0.04, 0.5, 0.04],
            [0.0; 3],
            false,
        );
        k.add(
            &wire,
            Sh::Cube,
            [x, 5.1, half],
            [0.03, 0.03, CHUNK],
            [0.0; 3],
            false,
        );
        k.add(
            &wire,
            Sh::Cube,
            [x, 5.55, half],
            [0.02, 0.02, CHUNK],
            [0.0; 3],
            false,
        );
        for z in [-3.0, -13.0] {
            k.add(
                &wire,
                Sh::Cube,
                [x, 5.33, z],
                [0.02, 0.45, 0.02],
                [0.0; 3],
                false,
            );
        }
    }
    k.finish(scene, None)
}

pub fn dim(color: u32, k: f32) -> u32 {
    let c = |shift: u32| ((((color >> shift) & 0xff) as f32 * k).min(255.0) as u32) << shift;
    c(16) | c(8) | c(0)
}

// ----- Scenery ---------------------------------------------------------------------------

/// One piece of scenery for `theme`, standing at the origin, its front towards `+x`
/// (the track is on the right when `side` is -1, on the left when it is 1).
pub fn prop(scene: &mut Scene, shapes: &Shapes, theme: &Theme, seed: u32, side: f32) -> ObjectId {
    let mut k = Kit::new(shapes);
    let r = |n: u32| rnd(seed * 31 + n);
    let pick = |n: u32| theme.palette[(r(n) * 4.0) as usize % 4];
    // Which way the facade looks: towards the track.
    let f = -side;
    match theme.prop {
        Prop::Buildings => building(&mut k, theme, seed, f),
        Prop::Candy => {
            if r(1) > 0.45 {
                gingerbread(&mut k, seed, f);
            } else {
                lollipops(&mut k, seed);
            }
        }
        Prop::Forest => {
            if r(1) > 0.5 {
                big_tree(&mut k, seed);
            } else {
                mushrooms(&mut k, theme, seed);
            }
        }
        Prop::Snow => {
            if r(1) > 0.6 {
                cabin(&mut k, seed, f);
            } else {
                pines(&mut k, theme, seed);
            }
        }
        Prop::Palms => {
            if r(1) > 0.7 {
                hut(&mut k, seed, f);
            } else {
                palms(&mut k, seed);
            }
        }
        Prop::Space => station(&mut k, theme, seed),
        Prop::Spooky => {
            if r(1) > 0.55 {
                haunted(&mut k, seed, f);
            } else {
                graveyard(&mut k, seed);
            }
        }
        Prop::Coral => reef(&mut k, theme, seed),
    }
    extras(&mut k, theme, seed, f);
    let _ = pick;
    k.finish(scene, None)
}

fn building(k: &mut Kit, theme: &Theme, seed: u32, f: f32) {
    let r = |n: u32| rnd(seed * 31 + n);
    let (w, d) = (3.2 + r(2) * 1.6, 3.4 + r(3) * 1.6);
    let floors = 3 + (r(4) * 6.0) as usize;
    let fh = 1.25;
    let h = 1.6 + floors as f32 * fh;
    let wall_c = theme.palette[(r(5) * 4.0) as usize % 4];
    let wall = textured(wall_c, 0.75, &k.shapes.tex.bricks);
    let trim = mat(0xfff8f0, 0.6);
    let frame = mat(dim(wall_c, 0.62), 0.6);
    let lit = lamp(0xffe7a3);
    let warm = lamp(0xffc98a);
    let glass = MeshStandardMaterial::new()
        .color(0x2c3e6b)
        .roughness(0.15)
        .metalness(0.6);
    let roof = textured(0x8a8699, 0.85, &k.shapes.tex.concrete);
    // Body, plinth, cornice.
    k.bx(&wall, [0.0, h / 2.0, 0.0], [w, h, d]);
    k.bx(
        &textured(dim(wall_c, 0.7), 0.8, &k.shapes.tex.concrete),
        [0.0, 0.8, 0.0],
        [w + 0.08, 1.6, d + 0.08],
    );
    k.bd(&trim, [0.0, h + 0.08, 0.0], [w + 0.3, 0.16, d + 0.3]);
    k.bd(&trim, [0.0, 1.62, 0.0], [w + 0.14, 0.1, d + 0.14]);
    // The shop on the ground floor: window, door, awning, sign.
    let fx = f * (w / 2.0 + 0.02);
    k.bd(&glass, [fx, 0.8, -0.4], [0.04, 1.0, d * 0.5]);
    k.bd(&warm, [fx - f * 0.01, 0.8, -0.4], [0.03, 0.9, d * 0.46]);
    k.bd(&frame, [fx, 0.65, d * 0.3], [0.05, 1.3, 0.7]);
    let stripes = [theme.palette[(r(6) * 4.0) as usize % 4], 0xffffff];
    for i in 0..6 {
        let z = -d / 2.0 + 0.3 + i as f32 * (d - 0.6) / 5.0;
        k.add(
            &mat(stripes[i % 2], 0.7),
            Sh::Cube,
            [fx + f * 0.35, 1.45, z],
            [0.75, 0.06, (d - 0.6) / 5.0],
            [0.0, 0.0, f * 0.35],
            true,
        );
    }
    k.bd(
        &lamp(theme.palette[(r(7) * 4.0) as usize % 4]),
        [fx + f * 0.05, 1.82, -0.4],
        [0.06, 0.24, d * 0.45],
    );
    // Windows on the facade and on the front, lit or not, with sills.
    let cols_side = ((d - 0.8) / 0.95) as usize;
    let cols_front = ((w - 0.8) / 0.95) as usize;
    for fl in 0..floors {
        let y = 2.3 + fl as f32 * fh;
        for c in 0..cols_side {
            let z = -d / 2.0 + 0.6 + c as f32 * (d - 1.2) / (cols_side.max(2) - 1) as f32;
            let on = r(100 + (fl * 17 + c) as u32) > 0.45;
            k.bd(&frame, [fx, y, z], [0.04, 0.72, 0.6]);
            k.bd(
                if on { &lit } else { &glass },
                [fx + f * 0.01, y, z],
                [0.04, 0.6, 0.48],
            );
            k.bd(&trim, [fx + f * 0.06, y - 0.4, z], [0.12, 0.06, 0.66]);
        }
        for c in 0..cols_front {
            let x = -w / 2.0 + 0.6 + c as f32 * (w - 1.2) / (cols_front.max(2) - 1) as f32;
            let on = r(300 + (fl * 13 + c) as u32) > 0.5;
            k.bd(&frame, [x, y, d / 2.0 + 0.02], [0.6, 0.72, 0.04]);
            k.bd(
                if on { &lit } else { &glass },
                [x, y, d / 2.0 + 0.03],
                [0.48, 0.6, 0.04],
            );
        }
        // A balcony now and then.
        if fl % 2 == 1 && r(500 + fl as u32) > 0.4 {
            let z = -d / 2.0 + 0.6 + (r(600 + fl as u32) * (d - 1.2));
            k.bd(&trim, [fx + f * 0.3, y - 0.42, z], [0.6, 0.08, 1.1]);
            k.bd(
                &mat(0x2b2440, 0.5),
                [fx + f * 0.58, y - 0.2, z],
                [0.04, 0.4, 1.1],
            );
            k.add(
                &mat(0x4fbf6a, 0.9),
                Sh::Low,
                [fx + f * 0.35, y - 0.25, z + 0.35],
                [0.2; 3],
                [0.0; 3],
                false,
            );
        }
    }
    // A fire escape on the front: landings, stairs, railings.
    if r(20) > 0.35 {
        let fe = mat(0x2b2440, 0.5);
        let x0 = (r(21) - 0.5) * (w - 1.6);
        for fl in 0..floors {
            let y = 1.9 + fl as f32 * fh;
            k.bd(&fe, [x0, y, d / 2.0 + 0.45], [1.2, 0.05, 0.8]);
            k.bd(&fe, [x0, y + 0.45, d / 2.0 + 0.84], [1.2, 0.04, 0.03]);
            for dx in [-0.6, 0.6] {
                k.bd(&fe, [x0 + dx, y + 0.22, d / 2.0 + 0.84], [0.03, 0.45, 0.03]);
            }
            if fl + 1 < floors {
                k.add(
                    &fe,
                    Sh::Cube,
                    [x0, y + fh / 2.0, d / 2.0 + 0.45],
                    [0.08, 0.04, fh * 1.25],
                    [-0.85, 0.0, 0.0],
                    false,
                );
            }
        }
    }
    // A neon sign on the corner.
    if r(22) > 0.4 {
        let neon = lamp(theme.palette[(r(23) * 4.0) as usize % 4]);
        let x = f * (w / 2.0 + 0.25);
        k.bd(
            &mat(0x2b2440, 0.5),
            [x, 2.4 + fh, d / 2.0 - 0.3],
            [0.4, fh * 1.6, 0.12],
        );
        for i in 0..4 {
            k.bd(
                &neon,
                [x + f * 0.21, 1.9 + fh + i as f32 * fh * 0.38, d / 2.0 - 0.3],
                [0.03, fh * 0.26, 0.08],
            );
        }
    }
    // A billboard on the roof.
    if r(24) > 0.55 {
        let c = theme.palette[(r(25) * 4.0) as usize % 4];
        let frame = mat(0x3a3450, 0.5);
        for dz in [-0.9, 0.9] {
            k.bd(&frame, [0.0, h + 0.8, dz], [0.08, 1.6, 0.08]);
        }
        k.bx(&frame, [0.0, h + 2.0, 0.0], [0.16, 1.5, 2.8]);
        k.bd(&lamp(c), [f * 0.09, h + 2.0, 0.0], [0.02, 1.3, 2.6]);
        k.bd(&lamp(0xffffff), [f * 0.1, h + 2.1, -0.5], [0.02, 0.5, 0.5]);
        k.bd(&lamp(0x2b2440), [f * 0.1, h + 1.7, 0.4], [0.02, 0.18, 1.2]);
        for dz in [-1.0, 0.0, 1.0] {
            k.bd(&lamp(0xfff1b0), [f * 0.4, h + 2.85, dz], [0.12, 0.06, 0.12]);
        }
    }
    // The street in front: a tree in its planter, a bench, a parked car.
    let sx = f * (w / 2.0 + 1.3);
    k.add(
        &mat(0x8a8699, 0.8),
        Sh::Cyl,
        [sx, 0.25, -d * 0.3],
        [0.35, 0.5, 0.35],
        [0.0; 3],
        true,
    );
    k.add(
        &mat(0x5a3a22, 0.9),
        Sh::Cyl,
        [sx, 1.0, -d * 0.3],
        [0.07, 1.2, 0.07],
        [0.0; 3],
        false,
    );
    k.add(
        &mat(0x3fae6a, 0.85),
        Sh::Sphere,
        [sx, 1.8, -d * 0.3],
        [0.62, 0.55, 0.62],
        [0.0; 3],
        true,
    );
    k.add(
        &mat(0x2f8f5a, 0.85),
        Sh::Sphere,
        [sx + 0.2, 2.05, -d * 0.3 + 0.2],
        [0.38; 3],
        [0.0; 3],
        true,
    );
    k.bd(&mat(0x8b5a2b, 0.7), [sx, 0.42, d * 0.1], [0.4, 0.06, 1.2]);
    k.bd(
        &mat(0x8b5a2b, 0.7),
        [sx - f * 0.18, 0.62, d * 0.1],
        [0.05, 0.35, 1.2],
    );
    if r(26) > 0.3 {
        car(
            k,
            [f * (w / 2.0 + 2.6), 0.0, (r(27) - 0.5) * d],
            theme.palette[(r(28) * 4.0) as usize % 4],
        );
    }
    // The roof: parapet, air conditioners, a water tower or an antenna.
    k.bd(&roof, [0.0, h + 0.2, 0.0], [w * 0.9, 0.08, d * 0.9]);
    for i in 0..2 {
        let x = (r(700 + i) - 0.5) * w * 0.5;
        let z = (r(710 + i) - 0.5) * d * 0.5;
        k.bx(&mat(0xd8d4e0, 0.6), [x, h + 0.5, z], [0.7, 0.5, 0.6]);
        k.add(
            &mat(0x8a8699, 0.5),
            Sh::Cyl,
            [x, h + 0.76, z],
            [0.22, 0.04, 0.22],
            [0.0; 3],
            false,
        );
    }
    if r(9) > 0.5 {
        let (x, z) = ((r(10) - 0.5) * w * 0.3, (r(11) - 0.5) * d * 0.3);
        let wood = mat(0x8b5a2b, 0.8);
        for (dx, dz) in [(-0.35, -0.35), (0.35, -0.35), (-0.35, 0.35), (0.35, 0.35)] {
            k.bd(
                &mat(0x2b2440, 0.6),
                [x + dx, h + 0.7, z + dz],
                [0.06, 1.0, 0.06],
            );
        }
        k.add(
            &wood,
            Sh::Cyl,
            [x, h + 1.6, z],
            [0.6, 0.9, 0.6],
            [0.0; 3],
            true,
        );
        k.add(
            &mat(0x5a3a1e, 0.8),
            Sh::Cone,
            [x, h + 2.3, z],
            [0.68, 0.5, 0.68],
            [0.0; 3],
            true,
        );
    } else {
        k.add(
            &mat(0x2b2440, 0.4),
            Sh::Cyl,
            [0.0, h + 1.2, 0.0],
            [0.03, 2.0, 0.03],
            [0.0; 3],
            false,
        );
        k.add(
            &lamp(0xff4f6a),
            Sh::Low,
            [0.0, h + 2.25, 0.0],
            [0.08; 3],
            [0.0; 3],
            false,
        );
    }
}

/// A little car, along `z`.
pub fn car(k: &mut Kit, at: [f32; 3], color: u32) {
    let [x, y, z] = at;
    let paint = MeshStandardMaterial::new()
        .color(color)
        .roughness(0.25)
        .metalness(0.4);
    let glass = MeshStandardMaterial::new()
        .color(0x1d2a4a)
        .roughness(0.08)
        .metalness(0.7);
    let tyre = mat(0x22202c, 0.8);
    let chrome = metal(0xd9dde6, 0.25);
    k.bx(&paint, [x, y + 0.5, z], [1.5, 0.55, 3.2]);
    k.bx(&paint, [x, y + 0.98, z - 0.15], [1.3, 0.48, 1.7]);
    k.bd(&glass, [x, y + 1.0, z + 0.72], [1.2, 0.4, 0.04]);
    k.bd(&glass, [x, y + 1.0, z - 1.02], [1.2, 0.4, 0.04]);
    for s in [-1.0_f32, 1.0] {
        k.bd(&glass, [x + s * 0.66, y + 1.0, z - 0.15], [0.02, 0.36, 1.5]);
        for dz in [-1.05, 1.05] {
            k.add(
                &tyre,
                Sh::Cyl,
                [x + s * 0.72, y + 0.3, z + dz],
                [0.3, 0.2, 0.3],
                [0.0, 0.0, FRAC_PI_2],
                false,
            );
            k.add(
                &chrome,
                Sh::Cyl,
                [x + s * 0.83, y + 0.3, z + dz],
                [0.14, 0.02, 0.14],
                [0.0, 0.0, FRAC_PI_2],
                false,
            );
        }
        k.bd(
            &lamp(0xfff1b0),
            [x + s * 0.5, y + 0.55, z + 1.61],
            [0.25, 0.12, 0.02],
        );
        k.bd(
            &lamp(0xff3d5a),
            [x + s * 0.55, y + 0.6, z - 1.61],
            [0.2, 0.1, 0.02],
        );
    }
    k.bd(&chrome, [x, y + 0.3, z + 1.62], [1.4, 0.12, 0.06]);
}

/// The little things that make each world feel lived in, at the feet of a prop.
fn extras(k: &mut Kit, theme: &Theme, seed: u32, f: f32) {
    let r = |n: u32| rnd(seed * 53 + n);
    let near = f * 2.6;
    match theme.prop {
        Prop::Buildings => {}
        Prop::Candy => {
            for i in 0..6 {
                let c = theme.palette[i as usize % 4];
                k.add(
                    &MeshStandardMaterial::new().color(c).roughness(0.15),
                    Sh::Sphere,
                    [near + (r(i) - 0.5) * 1.6, 0.18, (r(i + 9) - 0.5) * 3.0],
                    [0.22, 0.2, 0.22],
                    [0.0; 3],
                    true,
                );
            }
            for i in 0..5 {
                let z = -2.0 + i as f32;
                k.add(
                    &mat(if i % 2 == 0 { 0xff4f6a } else { 0xffffff }, 0.3),
                    Sh::Cyl,
                    [near + f * 0.9, 0.35, z],
                    [0.05, 0.7, 0.05],
                    [0.0; 3],
                    false,
                );
            }
            k.add(
                &mat(0xff4f6a, 0.3),
                Sh::Cube,
                [near + f * 0.9, 0.62, 0.0],
                [0.04, 0.06, 4.0],
                [0.0; 3],
                false,
            );
        }
        Prop::Forest => {
            let stone = mat(0x7d8a8e, 0.9);
            k.add(
                &stone,
                Sh::Low,
                [near, 0.25, -1.0],
                [0.6, 0.4, 0.5],
                [0.0, r(1), 0.0],
                true,
            );
            k.add(
                &stone,
                Sh::Low,
                [near + 0.4, 0.18, -0.4],
                [0.35, 0.25, 0.3],
                [0.0; 3],
                true,
            );
            k.add(
                &mat(0x6b4a2b, 0.9),
                Sh::Cyl,
                [near - f * 0.6, 0.25, 1.2],
                [0.25, 2.2, 0.25],
                [FRAC_PI_2, r(2), 0.0],
                true,
            );
            k.add(
                &mat(0x3fae6a, 0.8),
                Sh::Low,
                [near - f * 0.6, 0.48, 1.0],
                [0.3, 0.08, 0.6],
                [0.0; 3],
                false,
            );
            for i in 0..4 {
                k.add(
                    &lamp(0xff8fc0),
                    Sh::Low,
                    [near + (r(i + 3) - 0.5) * 2.0, 0.12, (r(i + 7) - 0.5) * 3.0],
                    [0.07; 3],
                    [0.0; 3],
                    false,
                );
            }
        }
        Prop::Snow => {
            if r(1) > 0.5 {
                let ice = MeshStandardMaterial::new().color(0xf4fbff).roughness(0.3);
                k.add(
                    &ice,
                    Sh::Sphere,
                    [near, 0.0, 0.0],
                    [1.0, 0.85, 1.0],
                    [0.0; 3],
                    true,
                );
                k.add(
                    &ice,
                    Sh::Cyl,
                    [near + f * 0.85, 0.32, 0.0],
                    [0.4, 0.7, 0.4],
                    [0.0, 0.0, FRAC_PI_2],
                    true,
                );
                k.add(
                    &mat(0x2b4a6b, 0.5),
                    Sh::Cyl,
                    [near + f * 1.2, 0.3, 0.0],
                    [0.28, 0.02, 0.28],
                    [0.0, 0.0, FRAC_PI_2],
                    false,
                );
            }
            k.bd(
                &mat(0xe63946, 0.5),
                [near - f * 0.8, 0.2, 1.3],
                [0.6, 0.08, 1.2],
            );
            for dx in [-0.25, 0.25] {
                k.bd(
                    &metal(0xd9dde6, 0.3),
                    [near - f * 0.8 + dx, 0.08, 1.3],
                    [0.04, 0.04, 1.4],
                );
            }
        }
        Prop::Palms => {
            if r(1) > 0.4 {
                let hull = mat(0xffffff, 0.4);
                k.add(
                    &hull,
                    Sh::Cube,
                    [near, 0.3, 0.0],
                    [1.0, 0.4, 2.4],
                    [0.0; 3],
                    true,
                );
                k.add(
                    &mat(0x29c2ff, 0.4),
                    Sh::Cube,
                    [near, 0.12, 0.0],
                    [1.04, 0.12, 2.44],
                    [0.0; 3],
                    false,
                );
                k.add(
                    &mat(0x8b5a2b, 0.8),
                    Sh::Cyl,
                    [near, 1.4, 0.0],
                    [0.04, 2.0, 0.04],
                    [0.0; 3],
                    false,
                );
                k.add(
                    &mat(0xff5fa2, 0.6),
                    Sh::Cone,
                    [near, 1.6, 0.25],
                    [0.04, 1.4, 0.6],
                    [0.0, FRAC_PI_2, 0.0],
                    true,
                );
            }
            k.add(
                &mat(0xff6b3d, 0.5),
                Sh::Sphere,
                [near - f * 0.7, 0.1, 1.4],
                [0.2, 0.1, 0.16],
                [0.0; 3],
                false,
            );
            for dx in [-0.18, 0.18] {
                k.add(
                    &mat(0xff6b3d, 0.5),
                    Sh::Sphere,
                    [near - f * 0.7 + dx, 0.14, 1.55],
                    [0.07; 3],
                    [0.0; 3],
                    false,
                );
            }
        }
        Prop::Space => {
            let rock = mat(0x6b5a8e, 0.9);
            for i in 0..3 {
                let s = 0.3 + r(i) * 0.5;
                k.add(
                    &rock,
                    Sh::Low,
                    [
                        near + (r(i + 4) - 0.5) * 2.0,
                        3.0 + r(i + 8) * 3.0,
                        (r(i + 12) - 0.5) * 4.0,
                    ],
                    [s, s * 0.8, s],
                    [r(i), r(i + 1), 0.0],
                    true,
                );
            }
            if r(20) > 0.5 {
                let y = 5.0 + r(21) * 2.0;
                k.add(
                    &metal(0xcfd6ff, 0.25),
                    Sh::Sphere,
                    [near, y, 0.0],
                    [1.0, 0.25, 1.0],
                    [0.0; 3],
                    true,
                );
                k.add(
                    &MeshStandardMaterial::new()
                        .color(0x6ef0ff)
                        .emissive(0x2a8fb5)
                        .opacity(0.7)
                        .transparent(true),
                    Sh::Sphere,
                    [near, y + 0.2, 0.0],
                    [0.45, 0.35, 0.45],
                    [0.0; 3],
                    false,
                );
                for i in 0..6 {
                    let a = i as f32 / 6.0 * TAU;
                    k.add(
                        &lamp(theme.palette[i as usize % 4]),
                        Sh::Low,
                        [near + a.cos() * 0.85, y - 0.05, a.sin() * 0.85],
                        [0.07; 3],
                        [0.0; 3],
                        false,
                    );
                }
            }
        }
        Prop::Spooky => {
            let ghost = MeshStandardMaterial::new()
                .color(0xf4f0ff)
                .emissive(0x4a3b6b)
                .opacity(0.8)
                .transparent(true);
            let y = 1.6 + r(1);
            k.add(
                &ghost,
                Sh::Sphere,
                [near, y, 0.0],
                [0.45, 0.6, 0.45],
                [0.0; 3],
                false,
            );
            k.add(
                &ghost,
                Sh::Cone,
                [near, y - 0.6, 0.0],
                [0.45, 0.6, 0.45],
                [PI, 0.0, 0.0],
                false,
            );
            for dz in [-0.13, 0.13] {
                k.add(
                    &mat(0x1b1036, 0.4),
                    Sh::Low,
                    [near + f * 0.4, y + 0.1, dz],
                    [0.06, 0.1, 0.06],
                    [0.0; 3],
                    false,
                );
            }
            let post = mat(0x2b1f3f, 0.6);
            k.add(
                &post,
                Sh::Cyl,
                [near - f * 0.8, 0.8, 1.5],
                [0.05, 1.6, 0.05],
                [0.0; 3],
                false,
            );
            k.add(
                &lamp(0xffb04a),
                Sh::Cube,
                [near - f * 0.8, 1.7, 1.5],
                [0.22, 0.3, 0.22],
                [0.0; 3],
                false,
            );
            k.add(
                &post,
                Sh::Cone,
                [near - f * 0.8, 1.95, 1.5],
                [0.2, 0.2, 0.2],
                [0.0; 3],
                false,
            );
        }
        Prop::Coral => {
            let wood = mat(0x8b5a2b, 0.7);
            let gold = metal(0xffc93d, 0.25);
            k.bx(&wood, [near, 0.3, 0.0], [0.9, 0.6, 0.6]);
            k.add(
                &wood,
                Sh::Cyl,
                [near, 0.6, 0.0],
                [0.3, 0.9, 0.3],
                [0.0, 0.0, FRAC_PI_2],
                true,
            );
            k.bd(&gold, [near, 0.45, 0.31], [0.12, 0.18, 0.04]);
            for i in 0..4 {
                k.add(
                    &lamp(0xffd23f),
                    Sh::Low,
                    [near + (r(i) - 0.5) * 0.6, 0.62, (r(i + 4) - 0.5) * 0.3],
                    [0.08; 3],
                    [0.0; 3],
                    false,
                );
            }
            let jelly = MeshStandardMaterial::new()
                .color(0xff9fd0)
                .emissive(0x7a2a5a)
                .opacity(0.75)
                .transparent(true);
            let y = 2.5 + r(9) * 2.0;
            k.add(
                &jelly,
                Sh::Sphere,
                [near - f, y, 1.0],
                [0.4, 0.3, 0.4],
                [0.0; 3],
                false,
            );
            for i in 0..4 {
                let a = i as f32 * 1.57;
                k.add(
                    &jelly,
                    Sh::Cyl,
                    [near - f + a.cos() * 0.2, y - 0.45, 1.0 + a.sin() * 0.2],
                    [0.02, 0.7, 0.02],
                    [0.0; 3],
                    false,
                );
            }
        }
    }
}

fn gingerbread(k: &mut Kit, seed: u32, f: f32) {
    let r = |n: u32| rnd(seed * 31 + n);
    let (w, h, d) = (2.6 + r(2), 2.0 + r(3) * 0.8, 2.6 + r(4));
    let cookie = mat(0xb9733f, 0.85);
    let icing = mat(0xffffff, 0.4);
    let candy = [0xff5fa2, 0x4fd8b0, 0xffd23f, 0x6ec3ff];
    k.bx(&cookie, [0.0, h / 2.0, 0.0], [w, h, d]);
    // A pointed roof made of two slabs, white icing on top.
    for s in [-1.0_f32, 1.0] {
        k.add(
            &textured(0x8a4f2a, 0.8, &k.shapes.tex.tiles),
            Sh::Cube,
            [0.0, h + 0.55, s * d * 0.27],
            [w + 0.3, 0.18, d * 0.62],
            [s * 0.6, 0.0, 0.0],
            true,
        );
        k.add(
            &icing,
            Sh::Cube,
            [0.0, h + 0.62, s * d * 0.27],
            [w + 0.34, 0.08, d * 0.5],
            [s * 0.6, 0.0, 0.0],
            false,
        );
    }
    k.bd(&icing, [0.0, h + 1.02, 0.0], [w + 0.34, 0.14, 0.2]);
    // Door, windows, candy buttons, icing lines.
    let fx = f * (w / 2.0 + 0.02);
    k.bd(&mat(0xff8fc0, 0.5), [fx, 0.6, 0.0], [0.05, 1.2, 0.7]);
    k.add(
        &mat(0xff8fc0, 0.5),
        Sh::Cyl,
        [fx, 1.2, 0.0],
        [0.35, 0.05, 0.35],
        [0.0, 0.0, FRAC_PI_2],
        false,
    );
    for z in [-d * 0.3, d * 0.3] {
        k.bd(&lamp(0xffe7a3), [fx, h * 0.62, z], [0.05, 0.5, 0.5]);
        k.bd(&icing, [fx + f * 0.02, h * 0.62, z], [0.03, 0.06, 0.6]);
        k.bd(&icing, [fx + f * 0.02, h * 0.62, z], [0.03, 0.6, 0.06]);
    }
    for i in 0..10 {
        let z = -d / 2.0 + 0.2 + i as f32 * (d - 0.4) / 9.0;
        k.add(
            &mat(candy[i % 4], 0.3),
            Sh::Low,
            [fx, h - 0.15, z],
            [0.1; 3],
            [0.0; 3],
            false,
        );
        k.add(
            &mat(candy[(i + 2) % 4], 0.3),
            Sh::Low,
            [fx, 0.12, z],
            [0.1; 3],
            [0.0; 3],
            false,
        );
    }
    // Candy canes by the door.
    for z in [-0.6, 0.6] {
        for i in 0..6 {
            k.add(
                &mat(if i % 2 == 0 { 0xff4f6a } else { 0xffffff }, 0.3),
                Sh::Cyl,
                [fx + f * 0.5, 0.1 + i as f32 * 0.2, z],
                [0.07, 0.2, 0.07],
                [0.0; 3],
                false,
            );
        }
        k.add(
            &mat(0xff4f6a, 0.3),
            Sh::Torus,
            [fx + f * 0.5, 1.3, z + 0.12],
            [0.13, 0.13, 0.3],
            [0.0, FRAC_PI_2, 0.0],
            false,
        );
    }
}

fn lollipops(k: &mut Kit, seed: u32) {
    let r = |n: u32| rnd(seed * 31 + n);
    let colors = [0xff5fa2, 0x6ec3ff, 0x4fd8b0, 0xffd23f, 0xc9a7ff];
    for i in 0..3 {
        let (x, z) = ((r(i * 3) - 0.5) * 2.4, (r(i * 3 + 1) - 0.5) * 2.4);
        let h = 2.0 + r(i * 3 + 2) * 2.5;
        let c = colors[(r(i + 40) * 5.0) as usize % 5];
        k.add(
            &mat(0xffffff, 0.4),
            Sh::Cyl,
            [x, h / 2.0, z],
            [0.07, h, 0.07],
            [0.0; 3],
            true,
        );
        k.add(
            &mat(c, 0.25),
            Sh::Cyl,
            [x, h + 0.5, z],
            [0.62, 0.16, 0.62],
            [FRAC_PI_2, 0.0, 0.0],
            true,
        );
        for ring in 0..3 {
            let s = 0.2 + ring as f32 * 0.14;
            k.add(
                &mat(0xffffff, 0.3),
                Sh::Torus,
                [x, h + 0.5, z + 0.07],
                [s, s, 0.25],
                [0.0; 3],
                false,
            );
        }
        k.add(
            &mat(c, 0.6),
            Sh::Torus,
            [x, h - 0.05, z],
            [0.1, 0.1, 0.3],
            [FRAC_PI_2, 0.0, 0.0],
            false,
        );
    }
    // Cupcakes and donuts at their feet.
    for i in 0..3 {
        let (x, z) = ((r(i + 60) - 0.5) * 3.0, (r(i + 70) - 0.5) * 3.0);
        if i % 2 == 0 {
            k.add(
                &mat(0xffd9a6, 0.7),
                Sh::Cyl,
                [x, 0.25, z],
                [0.4, 0.5, 0.4],
                [0.0; 3],
                true,
            );
            k.add(
                &mat(colors[i as usize % 5], 0.45),
                Sh::Sphere,
                [x, 0.58, z],
                [0.46, 0.3, 0.46],
                [0.0; 3],
                true,
            );
            k.add(
                &lamp(0xe63946),
                Sh::Low,
                [x, 0.9, z],
                [0.1; 3],
                [0.0; 3],
                false,
            );
        } else {
            k.add(
                &mat(0xd9965c, 0.7),
                Sh::Torus,
                [x, 0.22, z],
                [0.45, 0.45, 0.55],
                [FRAC_PI_2, 0.0, 0.0],
                true,
            );
            k.add(
                &mat(0xff8fc0, 0.4),
                Sh::Torus,
                [x, 0.3, z],
                [0.45, 0.45, 0.3],
                [FRAC_PI_2, 0.0, 0.0],
                false,
            );
        }
    }
}

fn big_tree(k: &mut Kit, seed: u32) {
    let r = |n: u32| rnd(seed * 31 + n);
    let h = 3.0 + r(2) * 2.0;
    let bark = mat(0x5a3a22, 0.9);
    k.add(
        &bark,
        Sh::Cyl,
        [0.0, h / 2.0, 0.0],
        [0.28, h, 0.28],
        [0.0; 3],
        true,
    );
    for i in 0..3 {
        let a = i as f32 * 2.1 + r(3);
        k.add(
            &bark,
            Sh::Cyl,
            [a.cos() * 0.45, 0.25, a.sin() * 0.45],
            [0.12, 0.7, 0.12],
            [a.sin() * 0.9, 0.0, -a.cos() * 0.9],
            false,
        );
    }
    let leaves = [0x2f8f5a, 0x3fae6a, 0x267a4c];
    for i in 0..7 {
        let a = i as f32 * 0.9 + r(i + 10) * 0.5;
        let rr = if i == 0 { 0.0 } else { 0.9 + r(i + 20) * 0.4 };
        let s = 1.0 + r(i + 30) * 0.5;
        k.add(
            &mat(leaves[i as usize % 3], 0.85),
            Sh::Sphere,
            [a.cos() * rr, h + 0.3 + r(i + 40) * 0.9, a.sin() * rr],
            [s, s * 0.85, s],
            [0.0; 3],
            true,
        );
    }
    for i in 0..8 {
        let a = i as f32 * 0.8;
        k.add(
            &lamp(0xd4ff7a),
            Sh::Low,
            [a.cos() * 1.9, h + (i % 3) as f32 * 0.5, a.sin() * 1.9],
            [0.06; 3],
            [0.0; 3],
            false,
        );
    }
}

fn mushrooms(k: &mut Kit, theme: &Theme, seed: u32) {
    let r = |n: u32| rnd(seed * 31 + n);
    for i in 0..3 {
        let (x, z) = ((r(i * 2) - 0.5) * 2.6, (r(i * 2 + 1) - 0.5) * 2.6);
        let h = 0.6 + r(i + 10) * 2.0;
        let cap = theme.palette[(r(i + 20) * 4.0) as usize % 4];
        let s = 0.6 + h * 0.35;
        k.add(
            &mat(0xfff3e0, 0.7),
            Sh::Cyl,
            [x, h / 2.0, z],
            [0.16 + h * 0.05, h, 0.16 + h * 0.05],
            [0.0; 3],
            true,
        );
        k.add(
            &mat(0xfff3e0, 0.7),
            Sh::Torus,
            [x, h * 0.7, z],
            [0.22, 0.22, 0.4],
            [FRAC_PI_2, 0.0, 0.0],
            false,
        );
        k.add(
            &MeshStandardMaterial::new()
                .color(cap)
                .emissive(dim(cap, 0.45))
                .roughness(0.45),
            Sh::Sphere,
            [x, h, z],
            [s, s * 0.55, s],
            [0.0; 3],
            true,
        );
        k.add(
            &mat(0xfff0f6, 0.6),
            Sh::Cyl,
            [x, h - 0.02, z],
            [s * 0.92, 0.04, s * 0.92],
            [0.0; 3],
            false,
        );
        for j in 0..7 {
            let a = j as f32 * 0.9 + r(i + j + 50) * 0.4;
            let rr = s * (0.35 + (j % 2) as f32 * 0.35);
            k.add(
                &lamp(0xffffff),
                Sh::Low,
                [x + a.cos() * rr, h + s * 0.42 - rr * 0.25, z + a.sin() * rr],
                [0.07 + s * 0.04; 3],
                [0.0; 3],
                false,
            );
        }
    }
    for i in 0..5 {
        let a = i as f32 * 1.3;
        k.add(
            &mat(0x2f8f5a, 0.8),
            Sh::Cone,
            [a.cos() * 1.3, 0.3, a.sin() * 1.3],
            [0.15, 0.6, 0.15],
            [a.sin() * 0.5, 0.0, a.cos() * 0.5],
            false,
        );
    }
}

fn pines(k: &mut Kit, theme: &Theme, seed: u32) {
    let r = |n: u32| rnd(seed * 31 + n);
    for t in 0..3 {
        let (x, z) = ((r(t * 2) - 0.5) * 3.0, (r(t * 2 + 1) - 0.5) * 3.0);
        let h = 2.4 + r(t + 10) * 2.6;
        k.add(
            &mat(0x6b4a2b, 0.9),
            Sh::Cyl,
            [x, 0.4, z],
            [0.18, 0.8, 0.18],
            [0.0; 3],
            true,
        );
        for i in 0..4 {
            let f = i as f32;
            let w = 1.25 - f * 0.25;
            let y = 0.8 + f * h * 0.2;
            k.add(
                &mat(theme.palette[(t as usize + i as usize) % 2], 0.75),
                Sh::Cone,
                [x, y + h * 0.12, z],
                [w, h * 0.32, w],
                [0.0; 3],
                true,
            );
            k.add(
                &mat(0xffffff, 0.6),
                Sh::Cone,
                [x, y + h * 0.2, z],
                [w * 0.62, h * 0.14, w * 0.62],
                [0.0; 3],
                false,
            );
        }
        k.add(
            &lamp(0xffe27a),
            Sh::Low,
            [x, 1.0 + h * 0.95, z],
            [0.12; 3],
            [0.0; 3],
            false,
        );
    }
    // A snowman.
    if r(90) > 0.4 {
        let (x, z) = (1.2, -1.0);
        k.add(
            &mat(0xffffff, 0.7),
            Sh::Sphere,
            [x, 0.45, z],
            [0.5; 3],
            [0.0; 3],
            true,
        );
        k.add(
            &mat(0xffffff, 0.7),
            Sh::Sphere,
            [x, 1.1, z],
            [0.36; 3],
            [0.0; 3],
            true,
        );
        k.add(
            &mat(0xffffff, 0.7),
            Sh::Sphere,
            [x, 1.6, z],
            [0.26; 3],
            [0.0; 3],
            true,
        );
        k.add(
            &mat(0xff8a3d, 0.5),
            Sh::Cone,
            [x + 0.3, 1.62, z],
            [0.05, 0.3, 0.05],
            [0.0, 0.0, -FRAC_PI_2],
            false,
        );
        k.add(
            &mat(0xe63946, 0.6),
            Sh::Torus,
            [x, 1.36, z],
            [0.26, 0.26, 0.4],
            [FRAC_PI_2, 0.0, 0.0],
            false,
        );
        k.add(
            &mat(0x2b2440, 0.4),
            Sh::Cyl,
            [x, 1.95, z],
            [0.2, 0.3, 0.2],
            [0.0; 3],
            true,
        );
    }
    // Ice crystals.
    for i in 0..2 {
        let a = r(i + 80) * TAU;
        k.add(
            &MeshStandardMaterial::new()
                .color(0xbfe8ff)
                .emissive(0x3a7fb5)
                .roughness(0.1)
                .metalness(0.3),
            Sh::Cone,
            [a.cos() * 1.6, 0.5, a.sin() * 1.6],
            [0.25, 1.0, 0.25],
            [0.2, 0.0, 0.2],
            true,
        );
    }
}

fn cabin(k: &mut Kit, seed: u32, f: f32) {
    let r = |n: u32| rnd(seed * 31 + n);
    let (w, h, d) = (2.8 + r(2), 2.0, 3.0 + r(3));
    let wood = textured(0x9b6a3b, 0.85, &k.shapes.tex.wood);
    let dark = mat(0x5a3a1e, 0.85);
    k.bx(&wood, [0.0, h / 2.0, 0.0], [w, h, d]);
    for i in 0..6 {
        k.bd(
            &dark,
            [0.0, 0.2 + i as f32 * 0.33, d / 2.0 + 0.02],
            [w, 0.05, 0.03],
        );
    }
    for s in [-1.0_f32, 1.0] {
        k.add(
            &mat(0xffffff, 0.6),
            Sh::Cube,
            [0.0, h + 0.55, s * d * 0.28],
            [w + 0.5, 0.25, d * 0.66],
            [s * 0.62, 0.0, 0.0],
            true,
        );
    }
    let fx = f * (w / 2.0 + 0.02);
    k.bd(&lamp(0xffc98a), [fx, 1.1, -0.6], [0.05, 0.7, 0.7]);
    k.bd(&dark, [fx, 0.7, 0.7], [0.06, 1.4, 0.8]);
    k.bx(
        &mat(0x7a7a85, 0.8),
        [w * 0.25, h + 1.0, 0.4],
        [0.4, 1.2, 0.4],
    );
    k.add(
        &mat(0xffffff, 0.6),
        Sh::Cube,
        [w * 0.25, h + 1.65, 0.4],
        [0.5, 0.12, 0.5],
        [0.0; 3],
        false,
    );
}

fn palms(k: &mut Kit, seed: u32) {
    let r = |n: u32| rnd(seed * 31 + n);
    for t in 0..2 {
        let (x, z) = ((r(t * 2) - 0.5) * 2.6, (r(t * 2 + 1) - 0.5) * 2.6);
        let h = 3.4 + r(t + 10) * 2.0;
        let lean = (r(t + 20) - 0.5) * 0.6;
        let segments = 8;
        let (mut px, mut py) = (x, 0.0);
        for i in 0..segments {
            let seg = h / segments as f32;
            let bend = lean * (i as f32 / segments as f32);
            px += bend * seg;
            py += seg;
            let c = if i % 2 == 0 { 0x9c6b3c } else { 0x87592f };
            k.add(
                &mat(c, 0.9),
                Sh::Cyl,
                [px, py - seg / 2.0, z],
                [0.18 - i as f32 * 0.01, seg, 0.18 - i as f32 * 0.01],
                [0.0, 0.0, -bend],
                true,
            );
        }
        for i in 0..8 {
            let a = i as f32 / 8.0 * TAU + r(t + 30);
            for j in 0..3 {
                let rr = 0.45 + j as f32 * 0.45;
                k.add(
                    &mat(if i % 2 == 0 { 0x2fbf71 } else { 0x26a35f }, 0.7),
                    Sh::Sphere,
                    [
                        px + a.cos() * rr,
                        py + 0.1 - j as f32 * j as f32 * 0.12,
                        z + a.sin() * rr,
                    ],
                    [0.42, 0.06, 0.2],
                    [0.0, -a, -0.2 - j as f32 * 0.25],
                    true,
                );
            }
        }
        for i in 0..3 {
            let a = i as f32 * 2.1;
            k.add(
                &mat(0x6b4224, 0.6),
                Sh::Sphere,
                [px + a.cos() * 0.2, py - 0.2, z + a.sin() * 0.2],
                [0.16; 3],
                [0.0; 3],
                false,
            );
        }
    }
    // A beach umbrella and a starfish.
    let (x, z) = (r(50) - 0.5, r(51) - 0.5);
    k.add(
        &mat(0xffffff, 0.5),
        Sh::Cyl,
        [x, 0.9, z],
        [0.04, 1.8, 0.04],
        [0.0; 3],
        false,
    );
    for i in 0..8 {
        let c = if i % 2 == 0 { 0xff5fa2 } else { 0xffffff };
        let a = i as f32 / 8.0 * TAU;
        k.add(
            &mat(c, 0.6),
            Sh::Cone,
            [x + a.cos() * 0.35, 1.75, z + a.sin() * 0.35],
            [0.5, 0.3, 0.25],
            [0.0, -a, 0.0],
            true,
        );
    }
    k.add(
        &mat(0xff8a3d, 0.6),
        Sh::Sphere,
        [x + 1.0, 0.04, z + 0.6],
        [0.3, 0.04, 0.3],
        [0.0; 3],
        false,
    );
}

fn hut(k: &mut Kit, seed: u32, f: f32) {
    let r = |n: u32| rnd(seed * 31 + n);
    let wood = mat(0xb07a45, 0.85);
    for (dx, dz) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        k.add(
            &wood,
            Sh::Cyl,
            [dx, 0.6, dz],
            [0.08, 1.2, 0.08],
            [0.0; 3],
            true,
        );
    }
    k.bx(&mat(0xd9a066, 0.85), [0.0, 1.25, 0.0], [2.4, 0.12, 2.4]);
    k.bx(&mat(0xf0c890, 0.85), [0.0, 1.9, 0.0], [2.0, 1.2, 2.0]);
    k.add(
        &mat(0xe0b05a, 0.95),
        Sh::Cone,
        [0.0, 3.0, 0.0],
        [2.0, 1.2, 2.0],
        [0.0, PI / 4.0, 0.0],
        true,
    );
    k.bd(&lamp(0xffd27a), [f * 1.01, 1.9, 0.0], [0.04, 0.5, 0.6]);
    let _ = r;
}

fn station(k: &mut Kit, theme: &Theme, seed: u32) {
    let r = |n: u32| rnd(seed * 31 + n);
    let hull = metal(0xcfd6ff, 0.3);
    let dark = metal(0x3b2a8c, 0.4);
    // A tower with rings and lights.
    let h = 3.0 + r(2) * 3.0;
    k.add(
        &hull,
        Sh::Cyl,
        [0.0, h / 2.0, 0.0],
        [0.5, h, 0.5],
        [0.0; 3],
        true,
    );
    k.add(
        &dark,
        Sh::Cyl,
        [0.0, 0.2, 0.0],
        [1.1, 0.4, 1.1],
        [0.0; 3],
        true,
    );
    for i in 0..3 {
        let y = 1.0 + i as f32 * h * 0.3;
        k.add(
            &dark,
            Sh::Torus,
            [0.0, y, 0.0],
            [0.7, 0.7, 0.6],
            [FRAC_PI_2, 0.0, 0.0],
            false,
        );
        k.add(
            &lamp(theme.palette[i as usize % 4]),
            Sh::Low,
            [0.6, y, 0.0],
            [0.08; 3],
            [0.0; 3],
            false,
        );
    }
    k.add(
        &hull,
        Sh::Sphere,
        [0.0, h + 0.4, 0.0],
        [0.7; 3],
        [0.0; 3],
        true,
    );
    k.add(
        &lamp(0x6ef0ff),
        Sh::Cyl,
        [0.0, h + 0.4, 0.0],
        [0.75, 0.08, 0.75],
        [0.0; 3],
        false,
    );
    // A dish.
    k.add(
        &hull,
        Sh::Sphere,
        [1.2, 1.4, 0.8],
        [0.6, 0.15, 0.6],
        [0.6, 0.0, 0.4],
        true,
    );
    k.add(
        &dark,
        Sh::Cyl,
        [1.2, 0.7, 0.8],
        [0.06, 1.4, 0.06],
        [0.0; 3],
        false,
    );
    // A floating planet with a ring and glowing crystals.
    let c = theme.palette[(r(5) * 4.0) as usize % 4];
    let s = 0.6 + r(6) * 0.8;
    let y = h + 2.5 + r(7) * 2.5;
    k.add(
        &MeshStandardMaterial::new()
            .color(c)
            .emissive(dim(c, 0.35))
            .roughness(0.6),
        Sh::Sphere,
        [-1.0, y, 0.0],
        [s; 3],
        [0.0; 3],
        false,
    );
    k.add(
        &lamp(0xffd23f),
        Sh::Torus,
        [-1.0, y, 0.0],
        [s * 1.5, s * 1.5, s * 0.3],
        [1.2, 0.2, 0.0],
        false,
    );
    for i in 0..4 {
        let a = i as f32 * 1.6 + r(8);
        k.add(
            &MeshStandardMaterial::new()
                .color(0x6ef0ff)
                .emissive(0x2a8fb5)
                .roughness(0.1),
            Sh::Cone,
            [a.cos() * 1.6, 0.4, a.sin() * 1.6],
            [0.2, 0.8 + r(i + 9) * 0.6, 0.2],
            [0.2, 0.0, -0.2],
            true,
        );
    }
}

fn haunted(k: &mut Kit, seed: u32, f: f32) {
    let r = |n: u32| rnd(seed * 31 + n);
    let (w, h, d) = (2.8 + r(2), 3.6 + r(3) * 1.5, 3.0);
    let wall = textured(0x5a4a7e, 0.85, &k.shapes.tex.bricks);
    let roof = textured(0x3b2a52, 0.8, &k.shapes.tex.tiles);
    let glow = lamp(0xffb04a);
    k.bx(&wall, [0.0, h / 2.0, 0.0], [w, h, d]);
    k.add(
        &roof,
        Sh::Cone,
        [0.0, h + 0.9, 0.0],
        [w * 0.85, 1.8, d * 0.85],
        [0.0, PI / 4.0, 0.0],
        true,
    );
    k.bx(&wall, [w * 0.3, h + 0.6, d * 0.2], [0.8, 1.6, 0.8]);
    k.add(
        &roof,
        Sh::Cone,
        [w * 0.3, h + 1.9, d * 0.2],
        [0.65, 1.2, 0.65],
        [0.0, PI / 4.0, 0.0],
        true,
    );
    let fx = f * (w / 2.0 + 0.02);
    for (y, z) in [(1.0, -0.7), (1.0, 0.7), (h - 1.0, 0.0), (h - 1.0, -0.8)] {
        k.bd(&glow, [fx, y, z], [0.04, 0.6, 0.45]);
        k.bd(&roof, [fx + f * 0.02, y, z], [0.03, 0.05, 0.5]);
    }
    k.bd(&roof, [fx, 0.7, 0.0], [0.05, 1.4, 0.7]);
    for i in 0..3 {
        k.add(
            &MeshStandardMaterial::new()
                .color(0xff8a3d)
                .emissive(0x7a2a00)
                .roughness(0.5),
            Sh::Sphere,
            [fx + f * 0.8, 0.28, -0.8 + i as f32 * 0.8],
            [0.32, 0.26, 0.32],
            [0.0; 3],
            true,
        );
        k.add(
            &lamp(0xffd23f),
            Sh::Cube,
            [fx + f * 1.1, 0.3, -0.8 + i as f32 * 0.8],
            [0.02, 0.08, 0.16],
            [0.0; 3],
            false,
        );
    }
}

fn graveyard(k: &mut Kit, seed: u32) {
    let r = |n: u32| rnd(seed * 31 + n);
    let stone = mat(0x7c6a9e, 0.9);
    for i in 0..4 {
        let (x, z) = ((r(i * 2) - 0.5) * 2.6, (r(i * 2 + 1) - 0.5) * 2.6);
        k.add(
            &stone,
            Sh::Cube,
            [x, 0.4, z],
            [0.12, 0.8, 0.5],
            [0.0, 0.0, (r(i + 20) - 0.5) * 0.3],
            true,
        );
        k.add(
            &stone,
            Sh::Cyl,
            [x, 0.8, z],
            [0.25, 0.12, 0.25],
            [FRAC_PI_2, 0.0, 0.0],
            false,
        );
    }
    // A dead tree.
    let bark = mat(0x3a2a4f, 0.9);
    k.add(
        &bark,
        Sh::Cyl,
        [0.0, 1.6, 0.0],
        [0.16, 3.2, 0.16],
        [0.0, 0.0, 0.08],
        true,
    );
    for i in 0..5 {
        let a = i as f32 * 1.4;
        k.add(
            &bark,
            Sh::Cyl,
            [a.cos() * 0.4, 2.2 + i as f32 * 0.25, a.sin() * 0.4],
            [0.06, 1.2, 0.06],
            [a.sin() * 1.0, 0.0, a.cos() * 1.0],
            false,
        );
    }
    k.add(
        &lamp(0xff9a3d),
        Sh::Low,
        [0.5, 2.0, 0.3],
        [0.12; 3],
        [0.0; 3],
        false,
    );
}

fn reef(k: &mut Kit, theme: &Theme, seed: u32) {
    let r = |n: u32| rnd(seed * 31 + n);
    k.add(
        &mat(0x8a7a9e, 0.95),
        Sh::Sphere,
        [0.0, 0.2, 0.0],
        [1.4, 0.6, 1.2],
        [0.0; 3],
        true,
    );
    for i in 0..6 {
        let a = i as f32 * 1.05 + r(i);
        let h = 0.8 + r(i + 10) * 1.8;
        let c = theme.palette[(r(i + 20) * 4.0) as usize % 4];
        let (x, z) = (a.cos() * 0.8, a.sin() * 0.8);
        k.add(
            &mat(c, 0.6),
            Sh::Cyl,
            [x, 0.4 + h / 2.0, z],
            [0.12, h, 0.12],
            [a.sin() * 0.3, 0.0, a.cos() * 0.3],
            true,
        );
        k.add(
            &MeshStandardMaterial::new()
                .color(c)
                .emissive(dim(c, 0.4))
                .roughness(0.5),
            Sh::Sphere,
            [x + a.cos() * h * 0.3, 0.4 + h, z + a.sin() * h * 0.3],
            [0.22; 3],
            [0.0; 3],
            false,
        );
    }
    for i in 0..3 {
        let x = (r(i + 40) - 0.5) * 2.6;
        let h = 1.5 + r(i + 50) * 1.5;
        for j in 0..5 {
            k.add(
                &mat(0x2fbf71, 0.7),
                Sh::Cone,
                [
                    x + (j as f32 * 0.7).sin() * 0.12,
                    j as f32 * h / 5.0 + 0.3,
                    1.0,
                ],
                [0.12, h / 4.0, 0.06],
                [0.0, 0.0, (j as f32 * 0.9).sin() * 0.3],
                false,
            );
        }
    }
    k.add(
        &mat(0xffe0f0, 0.4),
        Sh::Sphere,
        [1.1, 0.15, -0.9],
        [0.3, 0.12, 0.25],
        [0.0; 3],
        false,
    );
}

/// Mountains, hills or a skyline far away, that never move.
pub fn horizon(scene: &mut Scene, shapes: &Shapes, theme: &Theme) {
    let mut k = Kit::new(shapes);
    let c = mat(theme.hills, 0.95);
    let c2 = mat(dim(theme.hills, 0.82), 0.95);
    for i in 0..26u32 {
        let x = (i as f32 - 13.0) * 9.0 + rnd(i) * 4.0;
        let z = -120.0 - rnd(i + 30) * 30.0;
        if theme.prop == Prop::Buildings {
            let h = 8.0 + rnd(i + 60) * 22.0;
            k.add(
                if i % 2 == 0 { &c } else { &c2 },
                Sh::Cube,
                [x, h / 2.0, z],
                [6.0 + rnd(i + 90) * 4.0, h, 6.0],
                [0.0; 3],
                false,
            );
            for row in 0..(h / 3.0) as u32 {
                if rnd(i * 7 + row) > 0.5 {
                    k.add(
                        &lamp(0xfff1a8),
                        Sh::Cube,
                        [x, 2.0 + row as f32 * 3.0, z + 3.05],
                        [3.0, 0.5, 0.05],
                        [0.0; 3],
                        false,
                    );
                }
            }
        } else {
            let h = 12.0 + rnd(i + 60) * 20.0;
            let w = 14.0 + rnd(i + 90) * 10.0;
            k.add(
                if i % 2 == 0 { &c } else { &c2 },
                Sh::Cone,
                [x, h / 2.0 - 1.0, z],
                [w, h, w],
                [0.0; 3],
                false,
            );
            if theme.prop == Prop::Snow || rnd(i + 5) > 0.7 {
                k.add(
                    &mat(0xffffff, 0.8),
                    Sh::Cone,
                    [x, h * 0.86 - 1.0, z],
                    [w * 0.3, h * 0.28, w * 0.3],
                    [0.0; 3],
                    false,
                );
            }
        }
    }
    k.finish(scene, None);
}

// ----- Things on the track ------------------------------------------------------------------

/// A train car: body, rounded roof, windows, doors, stripe, lights, bogies. Its front
/// is at `z = 0`, it runs back to `z = -len`.
pub fn train(scene: &mut Scene, shapes: &Shapes, theme: &Theme, len: f32) -> ObjectId {
    let mut k = Kit::new(shapes);
    let body = MeshStandardMaterial::new()
        .color(theme.train.0)
        .roughness(0.35)
        .metalness(0.25)
        .map(shapes.tex.panel.clone());
    let band = mat(theme.train.1, 0.4);
    let skirt = mat(0x3a3450, 0.6);
    let glass = MeshStandardMaterial::new()
        .color(0x1d2a4a)
        .roughness(0.08)
        .metalness(0.7);
    let lit = lamp(0xcff3ff);
    let chrome = metal(0xd9dde6, 0.25);
    let dark = mat(0x22202c, 0.7);
    let (w, h) = (1.95, 2.9);
    let mid = -len / 2.0;
    k.bx(&body, [0.0, 0.55 + h / 2.0, mid], [w, h, len]);
    k.add(
        &body,
        Sh::Cyl,
        [0.0, 0.55 + h, mid],
        [w / 2.0, len, 0.38],
        [FRAC_PI_2, 0.0, 0.0],
        true,
    );
    k.bd(&skirt, [0.0, 0.62, mid], [w + 0.04, 0.3, len]);
    k.bd(&band, [0.0, 1.35, mid], [w + 0.03, 0.22, len - 0.2]);
    // Side windows and doors.
    for s in [-1.0_f32, 1.0] {
        let x = s * (w / 2.0 + 0.015);
        let mut z = -0.9;
        let mut i = 0;
        while z > -len + 0.8 {
            if i % 3 == 1 {
                k.bd(&dark, [x, 1.7, z], [0.03, 2.0, 0.95]);
                k.bd(&glass, [x + s * 0.005, 2.15, z - 0.22], [0.03, 0.8, 0.36]);
                k.bd(&glass, [x + s * 0.005, 2.15, z + 0.22], [0.03, 0.8, 0.36]);
            } else {
                k.bd(&glass, [x, 2.35, z], [0.03, 0.8, 0.85]);
                k.bd(&lit, [x - s * 0.005, 2.35, z], [0.02, 0.72, 0.78]);
            }
            z -= 1.25;
            i += 1;
        }
    }
    // The front: windshield, sign, lights, bumper, coupler.
    k.bd(&glass, [0.0, 2.45, 0.02], [w * 0.82, 0.95, 0.04]);
    k.bd(&lamp(0xff9a3d), [0.0, 3.15, 0.03], [w * 0.6, 0.22, 0.04]);
    for x in [-0.62, 0.62] {
        k.add(
            &lamp(0xfff1b0),
            Sh::Cyl,
            [x, 1.05, 0.04],
            [0.16, 0.06, 0.16],
            [FRAC_PI_2, 0.0, 0.0],
            false,
        );
        k.add(
            &chrome,
            Sh::Torus,
            [x, 1.05, 0.05],
            [0.18, 0.18, 0.18],
            [0.0; 3],
            false,
        );
        k.bd(&lamp(0xff4f6a), [x * 1.3, 1.5, 0.03], [0.14, 0.08, 0.04]);
    }
    k.bd(&chrome, [0.0, 0.55, 0.06], [w * 0.95, 0.16, 0.12]);
    k.bd(&dark, [0.0, 0.45, 0.2], [0.3, 0.2, 0.3]);
    // Bogies and wheels.
    for z in [-1.4, -len + 1.4] {
        k.bd(&dark, [0.0, 0.32, z], [w * 0.8, 0.3, 1.8]);
        for dz in [-0.55, 0.55] {
            for s in [-1.0_f32, 1.0] {
                k.add(
                    &dark,
                    Sh::Cyl,
                    [s * 0.78, 0.32, z + dz],
                    [0.3, 0.12, 0.3],
                    [0.0, 0.0, FRAC_PI_2],
                    false,
                );
                k.add(
                    &chrome,
                    Sh::Cyl,
                    [s * 0.84, 0.32, z + dz],
                    [0.12, 0.02, 0.12],
                    [0.0, 0.0, FRAC_PI_2],
                    false,
                );
            }
        }
    }
    // Roof units.
    for z in [-2.0, -len + 2.0] {
        k.bd(
            &mat(0xd8d4e0, 0.6),
            [0.0, 0.55 + h + 0.4, z],
            [1.1, 0.3, 1.4],
        );
        k.add(
            &dark,
            Sh::Cyl,
            [0.0, 0.55 + h + 0.57, z],
            [0.3, 0.04, 0.3],
            [0.0; 3],
            false,
        );
    }
    k.finish(scene, None)
}

/// A low barrier to jump: two feet, a striped board, reflectors and a blinking lamp.
pub fn barrier(scene: &mut Scene, shapes: &Shapes) -> ObjectId {
    let mut k = Kit::new(shapes);
    let foot = mat(0x2b2440, 0.6);
    for x in [-0.8, 0.8] {
        k.add(
            &foot,
            Sh::Cube,
            [x, 0.45, 0.0],
            [0.1, 0.9, 0.1],
            [0.25, 0.0, 0.0],
            true,
        );
        k.add(
            &foot,
            Sh::Cube,
            [x, 0.45, 0.0],
            [0.1, 0.9, 0.1],
            [-0.25, 0.0, 0.0],
            true,
        );
    }
    for i in 0..6 {
        let c = if i % 2 == 0 { 0xff3d7f } else { 0xffffff };
        k.add(
            &mat(c, 0.45),
            Sh::Cube,
            [-0.8 + i as f32 * 0.32, 0.78, 0.02],
            [0.32, 0.4, 0.1],
            [0.0, 0.0, -0.45],
            true,
        );
    }
    for x in [-0.6, 0.6] {
        k.add(
            &lamp(0xffd23f),
            Sh::Cyl,
            [x, 0.78, 0.09],
            [0.06, 0.02, 0.06],
            [FRAC_PI_2, 0.0, 0.0],
            false,
        );
    }
    k.add(
        &lamp(0xff9a3d),
        Sh::Low,
        [0.85, 1.08, 0.0],
        [0.09; 3],
        [0.0; 3],
        false,
    );
    k.finish(scene, None)
}

/// A high gantry to slide under: posts, a striped beam, a sign and lamps.
pub fn gantry(scene: &mut Scene, shapes: &Shapes) -> ObjectId {
    let mut k = Kit::new(shapes);
    let post = metal(0x6c6f78, 0.4);
    for x in [-1.0, 1.0] {
        k.bx(&post, [x, 1.5, 0.0], [0.16, 3.0, 0.16]);
        k.bd(&mat(0x2b2440, 0.6), [x, 0.05, 0.0], [0.4, 0.1, 0.4]);
    }
    for i in 0..8 {
        let c = if i % 2 == 0 { 0xffd23f } else { 0x2b2440 };
        k.bx(
            &mat(c, 0.45),
            [-0.875 + i as f32 * 0.25, 2.45, 0.0],
            [0.25, 0.42, 0.2],
        );
    }
    k.bd(&mat(0xffffff, 0.4), [0.0, 2.95, 0.0], [1.2, 0.5, 0.05]);
    k.bd(&lamp(0xff4f6a), [0.0, 2.95, 0.03], [0.9, 0.12, 0.03]);
    for x in [-0.6, 0.6] {
        k.add(
            &lamp(0xff9a3d),
            Sh::Low,
            [x, 2.16, 0.1],
            [0.08; 3],
            [0.0; 3],
            false,
        );
    }
    k.finish(scene, None)
}

/// A coin: a golden disc with a rim and a star.
pub fn coin(scene: &mut Scene, shapes: &Shapes) -> ObjectId {
    let mut k = Kit::new(shapes);
    let gold = MeshStandardMaterial::new()
        .color(0xffc93d)
        .emissive(0x6a4400)
        .metalness(0.8)
        .roughness(0.22);
    k.add(
        &gold,
        Sh::Cyl,
        [0.0; 3],
        [0.42, 0.08, 0.42],
        [FRAC_PI_2, 0.0, 0.0],
        true,
    );
    k.add(
        &gold,
        Sh::Torus,
        [0.0; 3],
        [0.42, 0.42, 0.45],
        [0.0; 3],
        false,
    );
    let star = lamp(0xfff1a8);
    for i in 0..5 {
        let a = i as f32 / 5.0 * TAU;
        k.add(
            &star,
            Sh::Cone,
            [a.sin() * 0.11, a.cos() * 0.11, 0.05],
            [0.07, 0.2, 0.03],
            [0.0, 0.0, -a],
            false,
        );
        k.add(
            &star,
            Sh::Cone,
            [a.sin() * 0.11, a.cos() * 0.11, -0.05],
            [0.07, 0.2, 0.03],
            [0.0, 0.0, -a],
            false,
        );
    }
    k.finish(scene, None)
}
