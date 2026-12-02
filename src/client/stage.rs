//! The 3D shows: the home diorama and the worlds explorer (a hero playing on its own),
//! and the locker room podium (a hero to turn with a finger).

use std::cell::RefCell;
use std::rc::Rc;

use paquets::scene::{OrbitControls, Renderer, ToneMapping};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::HtmlElement;

use super::world3d::{Anim, Podium, View, World3D};
use super::{all_in, on, random, reduced_motion, request_frame, window};
use crate::content::{HEROES, WORLDS};
use crate::game::{Action, Game, Kind, State};

fn renderer(canvas: &web_sys::Element) -> Option<Renderer> {
    let mut renderer = Renderer::new(canvas).ok()?;
    renderer.set_pixel_ratio(window().device_pixel_ratio().clamp(1.0, 2.0));
    renderer.tone_mapping = ToneMapping::AcesFilmic;
    renderer.tone_mapping_exposure = 1.12;
    renderer.set_clear_color(0x000000, 0.0);
    Some(renderer)
}

/// Calls `visible(true/false)` when `el` enters or leaves the screen.
fn watch(el: &web_sys::Element, visible: impl Fn(bool) + 'static) {
    let callback = Closure::<dyn FnMut(js_sys::Array)>::new(move |entries: js_sys::Array| {
        for entry in entries.iter() {
            if let Ok(entry) = entry.dyn_into::<web_sys::IntersectionObserverEntry>() {
                visible(entry.is_intersecting());
            }
        }
    });
    if let Ok(io) = web_sys::IntersectionObserver::new(callback.as_ref().unchecked_ref()) {
        io.observe(el);
    }
    callback.forget();
}

/// What the hero does next: change lanes before a train, jump barriers, slide under bars,
/// pick up coins.
pub fn autopilot(game: &Game) -> Option<Action> {
    let lane = game.lane;
    let blocked = |l: i32, from: f32, to: f32| {
        game.things.iter().any(|t| {
            t.lane == l
                && t.kind != Kind::Coin
                && t.z + t.kind.length() > from
                && t.z < to
                && (t.kind == Kind::Train || t.z < 9.0)
        })
    };
    // A train (or anything) in our lane soon: go to the freest lane.
    let danger = game
        .things
        .iter()
        .filter(|t| t.lane == lane && t.kind != Kind::Coin && t.z > -1.0)
        .min_by(|a, b| a.z.total_cmp(&b.z));
    if let Some(t) = danger {
        if t.kind == Kind::Train && t.z < 22.0 {
            for l in [lane - 1, lane + 1] {
                if (-1..=1).contains(&l) && !blocked(l, -2.0, 24.0) {
                    return Some(if l < lane {
                        Action::Left
                    } else {
                        Action::Right
                    });
                }
            }
        }
        if t.kind == Kind::Barrier && t.z < 3.4 && t.z > 0.6 && !game.jumping() {
            return Some(Action::Jump);
        }
        if t.kind == Kind::Bar && t.z < 3.0 && t.z > 0.4 && game.slide <= 0.0 {
            return Some(Action::Slide);
        }
    }
    // Coins in a free neighbouring lane.
    if !game.jumping() && game.slide <= 0.0 {
        for l in [lane - 1, lane + 1] {
            if (-1..=1).contains(&l)
                && !blocked(l, -2.0, 26.0)
                && game
                    .things
                    .iter()
                    .any(|t| t.lane == l && t.kind == Kind::Coin && t.z > 4.0 && t.z < 16.0)
                && !game
                    .things
                    .iter()
                    .any(|t| t.lane == lane && t.kind == Kind::Coin && t.z > 0.0 && t.z < 16.0)
            {
                return Some(if l < lane {
                    Action::Left
                } else {
                    Action::Right
                });
            }
        }
    }
    None
}

struct Show {
    game: Game,
    world: World3D,
    renderer: Renderer,
    visible: bool,
    last: Option<f64>,
    time: f32,
    next_hero: f32,
    cooldown: f32,
}

/// The home diorama and the worlds explorer: `data-world` (the first world),
/// `data-cycle` (heroes take turns), `[data-world-tab]` buttons.
pub fn start(el: &web_sys::Element) {
    let node: web_sys::Node = el.clone().into();
    let Some(canvas) = all_in(&node, "canvas").into_iter().next() else {
        return;
    };
    let canvas: web_sys::Element = canvas.into();
    let Some(renderer) = renderer(&canvas) else {
        return;
    };
    let _ = el.class_list().add_1("is-3d");
    let theme = el
        .get_attribute("data-world")
        .and_then(|id| WORLDS.iter().position(|w| w.id == id))
        .unwrap_or(0);
    let hero = (random() * HEROES.len() as f64) as usize % HEROES.len();
    let mut game = Game::new((random() * 1e15) as u64);
    game.start();
    let show = Rc::new(RefCell::new(Show {
        game,
        world: World3D::new(theme, hero, View::Showcase),
        renderer,
        visible: true,
        last: None,
        time: 0.0,
        next_hero: 14.0,
        cooldown: 0.0,
    }));
    let cycle = el.has_attribute("data-cycle");
    let root = el.clone();
    for tab in all_in(&node, "[data-world-tab]") {
        let s = show.clone();
        let root = root.clone();
        let tabs = all_in(&node, "[data-world-tab]");
        let id = tab.get_attribute("data-world-tab").unwrap_or_default();
        on(&tab, "click", move |_: web_sys::Event| {
            let Some(index) = WORLDS.iter().position(|w| w.id == id) else {
                return;
            };
            s.borrow_mut().world.set_theme(index);
            let _ = root.set_attribute("data-world", &id);
            for t in &tabs {
                let on = t.get_attribute("data-world-tab").as_deref() == Some(id.as_str());
                let _ = t.class_list().toggle_with_force("is-active", on);
                let _ = t.set_attribute("aria-pressed", if on { "true" } else { "false" });
            }
        });
    }
    let s = show.clone();
    watch(el, move |v| {
        let mut s = s.borrow_mut();
        s.visible = v;
        s.last = None;
    });
    let calm = reduced_motion();
    request_frame(move |now| {
        let mut guard = show.borrow_mut();
        let s = &mut *guard;
        if !s.visible {
            return true;
        }
        let dt = s
            .last
            .map_or(0.0, |l| ((now - l) / 1000.0).min(0.05) as f32);
        s.last = Some(now);
        let dt = if calm { dt * 0.35 } else { dt };
        s.time += dt;
        s.cooldown -= dt;
        if s.game.state == State::Running {
            if s.cooldown <= 0.0
                && let Some(action) = autopilot(&s.game)
            {
                s.game.input(action);
                s.cooldown = 0.18;
            }
            s.game.step(dt);
            // A gentle pace for the show.
            s.game.speed = s.game.speed.min(17.0);
        } else {
            s.game.step(dt);
            if s.time > s.next_hero - 12.0 {
                s.game.start();
            }
        }
        if s.game.state == State::Over {
            s.next_hero = s.time + 13.5;
        }
        if cycle && s.time > s.next_hero {
            s.next_hero = s.time + 14.0;
            let next = (random() * HEROES.len() as f64) as usize % HEROES.len();
            s.world.set_hero(next);
        }
        let t = s.time;
        s.world.update(&s.game, t, dt);
        s.renderer.render(&s.world.scene, &s.world.camera);
        true
    });
}

/// The locker room: the hero of `[data-hero]` playing `[data-anim]` on a podium, turned
/// with a finger.
pub fn podium(stage: &web_sys::Element) {
    let node: web_sys::Node = stage.clone().into();
    let Some(canvas) = all_in(&node, ".picker__canvas").into_iter().next() else {
        return;
    };
    let canvas_el: web_sys::Element = canvas.clone().into();
    let Some(mut renderer) = renderer(&canvas_el) else {
        return;
    };
    let _ = stage.class_list().add_1("is-3d");
    let read = |stage: &web_sys::Element| {
        let hero = stage
            .get_attribute("data-hero")
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(0)
            % HEROES.len();
        let anim = stage.get_attribute("data-anim").unwrap_or_default();
        (hero, anim)
    };
    let tint = |hero: usize| {
        u32::from_str_radix(HEROES[hero].tint().trim_start_matches('#'), 16).unwrap_or(0xff5fa2)
    };
    let (hero, _) = read(stage);
    let mut podium = Podium::new(hero, tint(hero));
    let mut controls = OrbitControls::new(&canvas_el);
    controls.enable_zoom = false;
    controls.enable_pan = false;
    controls.enable_damping = true;
    controls.auto_rotate = !reduced_motion();
    controls.auto_rotate_speed = 1.2;
    controls.min_polar_angle = 0.9;
    controls.max_polar_angle = 1.55;
    controls.target.set(0.0, 1.0, 0.0);
    // A vertical swipe still scrolls the page.
    if let Ok(html) = canvas.clone().dyn_into::<HtmlElement>() {
        let _ = html.style().set_property("touch-action", "pan-y");
    }
    let visible = Rc::new(std::cell::Cell::new(true));
    let v = visible.clone();
    watch(stage, move |on| v.set(on));
    let stage = stage.clone();
    let start = Rc::new(std::cell::Cell::new(None::<f64>));
    request_frame(move |now| {
        if !visible.get() {
            return true;
        }
        let t0 = start.get().unwrap_or(now);
        start.set(Some(t0));
        let t = ((now - t0) / 1000.0) as f32;
        let (hero, anim) = read(&stage);
        podium.set_hero(hero, tint(hero));
        podium.update(Anim::parse(&anim, t), t);
        controls.update(&mut podium.camera);
        renderer.render(&podium.scene, &podium.camera);
        true
    });
}
