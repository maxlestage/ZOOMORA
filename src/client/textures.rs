//! Textures made pixel by pixel in Rust: gravel, wood, concrete, paving, grass, bricks,
//! roof tiles and painted metal. They are light greys, tinted by each material's color,
//! and tile every two metres (the world-space UVs of `scenery::Kit`).

use paquets::scene::{Texture, Wrapping};

const SIZE: u32 = 256;

fn hash(x: i32, y: i32, seed: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x8da6_b343)
        ^ (y as u32).wrapping_mul(0xd816_3841)
        ^ seed.wrapping_mul(0xcb1a_b31f);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^= h >> 15;
    (h & 0xffff) as f32 / 65535.0
}

/// Tileable value noise at `cells` cells across the texture.
fn noise(x: f32, y: f32, cells: i32, seed: u32) -> f32 {
    let (fx, fy) = (x * cells as f32, y * cells as f32);
    let (x0, y0) = (fx.floor() as i32, fy.floor() as i32);
    let (tx, ty) = (fx - x0 as f32, fy - y0 as f32);
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let at = |i: i32, j: i32| hash(i.rem_euclid(cells), j.rem_euclid(cells), seed);
    let a = at(x0, y0) + (at(x0 + 1, y0) - at(x0, y0)) * s(tx);
    let b = at(x0, y0 + 1) + (at(x0 + 1, y0 + 1) - at(x0, y0 + 1)) * s(tx);
    a + (b - a) * s(ty)
}

fn fbm(x: f32, y: f32, base: i32, seed: u32) -> f32 {
    let mut sum = 0.0;
    let mut amp = 0.5;
    let mut cells = base;
    for o in 0..4 {
        sum += noise(x, y, cells, seed + o) * amp;
        amp *= 0.5;
        cells *= 2;
    }
    sum / 0.9375
}

fn grey(l: f32) -> [u8; 4] {
    let v = (l.clamp(0.0, 1.0) * 255.0) as u8;
    [v, v, v, 255]
}

fn make(f: impl Fn(f32, f32, u32, u32) -> f32) -> Texture {
    Texture::from_fn(SIZE, SIZE, |x, y| {
        grey(f(x as f32 / SIZE as f32, y as f32 / SIZE as f32, x, y))
    })
    .wrap(Wrapping::Repeat, Wrapping::Repeat)
}

/// The shared textures.
pub struct Textures {
    pub gravel: Texture,
    pub wood: Texture,
    pub concrete: Texture,
    pub paving: Texture,
    pub grass: Texture,
    pub bricks: Texture,
    pub tiles: Texture,
    pub panel: Texture,
}

impl Textures {
    pub fn new() -> Textures {
        Textures {
            gravel: make(|u, v, x, y| {
                let stones = fbm(u, v, 24, 1);
                let speck = hash(x as i32, y as i32, 2);
                0.62 + stones * 0.38 - if speck > 0.93 { 0.25 } else { 0.0 }
                    + if speck < 0.04 { 0.15 } else { 0.0 }
            }),
            wood: make(|u, v, _, _| {
                let warp = fbm(u, v, 4, 3) * 6.0;
                let grain = (v * 60.0 + warp).sin() * 0.5 + 0.5;
                let knot = fbm(u, v, 16, 4);
                0.62 + grain * 0.22 + knot * 0.16
            }),
            concrete: make(|u, v, _, _| {
                let n = fbm(u, v, 8, 5);
                let seam = if (u * 2.0).fract() < 0.012 || (v * 2.0).fract() < 0.012 {
                    0.18
                } else {
                    0.0
                };
                0.8 + n * 0.2 - seam
            }),
            paving: make(|u, v, _, _| {
                let (cu, cv) = ((u * 4.0).floor(), (v * 4.0).floor());
                let tile = hash(cu as i32, cv as i32, 6);
                let edge = (u * 4.0)
                    .fract()
                    .min(1.0 - (u * 4.0).fract())
                    .min((v * 4.0).fract().min(1.0 - (v * 4.0).fract()));
                let seam = if edge < 0.04 { 0.22 } else { 0.0 };
                0.78 + tile * 0.14 + fbm(u, v, 16, 7) * 0.08 - seam
            }),
            grass: make(|u, v, x, y| {
                let n = fbm(u, v, 8, 8);
                let blades = hash(x as i32, y as i32, 9);
                0.7 + n * 0.25 + if blades > 0.9 { 0.08 } else { 0.0 }
                    - if blades < 0.05 { 0.1 } else { 0.0 }
            }),
            bricks: make(|u, v, _, _| {
                let rows = 16.0;
                let row = (v * rows).floor();
                let shift = if row as i32 % 2 == 0 { 0.0 } else { 0.5 };
                let bu = u * 8.0 + shift;
                let (fu, fv) = (bu.fract(), (v * rows).fract());
                let mortar = fu < 0.05 || fv < 0.1;
                let brick = hash(bu.floor() as i32, row as i32, 10);
                if mortar {
                    0.98
                } else {
                    0.8 + brick * 0.12 + fbm(u, v, 32, 11) * 0.06
                }
            }),
            tiles: make(|u, v, _, _| {
                let rows = 12.0;
                let fv = (v * rows).fract();
                let shift = if (v * rows).floor() as i32 % 2 == 0 {
                    0.0
                } else {
                    0.5
                };
                let fu = (u * 10.0 + shift).fract();
                let curve = ((fu - 0.5).abs() * 2.0).powi(2);
                0.92 - fv * 0.25 - curve * 0.12
            }),
            panel: make(|u, v, _, _| {
                let seam = if (v * 3.0).fract() < 0.01 || (u * 2.0).fract() < 0.006 {
                    0.12
                } else {
                    0.0
                };
                0.94 + fbm(u, v, 8, 12) * 0.06 - seam
            }),
        }
    }
}
