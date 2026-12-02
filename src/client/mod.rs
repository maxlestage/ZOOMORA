//! The browser bundle: hydrates the islands and starts the page motion.

pub mod motion;
pub mod pwa;
pub mod runner;
pub mod scenery;
pub mod stage;
pub mod textures;
pub mod world3d;

use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
pub fn start() {
    // Links of a site published under a sub-path (GitHub Pages: `/ZOOMORA`).
    let base = document()
        .query_selector("[data-base]")
        .ok()
        .flatten()
        .and_then(|el| el.get_attribute("data-base"))
        .unwrap_or_default();
    crate::routes::set_base(&base);
    if language_redirect(&base) {
        return;
    }
    paquets::hydrate(&crate::islands::ISLANDS);
    motion::init();
}

/// The root page of a static host goes to the language of the visitor.
fn language_redirect(base: &str) -> bool {
    let Some(target) = document()
        .query_selector("[data-lang-redirect]")
        .ok()
        .flatten()
        .and_then(|el| el.get_attribute("data-lang-redirect"))
    else {
        return false;
    };
    let navigator = window().navigator();
    let mut wanted: Vec<String> = navigator
        .languages()
        .iter()
        .filter_map(|l| l.as_string())
        .collect();
    if let Some(l) = navigator.language() {
        wanted.push(l);
    }
    let lang = wanted
        .iter()
        .find_map(|l| crate::i18n::Lang::parse(&l.get(..2).unwrap_or("").to_ascii_lowercase()))
        .unwrap_or(crate::i18n::Lang::Fr);
    let location = window().location();
    let rest = format!(
        "{}{}",
        location.search().unwrap_or_default(),
        location.hash().unwrap_or_default()
    );
    let _ = location.replace(&format!("{base}/{}/{target}{rest}", lang.code()));
    true
}

pub fn window() -> web_sys::Window {
    web_sys::window().expect("window")
}

pub fn document() -> web_sys::Document {
    window().document().expect("document")
}

pub fn matches(query: &str) -> bool {
    window()
        .match_media(query)
        .ok()
        .flatten()
        .is_some_and(|m| m.matches())
}

pub fn reduced_motion() -> bool {
    matches("(prefers-reduced-motion: reduce)")
}

/// A precise pointer that can hover (a mouse), not a finger.
pub fn fine_pointer() -> bool {
    matches("(hover: hover) and (pointer: fine)")
}

/// Adds an event listener for the page's lifetime.
pub fn on<E: JsCast + 'static>(
    target: &web_sys::EventTarget,
    event: &str,
    f: impl FnMut(E) + 'static,
) {
    let mut f = f;
    let closure =
        Closure::<dyn FnMut(web_sys::Event)>::new(move |e: web_sys::Event| f(e.unchecked_into()));
    let _ = target.add_event_listener_with_callback(event, closure.as_ref().unchecked_ref());
    closure.forget();
}

/// Like [`on`], with `{ passive: true }` (scroll and pointer listeners).
pub fn on_passive<E: JsCast + 'static>(
    target: &web_sys::EventTarget,
    event: &str,
    f: impl FnMut(E) + 'static,
) {
    let mut f = f;
    let closure =
        Closure::<dyn FnMut(web_sys::Event)>::new(move |e: web_sys::Event| f(e.unchecked_into()));
    let options = web_sys::AddEventListenerOptions::new();
    options.set_passive(true);
    let _ = target.add_event_listener_with_callback_and_add_event_listener_options(
        event,
        closure.as_ref().unchecked_ref(),
        &options,
    );
    closure.forget();
}

type FrameCallback = Closure<dyn FnMut(f64)>;

/// Calls `f(timestamp)` on every animation frame while it returns `true`.
pub fn request_frame(f: impl FnMut(f64) -> bool + 'static) {
    let f = Rc::new(RefCell::new(f));
    let slot: Rc<RefCell<Option<FrameCallback>>> = Rc::new(RefCell::new(None));
    let again = slot.clone();
    *slot.borrow_mut() = Some(Closure::new(move |now: f64| {
        if (f.borrow_mut())(now) {
            if let Some(cb) = again.borrow().as_ref() {
                let _ = window().request_animation_frame(cb.as_ref().unchecked_ref());
            }
        } else {
            again.borrow_mut().take();
        }
    }));
    if let Some(cb) = slot.borrow().as_ref() {
        let _ = window().request_animation_frame(cb.as_ref().unchecked_ref());
    }
}

/// Every element matching `selector`, under `root` (the document when `None`).
pub fn all(selector: &str) -> Vec<web_sys::HtmlElement> {
    all_in(&document().into(), selector)
}

pub fn all_in(root: &web_sys::Node, selector: &str) -> Vec<web_sys::HtmlElement> {
    let list = if let Some(el) = root.dyn_ref::<web_sys::Element>() {
        el.query_selector_all(selector)
    } else if let Some(doc) = root.dyn_ref::<web_sys::Document>() {
        doc.query_selector_all(selector)
    } else {
        return Vec::new();
    };
    let Ok(list) = list else {
        return Vec::new();
    };
    (0..list.length())
        .filter_map(|i| list.item(i)?.dyn_into().ok())
        .collect()
}

/// Calls `f` once after `ms` milliseconds.
pub fn later(ms: i32, f: impl FnOnce() + 'static) {
    let f = Closure::once_into_js(f);
    let _ = window().set_timeout_with_callback_and_timeout_and_arguments_0(f.unchecked_ref(), ms);
}

pub fn storage() -> Option<web_sys::Storage> {
    window().local_storage().ok().flatten()
}

/// A random number in `[0, 1)`.
pub fn random() -> f64 {
    js_sys::Math::random()
}
