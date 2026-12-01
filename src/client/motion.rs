//! The motion of every page: elements that appear when scrolled into view, counters,
//! the reading progress bar, parallax, cards that tilt under the mouse, magnetic
//! buttons, sparkles on every tap, and menus that close by themselves.

use std::cell::Cell;
use std::rc::Rc;

use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{HtmlElement, IntersectionObserver, IntersectionObserverEntry};

use super::{
    all, document, fine_pointer, later, on, on_passive, random, reduced_motion, request_frame,
    window,
};

pub fn init() {
    let reduced = reduced_motion();
    reveal(reduced);
    counters(reduced);
    scroll(reduced);
    menus();
    if !reduced {
        sparkles();
        if fine_pointer() {
            tilt();
            magnetic();
        }
    }
}

fn observe(
    selector: &str,
    threshold: f64,
    mut f: impl FnMut(&HtmlElement) + 'static,
) -> Vec<HtmlElement> {
    let elements = all(selector);
    let callback = Closure::<dyn FnMut(js_sys::Array, IntersectionObserver)>::new(
        move |entries: js_sys::Array, io: IntersectionObserver| {
            for entry in entries.iter() {
                let Ok(entry) = entry.dyn_into::<IntersectionObserverEntry>() else {
                    continue;
                };
                if !entry.is_intersecting() {
                    continue;
                }
                let target = entry.target();
                io.unobserve(&target);
                if let Ok(el) = target.dyn_into::<HtmlElement>() {
                    f(&el);
                }
            }
        },
    );
    let options = web_sys::IntersectionObserverInit::new();
    options.set_threshold(&JsValue::from_f64(threshold));
    options.set_root_margin("0px 0px -6% 0px");
    if let Ok(io) =
        IntersectionObserver::new_with_options(callback.as_ref().unchecked_ref(), &options)
    {
        for el in &elements {
            io.observe(el);
        }
    }
    callback.forget();
    elements
}

/// `[data-reveal]` fades and rises in when it enters the screen. What is already on
/// screen is shown at once, so nothing blinks while the bundle starts.
fn reveal(reduced: bool) {
    let height = window()
        .inner_height()
        .ok()
        .and_then(|h| h.as_f64())
        .unwrap_or(800.0);
    for el in all("[data-reveal]") {
        if reduced || el.get_bounding_client_rect().top() < height {
            let _ = el.class_list().add_1("is-in");
        }
    }
    if let Some(root) = document().document_element() {
        let _ = root.class_list().add_1("has-js");
    }
    if reduced {
        return;
    }
    observe("[data-reveal]:not(.is-in)", 0.12, |el| {
        let _ = el.class_list().add_1("is-in");
    });
}

/// `[data-count="12"]` counts up from 0 when it appears.
fn counters(reduced: bool) {
    if reduced {
        return;
    }
    let elements = all("[data-count]");
    for el in &elements {
        el.set_text_content(Some("0"));
    }
    observe("[data-count]", 0.4, |el| {
        let target: f64 = el
            .get_attribute("data-count")
            .and_then(|v| v.parse().ok())
            .unwrap_or(0.0);
        let el = el.clone();
        let start = Rc::new(Cell::new(None::<f64>));
        request_frame(move |now| {
            let t0 = start.get().unwrap_or(now);
            start.set(Some(t0));
            let p = ((now - t0) / 1400.0).min(1.0);
            let eased = 1.0 - (1.0 - p).powi(3);
            el.set_text_content(Some(&format!("{}", (target * eased).round() as u64)));
            if p >= 1.0 {
                let _ = el.class_list().add_1("is-done");
            }
            p < 1.0
        });
    });
}

/// The reading progress bar, the shrinking header and the parallax layers.
fn scroll(reduced: bool) {
    let root = document()
        .document_element()
        .and_then(|r| r.dyn_into::<HtmlElement>().ok());
    let Some(root) = root else { return };
    let layers: Vec<(HtmlElement, f64)> = all("[data-parallax]")
        .into_iter()
        .filter_map(|el| {
            let speed = el.get_attribute("data-parallax")?.parse().ok()?;
            Some((el, speed))
        })
        .collect();
    let pending = Rc::new(Cell::new(false));
    let update = Rc::new(move || {
        let y = window().scroll_y().unwrap_or(0.0);
        let height = f64::from(root.scroll_height())
            - window()
                .inner_height()
                .ok()
                .and_then(|h| h.as_f64())
                .unwrap_or(0.0);
        let progress = if height > 0.0 {
            (y / height).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let style = root.style();
        let _ = style.set_property("--scroll", &format!("{progress:.4}"));
        let _ = root.class_list().toggle_with_force("is-scrolled", y > 12.0);
        if !reduced {
            for (el, speed) in &layers {
                let _ = el
                    .style()
                    .set_property("--py", &format!("{:.1}px", y * speed));
            }
        }
    });
    update();
    let run = update.clone();
    on_passive(&window(), "scroll", move |_: web_sys::Event| {
        if pending.replace(true) {
            return;
        }
        let run = run.clone();
        let pending = pending.clone();
        request_frame(move |_| {
            run();
            pending.set(false);
            false
        });
    });
}

/// The burger menu and the language list close when a link is chosen or when the
/// visitor taps elsewhere.
fn menus() {
    on(&document(), "click", |e: web_sys::Event| {
        let target = e
            .target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok());
        for details in all("details.menu[open], details.langs[open]") {
            let inside = target
                .as_ref()
                .is_some_and(|t| details.contains(Some(t.as_ref())));
            let on_link = target
                .as_ref()
                .and_then(|t| t.closest("a").ok().flatten())
                .is_some();
            if !inside || on_link {
                let _ = details.remove_attribute("open");
            }
        }
    });
    on(&document(), "keydown", |e: web_sys::KeyboardEvent| {
        if e.key() == "Escape" {
            for details in all("details[open]") {
                let _ = details.remove_attribute("open");
            }
        }
    });
}

/// A burst of little stars wherever the visitor taps or clicks.
fn sparkles() {
    let Some(layer) = all(".sparks").into_iter().next() else {
        return;
    };
    const COLORS: [&str; 5] = ["#ff5fa2", "#ffd23f", "#6ec3ff", "#4fd8b0", "#ff8a3d"];
    on_passive(
        &document(),
        "pointerdown",
        move |e: web_sys::PointerEvent| {
            let (x, y) = (e.client_x(), e.client_y());
            for i in 0..9 {
                let Ok(spark) = document().create_element("span") else {
                    continue;
                };
                let Ok(spark) = spark.dyn_into::<HtmlElement>() else {
                    continue;
                };
                let angle = f64::from(i) / 9.0 * 360.0 + random() * 30.0;
                let distance = 28.0 + random() * 34.0;
                let color = COLORS[(random() * COLORS.len() as f64) as usize % COLORS.len()];
                let _ = spark.set_attribute(
                "style",
                &format!(
                    "left:{x}px;top:{y}px;--a:{angle:.0}deg;--r:{distance:.0}px;--c:{color};--s:{:.2}",
                    0.6 + random() * 0.8
                ),
            );
                spark.set_class_name(if i % 3 == 0 {
                    "spark spark--star"
                } else {
                    "spark"
                });
                let _ = layer.append_child(&spark);
                later(760, move || spark.remove());
            }
        },
    );
}

/// Cards that lean towards the mouse (`data-tilt`).
fn tilt() {
    for card in all("[data-tilt]") {
        let el = card.clone();
        on_passive(&card, "pointermove", move |e: web_sys::PointerEvent| {
            let rect = el.get_bounding_client_rect();
            let px = (f64::from(e.client_x()) - rect.left()) / rect.width() - 0.5;
            let py = (f64::from(e.client_y()) - rect.top()) / rect.height() - 0.5;
            let style = el.style();
            let _ = style.set_property("--rx", &format!("{:.2}deg", -py * 10.0));
            let _ = style.set_property("--ry", &format!("{:.2}deg", px * 12.0));
            let _ = style.set_property("--mx", &format!("{:.1}%", (px + 0.5) * 100.0));
            let _ = style.set_property("--my", &format!("{:.1}%", (py + 0.5) * 100.0));
        });
        let el = card.clone();
        on_passive(&card, "pointerleave", move |_: web_sys::PointerEvent| {
            let style = el.style();
            let _ = style.set_property("--rx", "0deg");
            let _ = style.set_property("--ry", "0deg");
        });
    }
}

/// Buttons attracted by the mouse (`data-magnetic`).
fn magnetic() {
    for button in all("[data-magnetic]") {
        let el = button.clone();
        on_passive(&button, "pointermove", move |e: web_sys::PointerEvent| {
            let rect = el.get_bounding_client_rect();
            let dx = f64::from(e.client_x()) - rect.left() - rect.width() / 2.0;
            let dy = f64::from(e.client_y()) - rect.top() - rect.height() / 2.0;
            let _ = el.style().set_property(
                "--mag",
                &format!("translate({:.1}px,{:.1}px)", dx * 0.22, dy * 0.3),
            );
        });
        let el = button.clone();
        on_passive(&button, "pointerleave", move |_: web_sys::PointerEvent| {
            let _ = el.style().set_property("--mag", "translate(0,0)");
        });
    }
}
