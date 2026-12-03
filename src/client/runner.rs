//! The playable demo, drawn on a canvas: a pseudo-3D track seen from behind the hero,
//! swipes, arrow keys and the touch pad to play, the best score kept in the browser.

use std::cell::RefCell;
use std::f64::consts::TAU;
use std::rc::Rc;

use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{CanvasRenderingContext2d as Ctx2d, HtmlCanvasElement, HtmlElement};

use super::world3d::{View, World3D};
use super::{all_in, on, on_passive, random, reduced_motion, request_frame, storage, window};
use crate::content::{HEROES, Species, WORLDS};
use crate::game::{Action, Event, Game, HORIZON, Kind, State};

const BEST_KEY: &str = "zoomora-best";
const HERO_KEY: &str = "zoomora-hero";
/// The camera, in metres behind the hero.
const CAM: f64 = 5.5;
/// Width of a lane, in metres.
const LANE_M: f64 = 2.6;

struct Theme {
    world: usize,
    sky: (&'static str, &'static str),
    sun: &'static str,
    hills: &'static str,
    ground: (&'static str, &'static str),
    road: (&'static str, &'static str),
    line: &'static str,
    train: (&'static str, &'static str),
}

const THEMES: [Theme; 4] = [
    Theme {
        world: 0,
        sky: ("#6ec3ff", "#ffd6f5"),
        sun: "#ffd23f",
        hills: "#7b6fd6",
        ground: ("#9be7c4", "#7fd8b0"),
        road: ("#5b4f8f", "#51467f"),
        line: "#ffffff",
        train: ("#ff5fa2", "#c93d7d"),
    },
    Theme {
        world: 1,
        sky: ("#ff9fd0", "#fff2b8"),
        sun: "#ffffff",
        hills: "#ff7ab8",
        ground: ("#ffd1e8", "#ffbedd"),
        road: ("#9c5f3c", "#8a5232"),
        line: "#fff7d6",
        train: ("#6ec3ff", "#3d8fd1"),
    },
    Theme {
        world: 2,
        sky: ("#2d1b69", "#7b5cff"),
        sun: "#c9f7ff",
        hills: "#1f5a45",
        ground: ("#2e7d5b", "#286d4f"),
        road: ("#4a3b2a", "#3f3224"),
        line: "#b8ffda",
        train: ("#ffd23f", "#d4a514"),
    },
    Theme {
        world: 3,
        sky: ("#9fdcff", "#f4fbff"),
        sun: "#ffffff",
        hills: "#cfe6ff",
        ground: ("#f2f9ff", "#e3f1ff"),
        road: ("#9fb9d6", "#93aecb"),
        line: "#ffffff",
        train: ("#e63946", "#b52a36"),
    },
];

struct Particle {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    life: f64,
    color: &'static str,
}

struct Runner {
    game: Game,
    root: HtmlElement,
    canvas: HtmlCanvasElement,
    ctx: Option<Ctx2d>,
    /// The 3D view (WebGL 2), when the browser has it.
    deep: Option<(paquets::scene::Renderer, World3D)>,
    hero: usize,
    best: u32,
    shown: (u32, u32),
    visible: bool,
    last: Option<f64>,
    particles: Vec<Particle>,
    shake: f64,
    flash: f64,
    touch: Option<(i32, i32)>,
    /// Seconds left before the run starts (3, 2, 1, go).
    countdown: f32,
    fast: bool,
}

pub fn start(el: &web_sys::Element) {
    let Ok(root) = el.clone().dyn_into::<HtmlElement>() else {
        return;
    };
    let node: web_sys::Node = root.clone().into();
    let Some(canvas) = all_in(&node, ".runner__canvas")
        .into_iter()
        .next()
        .and_then(|c| c.dyn_into::<HtmlCanvasElement>().ok())
    else {
        return;
    };
    let hero_saved = storage()
        .and_then(|s| s.get_item(HERO_KEY).ok().flatten())
        .and_then(|v| v.parse::<usize>().ok())
        .filter(|h| *h < HEROES.len())
        .unwrap_or(0);
    // 3D with WebGL 2, else the flat canvas.
    let canvas_el: web_sys::Element = canvas.clone().into();
    let deep = paquets::scene::Renderer::new(&canvas_el)
        .ok()
        .map(|mut renderer| {
            renderer.set_pixel_ratio(window().device_pixel_ratio().clamp(1.0, 2.0));
            renderer.tone_mapping = paquets::scene::ToneMapping::AcesFilmic;
            renderer.tone_mapping_exposure = 1.12;
            renderer.set_clear_color(0x000000, 0.0);
            (renderer, World3D::new(0, hero_saved, View::Chase))
        });
    let ctx = if deep.is_some() {
        let _ = root.class_list().add_1("is-3d");
        None
    } else {
        canvas
            .get_context("2d")
            .ok()
            .flatten()
            .and_then(|c| c.dyn_into::<Ctx2d>().ok())
    };
    if deep.is_none() && ctx.is_none() {
        return;
    }
    let best = storage()
        .and_then(|s| s.get_item(BEST_KEY).ok().flatten())
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    let hero = hero_saved;
    let seed = (random() * 1e15) as u64;
    let runner = Rc::new(RefCell::new(Runner {
        game: Game::new(seed),
        root: root.clone(),
        canvas: canvas.clone(),
        ctx,
        deep,
        hero,
        best,
        shown: (u32::MAX, u32::MAX),
        visible: true,
        last: None,
        particles: Vec::new(),
        shake: 0.0,
        flash: 0.0,
        touch: None,
        countdown: 0.0,
        fast: false,
    }));
    {
        let mut r = runner.borrow_mut();
        r.set_hud("best", best);
        r.pick(hero);
        r.resize();
    }

    // Start and replay.
    for button in all_in(&node, ".runner__start") {
        let r = runner.clone();
        on(&button, "click", move |_: web_sys::Event| {
            r.borrow_mut().begin()
        });
    }
    // The touch pad.
    for key in all_in(&node, ".runner__key") {
        let r = runner.clone();
        let act = key.get_attribute("data-act").unwrap_or_default();
        on(&key, "click", move |_: web_sys::Event| {
            let mut r = r.borrow_mut();
            if r.game.state != State::Running {
                r.begin();
                return;
            }
            if let Some(action) = action_of(&act) {
                r.game.input(action);
            }
        });
    }
    // The heroes.
    for chip in all_in(&node, ".runner__hero") {
        let r = runner.clone();
        let index: usize = chip
            .get_attribute("data-hero")
            .and_then(|v| v.parse().ok())
            .unwrap_or(0);
        on(&chip, "click", move |_: web_sys::Event| {
            r.borrow_mut().pick(index);
            if let Some(s) = storage() {
                let _ = s.set_item(HERO_KEY, &index.to_string());
            }
        });
    }
    // Swipes on the canvas (and a tap to jump).
    let r = runner.clone();
    on_passive(&canvas, "pointerdown", move |e: web_sys::PointerEvent| {
        r.borrow_mut().touch = Some((e.client_x(), e.client_y()));
    });
    // A swipe acts as soon as the finger has moved enough, without waiting for it to
    // leave the screen.
    let r = runner.clone();
    on_passive(&canvas, "pointermove", move |e: web_sys::PointerEvent| {
        let mut r = r.borrow_mut();
        let Some((x0, y0)) = r.touch else {
            return;
        };
        let (dx, dy) = (e.client_x() - x0, e.client_y() - y0);
        if dx.abs().max(dy.abs()) < 24 || r.game.state != State::Running {
            return;
        }
        r.touch = None;
        let action = if dx.abs() > dy.abs() {
            if dx > 0 { Action::Right } else { Action::Left }
        } else if dy > 0 {
            Action::Slide
        } else {
            Action::Jump
        };
        r.game.input(action);
    });
    let r = runner.clone();
    on_passive(&canvas, "pointerup", move |_: web_sys::PointerEvent| {
        let mut r = r.borrow_mut();
        // A tap: start, or jump.
        if r.touch.take().is_none() {
            return;
        }
        if r.game.state != State::Running {
            r.begin();
        } else {
            r.game.input(Action::Jump);
        }
    });
    // The keyboard, while the demo is on screen.
    let r = runner.clone();
    on(&window(), "keydown", move |e: web_sys::KeyboardEvent| {
        let mut r = r.borrow_mut();
        if !r.visible {
            return;
        }
        let action = match e.key().as_str() {
            "ArrowLeft" | "a" | "q" => Some(Action::Left),
            "ArrowRight" | "d" => Some(Action::Right),
            "ArrowUp" | "w" | "z" | " " => Some(Action::Jump),
            "ArrowDown" | "s" => Some(Action::Slide),
            "Enter" if r.game.state != State::Running => {
                r.begin();
                None
            }
            _ => None,
        };
        if let Some(action) = action
            && r.game.state == State::Running
        {
            e.prevent_default();
            r.game.input(action);
        }
    });
    // Pauses off screen.
    let r = runner.clone();
    let callback = Closure::<dyn FnMut(js_sys::Array)>::new(move |entries: js_sys::Array| {
        for entry in entries.iter() {
            if let Ok(entry) = entry.dyn_into::<web_sys::IntersectionObserverEntry>() {
                let mut r = r.borrow_mut();
                r.visible = entry.is_intersecting();
                r.last = None;
            }
        }
    });
    if let Ok(io) = web_sys::IntersectionObserver::new(callback.as_ref().unchecked_ref()) {
        io.observe(&root);
    }
    callback.forget();
    let r = runner.clone();
    on_passive(&window(), "resize", move |_: web_sys::Event| {
        r.borrow_mut().resize()
    });

    let calm = reduced_motion();
    request_frame(move |now| {
        let mut r = runner.borrow_mut();
        if r.visible {
            let dt = r.last.map_or(0.0, |last| ((now - last) / 1000.0).min(0.05));
            r.last = Some(now);
            r.frame(dt, calm);
        }
        true
    });
}

fn action_of(name: &str) -> Option<Action> {
    match name {
        "left" => Some(Action::Left),
        "right" => Some(Action::Right),
        "jump" => Some(Action::Jump),
        "slide" => Some(Action::Slide),
        _ => None,
    }
}

impl Runner {
    fn set_hud(&self, key: &str, value: u32) {
        let node: web_sys::Node = self.root.clone().into();
        for el in all_in(&node, &format!("[data-hud=\"{key}\"]")) {
            el.set_text_content(Some(&value.to_string()));
        }
    }

    fn pick(&mut self, index: usize) {
        self.hero = index;
        if let Some((_, w)) = &mut self.deep {
            w.set_hero(index);
        }
        let node: web_sys::Node = self.root.clone().into();
        for chip in all_in(&node, ".runner__hero") {
            let on = chip.get_attribute("data-hero").as_deref() == Some(&index.to_string());
            let _ = chip.set_attribute("aria-checked", if on { "true" } else { "false" });
        }
    }

    fn resize(&mut self) {
        let dpr = window().device_pixel_ratio().clamp(1.0, 2.5);
        let w = f64::from(self.canvas.client_width()).max(200.0);
        let h = f64::from(self.canvas.client_height()).max(260.0);
        if let Some(ctx) = &self.ctx {
            self.canvas.set_width((w * dpr) as u32);
            self.canvas.set_height((h * dpr) as u32);
            let _ = ctx.set_transform(dpr, 0.0, 0.0, dpr, 0.0, 0.0);
        }
    }

    fn begin(&mut self) {
        if self.countdown > 0.0 {
            return;
        }
        if self.game.state == State::Over {
            // Back to the start line, the hero waiting.
            let seed = (random() * 1e15) as u64;
            self.game = Game::new(seed);
        }
        self.countdown = 2.2;
        self.particles.clear();
        self.shown = (u32::MAX, u32::MAX);
        let _ = self.root.class_list().add_1("is-playing");
        let _ = self.root.class_list().remove_1("is-over");
    }

    /// The countdown in the middle of the screen.
    fn count(&self, label: &str) {
        let node: web_sys::Node = self.root.clone().into();
        for el in all_in(&node, ".runner__count") {
            if el.text_content().as_deref() != Some(label) {
                el.set_text_content(Some(label));
                let _ = el.class_list().remove_1("is-pop");
                let _ = el.offset_width();
                if !label.is_empty() {
                    let _ = el.class_list().add_1("is-pop");
                }
            }
        }
    }

    /// "+1 💎" rising from the lane where a gem was picked up.
    fn pop(&self, lane: i32) {
        let node: web_sys::Node = self.root.clone().into();
        let Some(layer) = all_in(&node, ".runner__pops").into_iter().next() else {
            return;
        };
        let Ok(el) = super::document().create_element("span") else {
            return;
        };
        el.set_class_name("runner__pop");
        el.set_text_content(Some("+1 💎"));
        let _ = el.set_attribute("style", &format!("--x:{}%", 50 + lane * 22));
        let _ = layer.append_child(&el);
        super::later(800, move || el.remove());
    }

    fn banner(&mut self, world: usize) {
        let index = if let Some((_, w)) = &mut self.deep {
            w.set_theme(world % WORLDS.len());
            let _ = self
                .root
                .set_attribute("data-world", WORLDS[world % WORLDS.len()].id);
            world % WORLDS.len()
        } else {
            THEMES[world % THEMES.len()].world
        };
        let node: web_sys::Node = self.root.clone().into();
        for el in all_in(&node, ".runner__world") {
            el.set_text_content(Some(&format!(
                "{} {}",
                WORLDS[index].emoji, WORLDS[index].name
            )));
            let _ = el.class_list().remove_1("is-shown");
            let _ = el.offset_width();
            let _ = el.class_list().add_1("is-shown");
        }
    }

    fn frame(&mut self, dt: f64, calm: bool) {
        if self.countdown > 0.0 {
            self.countdown -= dt as f32;
            let label = match self.countdown {
                c if c > 1.6 => "3",
                c if c > 1.0 => "2",
                c if c > 0.4 => "1",
                c if c > 0.0 => "GO!",
                _ => "",
            };
            self.count(label);
            if self.countdown <= 0.0 {
                self.countdown = 0.0;
                self.game.start();
                self.banner(0);
            }
        }
        let before = self.game.state;
        let events = self.game.step(dt as f32);
        for event in events {
            match event {
                Event::Coin { lane } => {
                    let lift = if self.game.jumping() {
                        1.2 + self.game.y
                    } else {
                        1.4
                    };
                    if let Some((_, w)) = &mut self.deep {
                        w.burst(lane, lift);
                    }
                    self.pop(lane);
                    let (w, h) = self.size();
                    let x = w / 2.0 + f64::from(lane) * self.lane_px(w);
                    for i in 0..8 {
                        let a = f64::from(i) / 8.0 * TAU;
                        self.particles.push(Particle {
                            x,
                            y: h * 0.78,
                            vx: a.cos() * 140.0,
                            vy: a.sin() * 140.0 - 60.0,
                            life: 0.5,
                            color: if i % 2 == 0 { "#ffd23f" } else { "#ffffff" },
                        });
                    }
                }
                Event::Crash => {
                    self.shake = if calm { 0.0 } else { 0.4 };
                    if let Some((_, w)) = &mut self.deep
                        && !calm
                    {
                        w.shake();
                    }
                    self.flash = 0.3;
                    // A short buzz on phones that can.
                    let navigator = window().navigator();
                    if let Ok(vibrate) = js_sys::Reflect::get(&navigator, &"vibrate".into())
                        && let Some(vibrate) = vibrate.dyn_ref::<js_sys::Function>()
                    {
                        let _ = vibrate.call1(&navigator, &JsValue::from_f64(90.0));
                    }
                    let _ = self.root.class_list().add_1("is-hit");
                    let root = self.root.clone();
                    super::later(400, move || {
                        let _ = root.class_list().remove_1("is-hit");
                    });
                    let score = self.game.score();
                    if score > self.best {
                        self.best = score;
                        self.set_hud("best", score);
                        if let Some(s) = storage() {
                            let _ = s.set_item(BEST_KEY, &score.to_string());
                        }
                    }
                }
                Event::World(world) => self.banner(world),
            }
        }
        if before == State::Running && self.game.state == State::Over {
            let _ = self.root.class_list().remove_1("is-playing");
            let _ = self.root.class_list().add_1("is-over");
            let node: web_sys::Node = self.root.clone().into();
            let again = self.root.get_attribute("data-again").unwrap_or_default();
            let over = self.root.get_attribute("data-over").unwrap_or_default();
            for el in all_in(&node, ".runner__start-text") {
                el.set_text_content(Some(&format!("{over} · {again}")));
            }
        }
        let fast = self.game.state == State::Running && self.game.speed > 20.0;
        if fast != self.fast {
            self.fast = fast;
            let _ = self.root.class_list().toggle_with_force("is-fast", fast);
        }
        let shown = (self.game.score(), self.game.coins);
        if shown != self.shown {
            self.shown = shown;
            self.set_hud("score", shown.0);
            self.set_hud("coins", shown.1);
        }
        for p in &mut self.particles {
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.vy += 420.0 * dt;
            p.life -= dt;
        }
        self.particles.retain(|p| p.life > 0.0);
        self.shake = (self.shake - dt).max(0.0);
        self.flash = (self.flash - dt).max(0.0);
        if let Some((renderer, world)) = &mut self.deep {
            world.update(&self.game, self.game.time, dt as f32);
            renderer.render(&world.scene, &world.camera);
        } else {
            self.draw();
        }
    }

    fn size(&self) -> (f64, f64) {
        (
            f64::from(self.canvas.client_width()).max(200.0),
            f64::from(self.canvas.client_height()).max(260.0),
        )
    }

    fn lane_px(&self, w: f64) -> f64 {
        w * 0.3
    }

    /// Screen position and scale of a point `z` metres ahead, `x` lanes aside.
    fn project(&self, x: f64, z: f64) -> (f64, f64, f64) {
        let (w, h) = self.size();
        let horizon = h * 0.34;
        let ground = h * 0.86;
        let s = CAM / (z + CAM).max(0.3);
        (
            w / 2.0 + x * self.lane_px(w) * s,
            horizon + (ground - horizon) * s,
            s,
        )
    }

    fn draw(&self) {
        let Some(ctx) = self.ctx.as_ref() else {
            return;
        };
        let (w, h) = self.size();
        let theme = &THEMES[self.game.world % THEMES.len()];
        let t = f64::from(self.game.time);
        let dist = f64::from(self.game.distance);
        ctx.save();
        if self.shake > 0.0 {
            let k = self.shake * 30.0;
            ctx.translate((random() - 0.5) * k, (random() - 0.5) * k)
                .ok();
        }
        let horizon = h * 0.34;
        // Sky.
        let sky = ctx.create_linear_gradient(0.0, 0.0, 0.0, horizon);
        let _ = sky.add_color_stop(0.0, theme.sky.0);
        let _ = sky.add_color_stop(1.0, theme.sky.1);
        ctx.set_fill_style_canvas_gradient(&sky);
        ctx.fill_rect(-20.0, -20.0, w + 40.0, horizon + 21.0);
        // Sun with rays.
        let (sx, sy, sr) = (w * 0.76, horizon * 0.42, w * 0.075);
        ctx.set_fill_style_str(theme.sun);
        ctx.set_global_alpha(0.25);
        circle(ctx, sx, sy, sr * (1.6 + 0.12 * (t * 2.0).sin()));
        ctx.set_global_alpha(1.0);
        circle(ctx, sx, sy, sr);
        // Clouds drifting.
        ctx.set_fill_style_str("#ffffff");
        ctx.set_global_alpha(0.85);
        for i in 0..3 {
            let fi = f64::from(i);
            let cx = ((fi * 0.37 + t * 0.02 * (1.0 + fi * 0.3)) % 1.3 - 0.15) * w;
            let cy = horizon * (0.25 + 0.2 * fi);
            let r = w * 0.04;
            circle(ctx, cx, cy, r);
            circle(ctx, cx + r * 1.1, cy - r * 0.4, r * 1.2);
            circle(ctx, cx + r * 2.2, cy, r * 0.9);
        }
        ctx.set_global_alpha(1.0);
        // Hills (or buildings) on the horizon.
        ctx.set_fill_style_str(theme.hills);
        ctx.begin_path();
        ctx.move_to(-10.0, horizon + 1.0);
        let steps = 12;
        for i in 0..=steps {
            let fi = f64::from(i);
            let x = fi / f64::from(steps) * (w + 20.0) - 10.0;
            let bump = ((fi * 1.7 + theme.world as f64).sin() * 0.5 + 0.5) * horizon * 0.22
                + horizon * 0.06;
            if theme.world == 0 {
                ctx.line_to(x, horizon - bump);
                ctx.line_to(x + w / f64::from(steps) * 0.8, horizon - bump);
            } else {
                ctx.quadratic_curve_to(
                    x - w / f64::from(steps) * 0.5,
                    horizon - bump * 1.4,
                    x,
                    horizon - bump * 0.5,
                );
            }
        }
        ctx.line_to(w + 10.0, horizon + 1.0);
        ctx.close_path();
        ctx.fill();
        // Ground.
        ctx.set_fill_style_str(theme.ground.0);
        ctx.fill_rect(-20.0, horizon, w + 40.0, h - horizon + 20.0);
        // Speed bands across the ground and the road.
        let band = 7.0;
        let mut z = -(dist % (band * 2.0));
        while z < f64::from(HORIZON) {
            let (_, y1, _) = self.project(0.0, z.max(-2.0));
            let (_, y2, _) = self.project(0.0, (z + band).max(-2.0));
            ctx.set_fill_style_str(theme.ground.1);
            ctx.fill_rect(-20.0, y2, w + 40.0, y1 - y2);
            z += band * 2.0;
        }
        // The road.
        self.quad(-1.6, 1.6, -3.0, f64::from(HORIZON), theme.road.0);
        let mut z = -(dist % (band * 2.0));
        while z < f64::from(HORIZON) {
            self.quad(-1.6, 1.6, z.max(-3.0), z + band, theme.road.1);
            z += band * 2.0;
        }
        // Rails at the edges and dashed lane lines.
        for edge in [-1.6, 1.6] {
            self.quad(
                edge - 0.05,
                edge + 0.05,
                -3.0,
                f64::from(HORIZON),
                "rgba(255,255,255,.55)",
            );
        }
        let dash = 4.0;
        let mut z = -(dist % (dash * 2.0));
        while z < f64::from(HORIZON) {
            for lane in [-0.5, 0.5] {
                self.quad(lane - 0.04, lane + 0.04, z.max(-3.0), z + dash, theme.line);
            }
            z += dash * 2.0;
        }
        // Things, far to near, the hero in between.
        let mut things: Vec<_> = self.game.things.iter().filter(|t| !t.taken).collect();
        things.sort_by(|a, b| b.z.total_cmp(&a.z));
        for thing in things.iter().filter(|t| t.z >= 0.0) {
            self.thing(thing, theme, t);
        }
        self.hero(t);
        for thing in things.iter().filter(|t| t.z < 0.0) {
            self.thing(thing, theme, t);
        }
        // Particles.
        for p in &self.particles {
            ctx.set_global_alpha((p.life * 2.0).min(1.0));
            ctx.set_fill_style_str(p.color);
            circle(ctx, p.x, p.y, 4.0);
        }
        ctx.set_global_alpha(1.0);
        // Speed lines when fast.
        let speed = f64::from(self.game.speed);
        if self.game.state == State::Running && speed > 20.0 {
            ctx.set_stroke_style_str("rgba(255,255,255,.55)");
            ctx.set_line_width(2.0);
            for i in 0..6 {
                let fi = f64::from(i);
                let y = h * (0.4 + 0.09 * fi);
                let x = ((t * 3.0 + fi * 0.37) % 1.0) * w * 0.22;
                let side = if i % 2 == 0 { x } else { w - x };
                ctx.begin_path();
                ctx.move_to(side, y);
                ctx.line_to(side + if i % 2 == 0 { 30.0 } else { -30.0 }, y);
                ctx.stroke();
            }
        }
        ctx.restore();
        if self.flash > 0.0 {
            ctx.set_fill_style_str(&format!("rgba(255,95,162,{:.2})", self.flash));
            ctx.fill_rect(0.0, 0.0, w, h);
        }
        if self.game.state == State::Ready {
            // A gentle veil behind the start button.
            ctx.set_fill_style_str("rgba(27,16,54,.25)");
            ctx.fill_rect(0.0, 0.0, w, h);
        }
    }

    /// A strip of the track between lanes `x1`–`x2` and depths `z1`–`z2`.
    fn quad(&self, x1: f64, x2: f64, z1: f64, z2: f64, color: &str) {
        let Some(ctx) = self.ctx.as_ref() else {
            return;
        };
        let (ax, ay, _) = self.project(x1, z1);
        let (bx, by, _) = self.project(x2, z1);
        let (cx, cy, _) = self.project(x2, z2);
        let (dx, dy, _) = self.project(x1, z2);
        ctx.set_fill_style_str(color);
        ctx.begin_path();
        ctx.move_to(ax, ay);
        ctx.line_to(bx, by);
        ctx.line_to(cx, cy);
        ctx.line_to(dx, dy);
        ctx.close_path();
        ctx.fill();
    }

    fn metres(&self, s: f64) -> f64 {
        let (w, _) = self.size();
        self.lane_px(w) / LANE_M * s
    }

    fn thing(&self, thing: &crate::game::Thing, theme: &Theme, t: f64) {
        let Some(ctx) = self.ctx.as_ref() else {
            return;
        };
        let lane = f64::from(thing.lane);
        let z = f64::from(thing.z);
        let (x, y, s) = self.project(lane, z);
        if s < 0.02 {
            return;
        }
        let m = self.metres(s);
        let half = self.lane_px(self.size().0) * s * 0.42;
        match thing.kind {
            Kind::Coin => {
                let over_barrier = self.game.things.iter().any(|o| {
                    o.kind == Kind::Barrier && o.lane == thing.lane && (o.z - thing.z).abs() < 0.5
                });
                let lift = if over_barrier { 2.0 } else { 0.9 };
                let r = (0.45 * m).max(1.5);
                let squeeze = ((t * 7.0 + z).cos()).abs().max(0.15);
                let cy = y - lift * m - (t * 6.0 + z).sin() * 0.1 * m;
                ctx.set_fill_style_str("#e0a400");
                ellipse(ctx, x, cy, r * squeeze, r);
                ctx.set_fill_style_str("#ffd23f");
                ellipse(ctx, x, cy, r * squeeze * 0.75, r * 0.75);
            }
            Kind::Barrier => {
                // A bouncy log with two coloured rings.
                let cy = y - 0.45 * m;
                ctx.set_fill_style_str("#c98b52");
                ctx.fill_rect(x - half, cy - 0.42 * m, half * 2.0, 0.84 * m);
                ctx.set_fill_style_str("#f1c48a");
                ellipse(ctx, x - half, cy, 0.18 * m, 0.42 * m);
                ellipse(ctx, x + half, cy, 0.18 * m, 0.42 * m);
                ctx.set_fill_style_str("#ff5fa2");
                ctx.fill_rect(x - half * 0.5, cy - 0.44 * m, half * 0.14, 0.88 * m);
                ctx.set_fill_style_str("#4fd8b0");
                ctx.fill_rect(x + half * 0.36, cy - 0.44 * m, half * 0.14, 0.88 * m);
            }
            Kind::Bar => {
                // Two glowing posts holding rainbow bubbles: slide under them.
                ctx.set_fill_style_str("#fff4fb");
                ctx.fill_rect(x - half, y - 2.1 * m, half * 0.12, 2.1 * m);
                ctx.fill_rect(x + half * 0.88, y - 2.1 * m, half * 0.12, 2.1 * m);
                let colors = [
                    "#ff5fa2", "#ff8a3d", "#ffd23f", "#4fd8b0", "#6ec3ff", "#c9a7ff",
                ];
                for (i, c) in colors.iter().enumerate() {
                    ctx.set_fill_style_str(c);
                    let bx = x - half * 0.75 + f64::from(i as u8) * half * 0.3;
                    circle(ctx, bx, y - 1.58 * m, (0.2 * m).max(1.0));
                }
            }
            Kind::Train => {
                // A giant caterpillar: round segments, the head in front.
                let len = f64::from(thing.kind.length());
                for i in (0..5).rev() {
                    let seg = f64::from(i) * (len - 2.2) / 4.0 + 1.2;
                    let (sx, sy, ss) = self.project(lane, z + seg);
                    let sm = self.metres(ss);
                    let r = (if i == 0 { 1.25 } else { 1.12 }) * sm;
                    ctx.set_fill_style_str(if i % 2 == 0 {
                        theme.train.0
                    } else {
                        theme.train.1
                    });
                    circle(ctx, sx, sy - r - 0.25 * sm, r);
                }
                let r = 1.25 * m;
                let hy = y - r - 0.25 * m;
                for side in [-1.0, 1.0] {
                    ctx.set_fill_style_str("#ffffff");
                    circle(ctx, x + side * 0.42 * m, hy - 0.3 * m, 0.3 * m);
                    ctx.set_fill_style_str("#2b2440");
                    circle(ctx, x + side * 0.4 * m, hy - 0.28 * m, 0.15 * m);
                }
            }
        }
    }

    fn hero(&self, t: f64) {
        let Some(ctx) = self.ctx.as_ref() else {
            return;
        };
        let hero = &HEROES[self.hero];
        let (body, belly, _) = hero.colors;
        let (x, ground, s) = self.project(f64::from(self.game.x), 0.0);
        let m = self.metres(s);
        let jump = f64::from(self.game.y) * m;
        let sliding = self.game.slide > 0.0;
        let running = self.game.state == State::Running;
        let over = self.game.state == State::Over;
        let bob = if running && !self.game.jumping() {
            (t * 18.0).sin().abs() * 0.12 * m
        } else {
            0.0
        };
        let r = 0.75 * m;
        // Shadow.
        ctx.set_fill_style_str("rgba(27,16,54,.25)");
        let shrink = 1.0 / (1.0 + f64::from(self.game.y) * 0.4);
        ellipse(
            ctx,
            x,
            ground - 0.05 * m,
            r * 1.1 * shrink,
            r * 0.25 * shrink,
        );
        ctx.save();
        let cy = ground - jump - bob - r * if sliding { 0.6 } else { 1.15 };
        ctx.translate(x, cy).ok();
        if sliding {
            ctx.scale(1.3, 0.62).ok();
        }
        if over {
            ctx.rotate(0.35).ok();
        } else if self.game.jumping() {
            ctx.rotate(-(f64::from(self.game.y) * 0.08).min(0.3)).ok();
        }
        // Feet.
        let step = if running { (t * 18.0).sin() } else { 0.0 };
        ctx.set_fill_style_str(&crate::art::darker(body));
        ellipse(
            ctx,
            -r * 0.4,
            r * 0.95 + step * r * 0.12,
            r * 0.28,
            r * 0.18,
        );
        ellipse(ctx, r * 0.4, r * 0.95 - step * r * 0.12, r * 0.28, r * 0.18);
        // Ears and the like, behind the body.
        ctx.set_fill_style_str(body);
        match hero.species {
            Species::Fox | Species::Cat | Species::Night => {
                for side in [-1.0, 1.0] {
                    ctx.begin_path();
                    ctx.move_to(side * r * 0.75, -r * 0.35);
                    ctx.line_to(side * r * 0.6, -r * 1.35);
                    ctx.line_to(side * r * 0.1, -r * 0.75);
                    ctx.close_path();
                    ctx.fill();
                }
            }
            Species::Rabbit => {
                for side in [-1.0, 1.0] {
                    ctx.begin_path();
                    let _ = ctx.ellipse(
                        side * r * 0.35,
                        -r * 1.25,
                        r * 0.2,
                        r * 0.6,
                        side * 0.2,
                        0.0,
                        TAU,
                    );
                    ctx.fill();
                }
            }
            Species::Panda => {
                ctx.set_fill_style_str("#2b2440");
                circle(ctx, -r * 0.7, -r * 0.7, r * 0.3);
                circle(ctx, r * 0.7, -r * 0.7, r * 0.3);
            }
            Species::Robot => {
                ctx.set_fill_style_str("#2b2440");
                ctx.fill_rect(-r * 0.04, -r * 1.45, r * 0.08, r * 0.5);
                ctx.set_fill_style_str(if (t * 4.0).sin() > 0.0 {
                    "#00e5ff"
                } else {
                    "#ff5fa2"
                });
                circle(ctx, 0.0, -r * 1.5, r * 0.14);
            }
            Species::Monster => {
                ctx.set_fill_style_str(hero.colors.2);
                for side in [-1.0, 1.0] {
                    ctx.begin_path();
                    ctx.move_to(side * r * 0.55, -r * 0.6);
                    ctx.line_to(side * r * 0.4, -r * 1.2);
                    ctx.line_to(side * r * 0.15, -r * 0.75);
                    ctx.close_path();
                    ctx.fill();
                }
            }
            Species::Magic => {
                ctx.set_fill_style_str("rgba(255,255,255,.6)");
                for side in [-1.0, 1.0] {
                    ctx.begin_path();
                    let flap = (t * 14.0).sin() * 0.3;
                    let _ = ctx.ellipse(
                        side * r * 1.05,
                        -r * 0.2,
                        r * 0.45,
                        r * 0.25,
                        side * (0.5 + flap),
                        0.0,
                        TAU,
                    );
                    ctx.fill();
                }
            }
        }
        // Body and belly.
        ctx.set_fill_style_str(body);
        circle(ctx, 0.0, 0.0, r);
        ctx.set_fill_style_str(belly);
        ellipse(ctx, 0.0, r * 0.35, r * 0.6, r * 0.45);
        // Face, seen from behind a little: two eyes peeking.
        ctx.set_fill_style_str("#2b2440");
        if over {
            ctx.set_stroke_style_str("#2b2440");
            ctx.set_line_width((r * 0.08).max(1.0));
            for side in [-1.0, 1.0] {
                let ex = side * r * 0.35;
                ctx.begin_path();
                ctx.move_to(ex - r * 0.1, -r * 0.25);
                ctx.line_to(ex + r * 0.1, -r * 0.05);
                ctx.move_to(ex + r * 0.1, -r * 0.25);
                ctx.line_to(ex - r * 0.1, -r * 0.05);
                ctx.stroke();
            }
        } else {
            let blink = if (t * 0.7).fract() < 0.04 { 0.15 } else { 1.0 };
            ellipse(ctx, -r * 0.35, -r * 0.15, r * 0.13, r * 0.17 * blink);
            ellipse(ctx, r * 0.35, -r * 0.15, r * 0.13, r * 0.17 * blink);
        }
        ctx.set_fill_style_str("rgba(255,122,162,.6)");
        ellipse(ctx, -r * 0.62, r * 0.08, r * 0.14, r * 0.08);
        ellipse(ctx, r * 0.62, r * 0.08, r * 0.14, r * 0.08);
        ctx.restore();
    }
}

fn circle(ctx: &Ctx2d, x: f64, y: f64, r: f64) {
    ctx.begin_path();
    let _ = ctx.arc(x, y, r.max(0.1), 0.0, TAU);
    ctx.fill();
}

fn ellipse(ctx: &Ctx2d, x: f64, y: f64, rx: f64, ry: f64) {
    ctx.begin_path();
    let _ = ctx.ellipse(x, y, rx.max(0.1), ry.max(0.1), 0.0, 0.0, TAU);
    ctx.fill();
}
