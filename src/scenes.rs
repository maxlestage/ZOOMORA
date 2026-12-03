//! The illustrations of the eight worlds, drawn in SVG by Rust: a sky, a sun or a
//! moon, clouds, layers of scenery and the railway running towards the viewer. The
//! `w-*` classes are animated by the stylesheet.

use std::fmt::Write;

use crate::content::World;

/// A small deterministic hash in `[0, 1)`.
fn rnd(seed: u32) -> f32 {
    let mut x = seed.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x % 10_000) as f32 / 10_000.0
}

const W: f32 = 400.0;
const HORIZON: f32 = 176.0;

struct Look {
    sky: [&'static str; 3],
    sun: &'static str,
    far: &'static str,
    mid: &'static str,
    ground: [&'static str; 2],
    moon: bool,
    stars: bool,
}

fn look(id: &str) -> Look {
    match id {
        "sugar" => Look {
            sky: ["#ff9fd0", "#ffd0e8", "#fff2c8"],
            sun: "#ffffff",
            far: "#ffb3d9",
            mid: "#ff8fc0",
            ground: ["#ffd1e8", "#ffb8da"],
            moon: false,
            stars: false,
        },
        "forest" => Look {
            sky: ["#140a3d", "#3b2a8c", "#7b5cff"],
            sun: "#e0fbff",
            far: "#2a4f6b",
            mid: "#1f5a45",
            ground: ["#2f8a5e", "#226b48"],
            moon: true,
            stars: true,
        },
        "snow" => Look {
            sky: ["#7fc8ff", "#c8eaff", "#f4fbff"],
            sun: "#ffffff",
            far: "#cfe3f7",
            mid: "#a9c8ec",
            ground: ["#f4faff", "#e3f0fb"],
            moon: false,
            stars: false,
        },
        "tropical" => Look {
            sky: ["#1fb6ff", "#7fdcff", "#fff0c2"],
            sun: "#ffd23f",
            far: "#3fd0b5",
            mid: "#2fbf8f",
            ground: ["#ffe4a1", "#f5d088"],
            moon: false,
            stars: false,
        },
        "galaxy" => Look {
            sky: ["#05021a", "#1d0f4f", "#4a1f8f"],
            sun: "#ff8fc0",
            far: "#2b1a6e",
            mid: "#3b2a8c",
            ground: ["#2a1a5e", "#20134a"],
            moon: true,
            stars: true,
        },
        "spooky" => Look {
            sky: ["#120827", "#4a2160", "#ff8a3d"],
            sun: "#fff4c2",
            far: "#2d1b4f",
            mid: "#1f1238",
            ground: ["#2e2045", "#241736"],
            moon: true,
            stars: true,
        },
        "aqua" => Look {
            sky: ["#05305e", "#1673a8", "#41c9e8"],
            sun: "#bff3ff",
            far: "#0f5a8a",
            mid: "#1b7fa8",
            ground: ["#f2d38e", "#e3bf75"],
            moon: false,
            stars: false,
        },
        _ => Look {
            sky: ["#5fb8ff", "#b9a6ff", "#ffd6f0"],
            sun: "#ffe27a",
            far: "#a99ae6",
            mid: "#7b6fd6",
            ground: ["#8fd99a", "#76c784"],
            moon: false,
            stars: false,
        },
    }
}

/// The gradients of the eight skies, written once per page (see `art::shading_defs`).
pub fn sky_defs() -> String {
    let mut out = String::new();
    for id in [
        "city", "sugar", "forest", "snow", "tropical", "galaxy", "spooky", "aqua",
    ] {
        let l = look(id);
        let _ = write!(
            out,
            r##"<linearGradient id="zm-sky-{id}" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{}"/><stop offset=".55" stop-color="{}"/><stop offset="1" stop-color="{}"/></linearGradient><linearGradient id="zm-ground-{id}" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{}"/><stop offset="1" stop-color="{}"/></linearGradient>"##,
            l.sky[0], l.sky[1], l.sky[2], l.ground[1], l.ground[0]
        );
    }
    out.push_str(r##"<radialGradient id="zm-glow"><stop offset="0" stop-color="#fff" stop-opacity=".9"/><stop offset=".35" stop-color="#fff" stop-opacity=".35"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></radialGradient><linearGradient id="zm-haze" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fff" stop-opacity="0"/><stop offset="1" stop-color="#fff" stop-opacity=".45"/></linearGradient><linearGradient id="zm-glass" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#bfe8ff"/><stop offset="1" stop-color="#5b7fd6"/></linearGradient>"##);
    out
}

fn cloud(out: &mut String, x: f32, y: f32, s: f32, i: usize) {
    let _ = write!(
        out,
        r##"<g class="w-cloud" style="--i:{i}"><g transform="translate({x} {y}) scale({s})"><ellipse cx="0" cy="8" rx="34" ry="11" fill="#fff" opacity=".95"/><circle cx="-14" cy="0" r="13" fill="#fff"/><circle cx="6" cy="-6" r="17" fill="#fff"/><circle cx="24" cy="2" r="11" fill="#fff"/><ellipse cx="0" cy="13" rx="30" ry="5" fill="#c9d6f2" opacity=".55"/></g></g>"##
    );
}

/// A row of hills or mountains along the horizon.
fn ridge(
    out: &mut String,
    color: &str,
    base: f32,
    height: f32,
    seed: u32,
    peaks: bool,
    snow: bool,
) {
    let mut d = format!("M-20 {} ", base + 40.0);
    let n = 9;
    for i in 0..=n {
        let x = -20.0 + i as f32 * (W + 40.0) / n as f32;
        let h = height * (0.45 + rnd(seed + i) * 0.55);
        if peaks {
            let _ = write!(
                d,
                "L{:.1} {:.1} L{:.1} {:.1} ",
                x - 18.0,
                base - h * 0.2,
                x,
                base - h
            );
        } else {
            let _ = write!(
                d,
                "Q{:.1} {:.1} {:.1} {:.1} ",
                x - 22.0,
                base - h * 1.2,
                x,
                base - h * 0.4
            );
        }
    }
    let _ = write!(d, "L{} {} Z", W + 20.0, base + 40.0);
    let _ = write!(out, r##"<path d="{d}" fill="{color}"/>"##);
    if snow && peaks {
        for i in 0..=n {
            let x = -20.0 + i as f32 * (W + 40.0) / n as f32;
            let h = height * (0.45 + rnd(seed + i) * 0.55);
            let _ = write!(
                out,
                r##"<path d="M{:.1} {:.1} L{:.1} {:.1} L{:.1} {:.1} L{:.1} {:.1} Z" fill="#fff"/>"##,
                x - 7.0,
                base - h * 0.72,
                x,
                base - h,
                x + 7.0,
                base - h * 0.74,
                x,
                base - h * 0.66
            );
        }
    }
}

fn building(out: &mut String, x: f32, w: f32, h: f32, color: &str, seed: u32) {
    let top = HORIZON - h;
    let _ = write!(
        out,
        r##"<rect x="{x:.1}" y="{top:.1}" width="{w:.1}" height="{h:.1}" fill="{color}"/><rect x="{:.1}" y="{:.1}" width="{:.1}" height="4" fill="#fff" opacity=".55"/><rect x="{:.1}" y="{top:.1}" width="{:.1}" height="{h:.1}" fill="#000" opacity=".12"/>"##,
        x - 1.5,
        top - 3.0,
        w + 3.0,
        x + w * 0.72,
        w * 0.28
    );
    let cols = ((w - 6.0) / 9.0).max(1.0) as usize;
    let rows = ((h - 12.0) / 11.0).max(1.0) as usize;
    for r in 0..rows {
        for c in 0..cols {
            let lit = rnd(seed * 97 + (r * 13 + c) as u32) > 0.42;
            let fill = if lit { "#ffe9a3" } else { "#3b2f6b" };
            let class = if lit && rnd(seed + (r * 7 + c) as u32) > 0.8 {
                r#" class="w-blink""#
            } else {
                ""
            };
            let _ = write!(
                out,
                r##"<rect{class} x="{:.1}" y="{:.1}" width="5" height="6" rx="1" fill="{fill}"/>"##,
                x + 4.0 + c as f32 * 9.0,
                top + 7.0 + r as f32 * 11.0
            );
        }
    }
    if rnd(seed + 5) > 0.5 {
        let _ = write!(
            out,
            r##"<line x1="{:.1}" y1="{top:.1}" x2="{:.1}" y2="{:.1}" stroke="#2b2440" stroke-width="1.5"/><circle class="w-blink" cx="{:.1}" cy="{:.1}" r="2" fill="#ff4f6a"/>"##,
            x + w / 2.0,
            x + w / 2.0,
            top - 14.0,
            x + w / 2.0,
            top - 15.0
        );
    }
}

fn pine(out: &mut String, x: f32, base: f32, s: f32, color: &str, snow: bool) {
    let _ = write!(
        out,
        r##"<g class="w-sway" style="transform-origin:{x:.0}px {base:.0}px"><rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" fill="#6b4a2b"/>"##,
        x - 2.0 * s,
        base - 8.0 * s,
        4.0 * s,
        8.0 * s
    );
    for i in 0..3 {
        let y = base - 6.0 * s - i as f32 * 11.0 * s;
        let w = (17.0 - i as f32 * 4.0) * s;
        let _ = write!(
            out,
            r##"<path d="M{:.1} {:.1} L{:.1} {:.1} L{:.1} {:.1} Z" fill="{color}"/>"##,
            x - w,
            y,
            x,
            y - 18.0 * s,
            x + w,
            y
        );
        if snow {
            let _ = write!(
                out,
                r##"<path d="M{:.1} {:.1} Q{:.1} {:.1} {:.1} {:.1} L{:.1} {:.1} Z" fill="#fff"/>"##,
                x - w * 0.5,
                y - 9.0 * s,
                x,
                y - 6.0 * s,
                x + w * 0.5,
                y - 9.0 * s,
                x,
                y - 18.0 * s
            );
        }
    }
    out.push_str("</g>");
}

fn tree(out: &mut String, x: f32, base: f32, s: f32) {
    let _ = write!(
        out,
        r##"<g class="w-sway" style="transform-origin:{x:.0}px {base:.0}px"><path d="M{:.1} {base:.1} L{:.1} {:.1} L{:.1} {:.1} L{:.1} {base:.1} Z" fill="#5a3a22"/><circle cx="{x:.1}" cy="{:.1}" r="{:.1}" fill="#2f8f5a"/><circle cx="{:.1}" cy="{:.1}" r="{:.1}" fill="#3fae6a"/><circle cx="{:.1}" cy="{:.1}" r="{:.1}" fill="#267a4c"/><circle cx="{:.1}" cy="{:.1}" r="{:.1}" fill="#fff" opacity=".18"/></g>"##,
        x - 3.0 * s,
        x - 2.0 * s,
        base - 22.0 * s,
        x + 2.0 * s,
        base - 22.0 * s,
        x + 3.0 * s,
        base - 30.0 * s,
        15.0 * s,
        x - 10.0 * s,
        base - 24.0 * s,
        11.0 * s,
        x + 11.0 * s,
        base - 25.0 * s,
        10.0 * s,
        x - 4.0 * s,
        base - 36.0 * s,
        6.0 * s
    );
}

fn mushroom(out: &mut String, x: f32, base: f32, s: f32, cap: &str) {
    let _ = write!(
        out,
        r##"<g class="w-bob" style="--i:{:.0}"><path d="M{:.1} {base:.1} Q{:.1} {:.1} {:.1} {:.1} L{:.1} {:.1} Q{:.1} {:.1} {:.1} {base:.1} Z" fill="#fff3e0"/><path d="M{:.1} {:.1} Q{x:.1} {:.1} {:.1} {:.1} Z" fill="{cap}"/><circle cx="{:.1}" cy="{:.1}" r="{:.1}" fill="#fff"/><circle cx="{:.1}" cy="{:.1}" r="{:.1}" fill="#fff"/><circle cx="{:.1}" cy="{:.1}" r="{:.1}" fill="#fff"/><ellipse cx="{x:.1}" cy="{:.1}" rx="{:.1}" ry="{:.1}" fill="{cap}" opacity=".35" filter="url(#zm-blur)"/></g>"##,
        x / 37.0,
        x - 5.0 * s,
        x - 3.0 * s,
        base - 10.0 * s,
        x - 4.0 * s,
        base - 18.0 * s,
        x + 4.0 * s,
        base - 18.0 * s,
        x + 3.0 * s,
        base - 10.0 * s,
        x + 5.0 * s,
        x - 16.0 * s,
        base - 17.0 * s,
        base - 42.0 * s,
        x + 16.0 * s,
        base - 17.0 * s,
        x - 7.0 * s,
        base - 27.0 * s,
        3.0 * s,
        x + 5.0 * s,
        base - 31.0 * s,
        2.5 * s,
        x + 9.0 * s,
        base - 22.0 * s,
        2.0 * s,
        base - 26.0 * s,
        22.0 * s,
        16.0 * s
    );
}

fn palm(out: &mut String, x: f32, base: f32, s: f32, lean: f32) {
    let top_x = x + lean * 18.0 * s;
    let top_y = base - 52.0 * s;
    let _ = write!(
        out,
        r##"<g class="w-sway" style="transform-origin:{x:.0}px {base:.0}px"><path d="M{:.1} {base:.1} Q{:.1} {:.1} {top_x:.1} {top_y:.1}" stroke="#9c6b3c" stroke-width="{:.1}" fill="none" stroke-linecap="round"/><path d="M{:.1} {base:.1} Q{:.1} {:.1} {top_x:.1} {top_y:.1}" stroke="#7a4f28" stroke-width="{:.1}" fill="none" stroke-dasharray="2 4"/>"##,
        x,
        x + lean * 4.0 * s,
        base - 28.0 * s,
        6.0 * s,
        x,
        x + lean * 4.0 * s,
        base - 28.0 * s,
        6.0 * s
    );
    for i in 0..6 {
        let a = -2.6 + i as f32 * 0.6;
        let (ex, ey) = (
            top_x + a.cos() * 28.0 * s,
            top_y + a.sin() * 16.0 * s + 10.0 * s,
        );
        let _ = write!(
            out,
            r##"<path d="M{top_x:.1} {top_y:.1} Q{:.1} {:.1} {ex:.1} {ey:.1} Q{:.1} {:.1} {top_x:.1} {top_y:.1}" fill="{}"/>"##,
            top_x + a.cos() * 14.0 * s,
            top_y + a.sin() * 14.0 * s - 8.0 * s,
            top_x + a.cos() * 12.0 * s,
            top_y + a.sin() * 8.0 * s + 2.0 * s,
            if i % 2 == 0 { "#2fbf71" } else { "#22a35f" }
        );
    }
    let _ = write!(
        out,
        r##"<circle cx="{:.1}" cy="{:.1}" r="{:.1}" fill="#6b4224"/><circle cx="{:.1}" cy="{:.1}" r="{:.1}" fill="#6b4224"/></g>"##,
        top_x - 2.0 * s,
        top_y + 3.0 * s,
        3.0 * s,
        top_x + 3.0 * s,
        top_y + 4.0 * s,
        3.0 * s
    );
}

/// Lightens a `#rrggbb` color towards white.
fn pastel(hex: &str, k: f32) -> String {
    let h = hex.trim_start_matches('#');
    let c = |i: usize| {
        let v = f32::from(u8::from_str_radix(h.get(i..i + 2).unwrap_or("80"), 16).unwrap_or(128));
        (v + (255.0 - v) * k) as u8
    };
    format!("#{:02x}{:02x}{:02x}", c(0), c(2), c(4))
}

/// The living path: three lanes of rounded pastel tiles floating towards the viewer,
/// glowing beads between the lanes, soft rails with orbs on the edges, and gems.
fn railway(out: &mut String, l: &Look, coins: bool) {
    let (top_l, top_r) = (188.0, 212.0);
    let (bot_l, bot_r) = (58.0, 342.0);
    let bottom = 300.0;
    let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let x_at = |f: f32, t: f32| lerp(lerp(top_l, top_r, f), lerp(bot_l, bot_r, f), t);
    let y_at = |t: f32| HORIZON + (bottom - HORIZON) * t;
    let colors = [pastel(l.far, 0.55), pastel(l.mid, 0.6), pastel(l.sun, 0.35)];
    // The slab under the path, seen on its sides.
    let _ = write!(
        out,
        r##"<path d="M{top_l} {HORIZON} L{bot_l} {bottom} L{} {bottom} L{} {} Z" fill="{}" opacity=".55"/><path d="M{top_r} {HORIZON} L{bot_r} {bottom} L{} {bottom} L{} {} Z" fill="{}" opacity=".55"/>"##,
        bot_l - 40.0,
        top_l - 1.0,
        HORIZON + 4.0,
        l.mid,
        bot_r + 40.0,
        top_r + 1.0,
        HORIZON + 4.0,
        l.mid
    );
    // Rows of tiles, smaller towards the horizon.
    let rows = 11;
    let mut tiles = String::new();
    for k in 0..rows {
        let t0 = (k as f32 / rows as f32).powf(1.6);
        let t1 = ((k + 1) as f32 / rows as f32).powf(1.6);
        let gap = (t1 - t0) * 0.06;
        for lane in 0..3 {
            let f0 = lane as f32 / 3.0 + 0.012;
            let f1 = (lane + 1) as f32 / 3.0 - 0.012;
            let (ya, yb) = (y_at(t0 + gap), y_at(t1 - gap));
            let c = &colors[(k + lane) % 3];
            let _ = write!(
                tiles,
                r##"<path d="M{:.1} {ya:.1} L{:.1} {ya:.1} L{:.1} {yb:.1} L{:.1} {yb:.1} Z" fill="{c}"/>"##,
                x_at(f0, t0 + gap),
                x_at(f1, t0 + gap),
                x_at(f1, t1 - gap),
                x_at(f0, t1 - gap)
            );
            // A glossy band across the tile.
            let ym = (ya + yb) / 2.0;
            let _ = write!(
                tiles,
                r##"<path d="M{:.1} {:.1} L{:.1} {:.1} L{:.1} {ym:.1} L{:.1} {ym:.1} Z" fill="#fff" opacity=".35"/>"##,
                x_at(f0 + 0.04, t0 + gap * 2.0),
                ya + (yb - ya) * 0.15,
                x_at(f1 - 0.04, t0 + gap * 2.0),
                ya + (yb - ya) * 0.15,
                x_at(f1 - 0.06, (t0 + t1) / 2.0),
                x_at(f0 + 0.06, (t0 + t1) / 2.0)
            );
        }
        // Beads between the lanes.
        for f in [1.0_f32 / 3.0, 2.0 / 3.0] {
            let _ = write!(
                tiles,
                r##"<circle class="w-twinkle" style="--i:{}" cx="{:.1}" cy="{:.1}" r="{:.1}" fill="#fff6c8"/>"##,
                k % 6,
                x_at(f, t0),
                y_at(t0),
                0.6 + t0 * 3.2
            );
        }
    }
    out.push_str(&tiles);
    // Soft rails with glowing orbs.
    for (f, side) in [(0.0_f32, -1.0_f32), (1.0, 1.0)] {
        let _ = write!(
            out,
            r##"<path d="M{:.1} {HORIZON} L{:.1} {bottom}" stroke="#fff" stroke-width="5" stroke-linecap="round" opacity=".9"/>"##,
            x_at(f, 0.0) + side * 2.0,
            x_at(f, 1.0) + side * 10.0
        );
        for k in 0..5 {
            let t = 0.12 + k as f32 * 0.2;
            let (x, y) = (x_at(f, t) + side * (2.0 + t * 8.0), y_at(t));
            let r = 1.5 + t * 6.0;
            let _ = write!(
                out,
                r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="1" fill="#fff"/><circle class="w-pulse" cx="{x:.1}" cy="{:.1}" r="{r:.1}" fill="#fff1b0"/>"##,
                x - r * 0.3,
                y - r * 3.0,
                r * 0.6,
                r * 3.0,
                y - r * 3.2
            );
        }
    }
    if coins {
        // Gems on the right lane.
        for i in 0..5 {
            let t = 0.12 + i as f32 * 0.16;
            let (x, y) = (x_at(5.0 / 6.0, t), y_at(t) - 6.0 - t * 18.0);
            let r = 2.0 + t * 9.0;
            let _ = write!(
                out,
                r##"<g class="w-coin" style="--i:{i};transform-origin:{x:.0}px {y:.0}px"><path d="M{x:.1} {:.1} L{:.1} {y:.1} L{x:.1} {:.1} L{:.1} {y:.1} Z" fill="#ffc93d"/><path d="M{x:.1} {:.1} L{:.1} {y:.1} L{x:.1} {y:.1} Z" fill="#fff1b0"/></g>"##,
                y - r * 1.2,
                x + r * 0.8,
                y + r * 1.2,
                x - r * 0.8,
                y - r * 1.2,
                x - r * 0.8
            );
        }
    }
}

/// The illustration of a world, as an inline SVG.
pub fn world_svg(world: &World) -> String {
    let id = world.id;
    let l = look(id);
    let mut o = String::new();
    let _ = write!(
        o,
        r##"<svg class="world-svg" viewBox="0 0 400 300" preserveAspectRatio="xMidYMid slice" role="img" aria-label="{}" xmlns="http://www.w3.org/2000/svg">"##,
        world.name
    );
    let _ = write!(
        o,
        r##"<rect width="400" height="300" fill="url(#zm-sky-{id})"/>"##
    );
    // Stars or sun rays.
    if l.stars {
        for i in 0..40u32 {
            let (x, y) = (rnd(i) * W, rnd(i + 100) * (HORIZON - 30.0));
            let _ = write!(
                o,
                r##"<circle class="w-twinkle" style="--i:{}" cx="{x:.1}" cy="{y:.1}" r="{:.1}" fill="#fff"/>"##,
                i % 8,
                0.6 + rnd(i + 200) * 1.4
            );
        }
    } else if id != "aqua" {
        let _ = write!(
            o,
            r##"<g class="w-rays" style="transform-origin:310px 62px">"##
        );
        for i in 0..12 {
            let a = i as f32 * 30.0;
            let _ = write!(
                o,
                r##"<path d="M310 62 L{:.1} {:.1} L{:.1} {:.1} Z" fill="#fff" opacity=".13"/>"##,
                310.0 + (a.to_radians()).cos() * 260.0,
                62.0 + (a.to_radians()).sin() * 260.0,
                310.0 + ((a + 9.0).to_radians()).cos() * 260.0,
                62.0 + ((a + 9.0).to_radians()).sin() * 260.0
            );
        }
        o.push_str("</g>");
    }
    // Sun or moon.
    let _ = write!(
        o,
        r##"<circle cx="310" cy="62" r="58" fill="url(#zm-glow)" class="w-pulse"/><circle cx="310" cy="62" r="26" fill="{}"/>"##,
        l.sun
    );
    if l.moon {
        o.push_str(r##"<circle cx="302" cy="56" r="5" fill="#000" opacity=".08"/><circle cx="318" cy="70" r="3.5" fill="#000" opacity=".08"/>"##);
    } else {
        o.push_str(r##"<circle cx="301" cy="53" r="9" fill="#fff" opacity=".55"/>"##);
    }
    if id == "galaxy" {
        o.push_str(r##"<g class="w-bob" style="--i:2"><circle cx="86" cy="70" r="22" fill="#6ec3ff"/><path d="M60 78 Q86 60 112 66" stroke="#ffd23f" stroke-width="4" fill="none"/><circle cx="80" cy="63" r="6" fill="#fff" opacity=".4"/></g><g class="w-meteor"><path d="M380 20 L340 44" stroke="#fff" stroke-width="2.5" stroke-linecap="round"/></g>"##);
    }
    // Clouds.
    if !matches!(id, "galaxy" | "aqua" | "forest" | "spooky") {
        cloud(&mut o, 70.0, 48.0, 1.0, 0);
        cloud(&mut o, 200.0, 86.0, 0.7, 1);
        cloud(&mut o, 360.0, 120.0, 0.6, 2);
    }
    // Far and middle scenery.
    match id {
        "city" => {
            ridge(&mut o, l.far, HORIZON - 10.0, 40.0, 3, false, false);
            let mut x = -10.0;
            let mut i = 0;
            while x < W + 10.0 {
                let w = 22.0 + rnd(i) * 18.0;
                let h = 34.0 + rnd(i + 50) * 70.0;
                if !(150.0..250.0).contains(&(x + w / 2.0)) || h < 50.0 {
                    let color =
                        ["#8f82ff", "#ff8fc0", "#6ec3ff", "#ffc94d", "#7b6fd6"][i as usize % 5];
                    building(&mut o, x, w, h, color, i);
                }
                x += w + 2.0;
                i += 1;
            }
        }
        "sugar" => {
            ridge(&mut o, l.far, HORIZON - 4.0, 46.0, 5, false, false);
            ridge(&mut o, l.mid, HORIZON + 6.0, 26.0, 9, false, false);
            for (i, x) in [40.0, 110.0, 290.0, 360.0].into_iter().enumerate() {
                let c = ["#ff5fa2", "#6ec3ff", "#4fd8b0", "#ffd23f"][i];
                let _ = write!(
                    o,
                    r##"<g class="w-sway" style="transform-origin:{x}px 176px"><rect x="{:.1}" y="110" width="3" height="66" fill="#fff"/><circle cx="{x}" cy="104" r="18" fill="{c}"/><path d="M{x} 104 m-12 0 a12 12 0 1 0 24 0 a8 8 0 1 0 -16 0 a4 4 0 1 0 8 0" stroke="#fff" stroke-width="3" fill="none"/></g>"##,
                    x - 1.5
                );
            }
            o.push_str(r##"<g><rect x="232" y="140" width="34" height="36" fill="#b9733f"/><path d="M226 142 L249 118 L272 142 Z" fill="#8a4f2a"/><path d="M228 140 L249 120 L270 140" stroke="#fff" stroke-width="4" fill="none"/><rect x="244" y="156" width="10" height="20" rx="5" fill="#ff8fc0"/><circle cx="238" cy="150" r="3" fill="#4fd8b0"/><circle cx="260" cy="150" r="3" fill="#ffd23f"/></g>"##);
        }
        "forest" => {
            ridge(&mut o, l.far, HORIZON - 6.0, 60.0, 7, true, false);
            for i in 0..9u32 {
                let x = i as f32 * 48.0 - 10.0 + rnd(i) * 14.0;
                if (150.0..250.0).contains(&x) {
                    continue;
                }
                tree(&mut o, x, HORIZON + 4.0, 1.1 + rnd(i + 9) * 0.5);
            }
            mushroom(&mut o, 60.0, HORIZON + 30.0, 1.1, "#e63946");
            mushroom(&mut o, 340.0, HORIZON + 26.0, 0.9, "#c9a7ff");
            for i in 0..12u32 {
                let _ = write!(
                    o,
                    r##"<circle class="w-firefly" style="--i:{}" cx="{:.1}" cy="{:.1}" r="2" fill="#d4ff7a"/>"##,
                    i % 6,
                    rnd(i + 300) * W,
                    110.0 + rnd(i + 400) * 90.0
                );
            }
        }
        "snow" => {
            ridge(&mut o, l.far, HORIZON - 4.0, 92.0, 11, true, true);
            ridge(&mut o, l.mid, HORIZON + 4.0, 50.0, 13, true, true);
            for i in 0..8u32 {
                let x = i as f32 * 54.0 + rnd(i) * 12.0;
                if (150.0..250.0).contains(&x) {
                    continue;
                }
                pine(
                    &mut o,
                    x,
                    HORIZON + 10.0 + rnd(i + 3) * 8.0,
                    1.0 + rnd(i + 5) * 0.5,
                    "#2f8f6b",
                    true,
                );
            }
            o.push_str(r##"<g transform="translate(330 196)"><circle r="12" fill="#fff"/><circle cy="-16" r="9" fill="#fff"/><circle cy="-28" r="7" fill="#fff"/><path d="M0 -28 L10 -26 L0 -24 Z" fill="#ff8a3d"/><rect x="-6" y="-42" width="12" height="9" fill="#2b2440"/><path d="M-9 -20 Q0 -15 9 -20" stroke="#e63946" stroke-width="3" fill="none"/></g>"##);
        }
        "tropical" => {
            o.push_str(r##"<rect y="150" width="400" height="30" fill="#29c2ff"/><path class="w-wave" d="M-40 156 q20 -6 40 0 t40 0 t40 0 t40 0 t40 0 t40 0 t40 0 t40 0 t40 0 t40 0 t40 0 t40 0" stroke="#fff" stroke-width="2" fill="none" opacity=".7"/>"##);
            ridge(&mut o, l.far, 156.0, 34.0, 17, false, false);
            palm(&mut o, 50.0, HORIZON + 12.0, 1.3, 0.6);
            palm(&mut o, 110.0, HORIZON + 4.0, 0.9, -0.4);
            palm(&mut o, 330.0, HORIZON + 14.0, 1.4, -0.7);
            o.push_str(r##"<g class="w-bob" style="--i:1"><path d="M250 158 L290 158 L284 168 L256 168 Z" fill="#ff8a3d"/><path d="M270 158 L270 132 L286 152 Z" fill="#fff"/></g>"##);
        }
        "galaxy" => {
            ridge(&mut o, l.far, HORIZON, 30.0, 19, true, false);
            for (i, x) in [60.0_f32, 330.0].into_iter().enumerate() {
                let _ = write!(
                    o,
                    r##"<g><rect x="{:.1}" y="96" width="14" height="80" fill="#cfd6ff"/><circle cx="{x:.1}" cy="92" r="16" fill="#cfd6ff"/><rect x="{:.1}" y="88" width="32" height="5" fill="#6ef0ff" class="w-blink"/><circle class="w-blink" style="--i:{i}" cx="{x:.1}" cy="120" r="3" fill="#ff8fc0"/></g>"##,
                    x - 7.0,
                    x - 16.0
                );
            }
            for i in 0..5u32 {
                let x = 20.0 + i as f32 * 90.0;
                let _ = write!(
                    o,
                    r##"<path d="M{x:.1} 176 L{:.1} 150 L{:.1} 176 Z" fill="#6ef0ff" opacity=".85"/>"##,
                    x + 6.0,
                    x + 12.0
                );
            }
        }
        "spooky" => {
            ridge(&mut o, l.far, HORIZON - 2.0, 40.0, 23, false, false);
            o.push_str(r##"<g><rect x="40" y="110" width="58" height="66" fill="#2b1f3f"/><path d="M34 112 L69 78 L104 112 Z" fill="#1b1230"/><rect x="74" y="74" width="16" height="40" fill="#2b1f3f"/><path d="M70 76 L82 56 L94 76 Z" fill="#1b1230"/><rect class="w-blink" x="50" y="124" width="10" height="12" fill="#ffb04a"/><rect x="78" y="124" width="10" height="12" fill="#ffb04a"/><rect class="w-blink" style="--i:3" x="79" y="88" width="6" height="9" fill="#ffb04a"/><rect x="62" y="150" width="14" height="26" fill="#120827"/></g>"##);
            for (i, x) in [300.0_f32, 345.0, 372.0].into_iter().enumerate() {
                let _ = write!(
                    o,
                    r##"<g class="w-bob" style="--i:{i}"><ellipse cx="{x:.1}" cy="190" rx="13" ry="10" fill="#ff8a3d"/><path d="M{:.1} 188 l4 -4 l4 4 Z M{:.1} 188 l4 -4 l4 4 Z" fill="#ffe27a"/><path d="M{:.1} 194 q6 4 12 0" stroke="#ffe27a" stroke-width="2" fill="none"/><rect x="{:.1}" y="178" width="3" height="5" fill="#4f7a2a"/></g>"##,
                    x - 9.0,
                    x + 1.0,
                    x - 6.0,
                    x - 1.5
                );
            }
            for i in 0..3u32 {
                let _ = write!(
                    o,
                    r##"<path class="w-bat" style="--i:{i}" d="M0 0 q6 -6 10 0 q4 -6 10 0 q-6 2 -10 6 q-4 -4 -10 -6 Z" fill="#120827" transform="translate({:.1} {:.1})"/>"##,
                    120.0 + i as f32 * 60.0,
                    50.0 + i as f32 * 18.0
                );
            }
        }
        "aqua" => {
            for i in 0..6 {
                let x = 40.0 + i as f32 * 70.0;
                let _ = write!(
                    o,
                    r##"<path class="w-ray" style="--i:{i}" d="M{x:.1} 0 L{:.1} 0 L{:.1} 200 L{:.1} 200 Z" fill="#fff" opacity=".08"/>"##,
                    x + 24.0,
                    x + 60.0,
                    x + 10.0
                );
            }
            ridge(&mut o, l.far, HORIZON - 2.0, 40.0, 29, false, false);
            for (i, x) in [40.0_f32, 90.0, 320.0, 370.0].into_iter().enumerate() {
                let c = ["#ff7aa2", "#ffa64d", "#c9a7ff", "#4fd8b0"][i];
                let _ = write!(
                    o,
                    r##"<g class="w-sway" style="transform-origin:{x:.0}px 190px"><path d="M{x:.1} 190 L{x:.1} 150 M{x:.1} 165 L{:.1} 150 M{x:.1} 172 L{:.1} 158" stroke="{c}" stroke-width="5" stroke-linecap="round" fill="none"/><circle cx="{x:.1}" cy="148" r="5" fill="{c}"/><circle cx="{:.1}" cy="148" r="4" fill="{c}"/></g>"##,
                    x - 12.0,
                    x + 10.0,
                    x - 12.0
                );
            }
            for (i, (x, y, c)) in [
                (120.0_f32, 80.0_f32, "#ffd23f"),
                (260.0, 110.0, "#ff7aa2"),
                (180.0, 50.0, "#4fd8b0"),
            ]
            .into_iter()
            .enumerate()
            {
                let _ = write!(
                    o,
                    r##"<g class="w-fish" style="--i:{i}"><g transform="translate({x} {y})"><ellipse rx="14" ry="8" fill="{c}"/><path d="M12 0 L22 -7 L22 7 Z" fill="{c}"/><circle cx="-7" cy="-2" r="2" fill="#1b1036"/><path d="M-2 -8 L4 -8 L2 8 L-4 8 Z" fill="#fff" opacity=".5"/></g></g>"##
                );
            }
            for i in 0..10u32 {
                let _ = write!(
                    o,
                    r##"<circle class="w-bubble" style="--i:{}" cx="{:.1}" cy="250" r="{:.1}" fill="none" stroke="#fff" stroke-width="1.5" opacity=".7"/>"##,
                    i % 7,
                    rnd(i + 500) * W,
                    2.0 + rnd(i + 600) * 4.0
                );
            }
        }
        _ => {}
    }
    // Ground, haze on the horizon, the railway.
    let _ = write!(
        o,
        r##"<rect y="{HORIZON}" width="400" height="{}" fill="url(#zm-ground-{id})"/><rect y="{}" width="400" height="20" fill="url(#zm-haze)"/>"##,
        300.0 - HORIZON,
        HORIZON - 20.0
    );
    railway(&mut o, &l, true);
    details(&mut o, id);
    o.push_str("</svg>");
    o
}

/// The hero who lives in each world.
fn resident(id: &str) -> &'static str {
    match id {
        "sugar" => "momo",
        "forest" => "lumi",
        "snow" => "bibi",
        "tropical" => "koko",
        "galaxy" => "tiko",
        "spooky" => "nox",
        "aqua" => "puff",
        _ => "zippy",
    }
}

/// Birds, the world's own little things, flowers in the foreground and its hero running
/// on the middle track.
fn details(o: &mut String, id: &str) {
    // Birds (or bats and fish elsewhere).
    if !matches!(id, "galaxy" | "aqua" | "spooky" | "forest") {
        for i in 0..4u32 {
            let (x, y) = (
                40.0 + i as f32 * 26.0,
                70.0 + (i % 2) as f32 * 10.0 + rnd(i + 900) * 12.0,
            );
            let _ = write!(
                o,
                r##"<path class="w-bird" style="--i:{i}" d="M{x:.1} {y:.1} q4 -5 8 0 q4 -5 8 0" stroke="#3a3450" stroke-width="1.8" fill="none" stroke-linecap="round"/>"##
            );
        }
    }
    match id {
        "city" => {
            // Billboard and two cars on the side streets.
            o.push_str(r##"<g><rect x="300" y="128" width="58" height="30" rx="3" fill="#2b2440"/><rect x="303" y="131" width="52" height="24" rx="2" fill="#ff5fa2" class="w-blink" style="--i:2"/><circle cx="316" cy="143" r="7" fill="#ffd23f"/><rect x="327" y="137" width="22" height="4" rx="2" fill="#fff"/><rect x="327" y="145" width="16" height="4" rx="2" fill="#fff" opacity=".8"/><rect x="310" y="158" width="3" height="18" fill="#2b2440"/><rect x="345" y="158" width="3" height="18" fill="#2b2440"/></g>"##);
            for (x, c, flip) in [(18.0_f32, "#6ec3ff", 1.0_f32), (352.0, "#ffc94d", -1.0)] {
                let _ = write!(
                    o,
                    r##"<g transform="translate({x} 250) scale({flip} 1)"><rect x="-20" y="-12" width="40" height="12" rx="4" fill="{c}"/><path d="M-12 -12 L-8 -21 L10 -21 L15 -12 Z" fill="{c}"/><path d="M-9 -13 L-6 -19 L1 -19 L1 -13 Z M4 -13 L4 -19 L9 -19 L12 -13 Z" fill="#bfe8ff"/><circle cx="-11" cy="0" r="5" fill="#22202c"/><circle cx="11" cy="0" r="5" fill="#22202c"/><circle cx="-11" cy="0" r="2" fill="#d9dde6"/><circle cx="11" cy="0" r="2" fill="#d9dde6"/><rect x="17" y="-9" width="4" height="3" fill="#fff1b0"/></g>"##
                );
            }
        }
        "sugar" => {
            for (i, (x, c)) in [
                (30.0_f32, "#4fd8b0"),
                (52.0, "#ffd23f"),
                (350.0, "#6ec3ff"),
                (372.0, "#ff5fa2"),
            ]
            .into_iter()
            .enumerate()
            {
                let _ = write!(
                    o,
                    r##"<g class="w-bob" style="--i:{i}"><path d="M{:.1} 262 Q{x:.1} 238 {:.1} 262 Z" fill="{c}"/><ellipse cx="{:.1}" cy="248" rx="3" ry="5" fill="#fff" opacity=".6"/></g>"##,
                    x - 11.0,
                    x + 11.0,
                    x - 4.0
                );
            }
        }
        "forest" => {
            o.push_str(r##"<ellipse cx="36" cy="258" rx="22" ry="14" fill="#7d8a8e"/><ellipse cx="30" cy="252" rx="8" ry="4" fill="#fff" opacity=".25"/><rect x="330" y="246" width="56" height="16" rx="8" fill="#6b4a2b"/><circle cx="386" cy="254" r="8" fill="#c9a26b"/><circle cx="386" cy="254" r="4" fill="none" stroke="#6b4a2b" stroke-width="1.5"/>"##);
        }
        "snow" => {
            o.push_str(r##"<g transform="translate(40 252) rotate(-8)"><rect x="-22" y="-10" width="44" height="8" rx="3" fill="#e63946"/><path d="M-24 2 L26 2 Q32 2 30 -6" stroke="#d9dde6" stroke-width="3" fill="none"/><path d="M-14 -2 L-14 2 M14 -2 L14 2" stroke="#d9dde6" stroke-width="3"/></g>"##);
        }
        "tropical" => {
            o.push_str(r##"<g class="w-crab" transform="translate(356 262)"><ellipse rx="12" ry="8" fill="#ff6b3d"/><circle cx="-5" cy="-9" r="2.5" fill="#fff"/><circle cx="5" cy="-9" r="2.5" fill="#fff"/><circle cx="-5" cy="-9" r="1.2" fill="#1b1036"/><circle cx="5" cy="-9" r="1.2" fill="#1b1036"/><path d="M-12 -2 q-8 -8 -4 -12 M12 -2 q8 -8 4 -12" stroke="#ff6b3d" stroke-width="4" fill="none" stroke-linecap="round"/></g>"##);
        }
        "galaxy" => {
            o.push_str(r##"<g class="w-ufo"><path d="M150 124 L136 176 L176 176 L162 124 Z" fill="#6ef0ff" opacity=".18"/><ellipse cx="156" cy="120" rx="24" ry="7" fill="#cfd6ff"/><ellipse cx="156" cy="114" rx="11" ry="8" fill="#6ef0ff" opacity=".85"/><circle class="w-blink" cx="142" cy="121" r="2" fill="#ff8fc0"/><circle cx="156" cy="123" r="2" fill="#ffd23f"/><circle class="w-blink" style="--i:2" cx="170" cy="121" r="2" fill="#4fd8b0"/></g>"##);
        }
        "spooky" => {
            o.push_str(r##"<g class="w-ghost"><path d="M330 110 q0 -22 18 -22 q18 0 18 22 l0 22 l-6 -6 l-6 6 l-6 -6 l-6 6 l-6 -6 l-6 6 Z" fill="#f4f0ff" opacity=".92"/><circle cx="342" cy="106" r="3" fill="#1b1036"/><circle cx="354" cy="106" r="3" fill="#1b1036"/><ellipse cx="348" cy="116" rx="3" ry="4" fill="#1b1036"/></g>"##);
        }
        "aqua" => {
            o.push_str(r##"<g transform="translate(40 254)"><rect x="-18" y="-10" width="36" height="20" rx="3" fill="#8b5a2b"/><path d="M-18 -10 Q0 -24 18 -10 Z" fill="#a8693a"/><rect x="-3" y="-8" width="6" height="8" fill="#ffc93d"/><circle cx="-8" cy="-14" r="2.5" fill="#ffd23f" class="w-twinkle"/><circle cx="6" cy="-16" r="2" fill="#fff" class="w-twinkle" style="--i:3"/></g><g class="w-jelly"><path d="M330 90 q0 -16 14 -16 q14 0 14 16 Z" fill="#ff9fd0" opacity=".85"/><path d="M334 90 q2 12 -2 20 M342 90 q2 14 -2 22 M350 90 q2 12 -2 20" stroke="#ff9fd0" stroke-width="2" fill="none" opacity=".8"/></g>"##);
        }
        _ => {}
    }
    // The world's hero running towards us on the middle track, with a shadow.
    if let Some(hero) = crate::art::hero(resident(id)) {
        let svg = crate::art::hero_svg(hero).replacen(
            "<svg class=\"hero-svg",
            "<svg x=\"172\" y=\"174\" width=\"56\" height=\"62\" class=\"hero-svg",
            1,
        );
        let _ = write!(
            o,
            r##"<ellipse cx="200" cy="236" rx="18" ry="4" fill="#000" opacity=".25"/><g data-anim="run">{svg}</g>"##
        );
    }
    // Grass, flowers and stones in the corners.
    let (grass, flower) = match id {
        "snow" => ("#cfe6ff", "#ffffff"),
        "galaxy" => ("#6ef0ff", "#ff8fc0"),
        "spooky" => ("#4a3b6b", "#ff8a3d"),
        "aqua" => ("#2fbf71", "#ff7aa2"),
        "sugar" => ("#ff8fc0", "#ffd23f"),
        _ => ("#3fae6a", "#ff5fa2"),
    };
    for (i, (x, flip)) in [(4.0_f32, 1.0_f32), (396.0, -1.0)].into_iter().enumerate() {
        let _ = write!(
            o,
            r##"<g class="w-sway" style="transform-origin:{x:.0}px 300px" transform="translate({x} 300) scale({flip} 1)"><path d="M0 0 Q4 -26 10 -34 Q8 -20 14 0 Z M10 0 Q16 -30 26 -40 Q20 -18 24 0 Z M20 0 Q30 -22 40 -26 Q30 -12 34 0 Z" fill="{grass}"/><circle cx="18" cy="-36" r="5" fill="{flower}"/><circle cx="18" cy="-36" r="2" fill="#ffd23f"/><circle cx="36" cy="-22" r="4" fill="{flower}" opacity=".9"/><circle cx="36" cy="-22" r="1.6" fill="#fff"/></g>"##
        );
        let _ = i;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_world_is_drawn() {
        for world in &crate::content::WORLDS {
            let svg = world_svg(world);
            assert!(
                svg.starts_with("<svg") && svg.ends_with("</svg>"),
                "{}",
                world.id
            );
            assert!(svg.contains(&format!("url(#zm-sky-{})", world.id)));
            assert!(!svg.contains("NaN"), "{}", world.id);
        }
        assert_eq!(sky_defs().matches("zm-sky-").count(), 8);
    }
}
