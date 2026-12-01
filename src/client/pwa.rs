//! "Install the app": the browser's install prompt where it exists (Android, desktop),
//! the "Add to Home Screen" instruction on iPhone and iPad.

use std::cell::RefCell;

use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;

use super::{all_in, matches, on, window};

thread_local! {
    /// The `beforeinstallprompt` event, kept until the visitor taps the button.
    static PROMPT: RefCell<Option<JsValue>> = const { RefCell::new(None) };
}

fn standalone() -> bool {
    let ios_standalone = js_sys::Reflect::get(&window().navigator(), &"standalone".into())
        .ok()
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    ios_standalone || matches("(display-mode: standalone)")
}

pub fn start(el: &web_sys::Element) {
    if standalone() {
        return;
    }
    let root: web_sys::Node = el.clone().into();
    let buttons = all_in(&root, ".btn--install");
    let hints = all_in(&root, ".install__ios");
    let agent = window().navigator().user_agent().unwrap_or_default();
    let ios = agent.contains("iPhone") || agent.contains("iPad") || agent.contains("iPod");
    if ios {
        for hint in &hints {
            hint.set_hidden(false);
        }
    }
    let shown = buttons.clone();
    on(
        &window(),
        "beforeinstallprompt",
        move |e: web_sys::Event| {
            e.prevent_default();
            PROMPT.with(|p| *p.borrow_mut() = Some(e.into()));
            for button in &shown {
                button.set_hidden(false);
            }
        },
    );
    let hidden = buttons.clone();
    on(&window(), "appinstalled", move |_: web_sys::Event| {
        for button in &hidden {
            button.set_hidden(true);
        }
    });
    for button in buttons {
        let me = button.clone();
        on(&button, "click", move |_: web_sys::Event| {
            let Some(event) = PROMPT.with(|p| p.borrow_mut().take()) else {
                return;
            };
            if let Ok(prompt) = js_sys::Reflect::get(&event, &"prompt".into())
                && let Some(prompt) = prompt.dyn_ref::<js_sys::Function>()
            {
                let _ = prompt.call0(&event);
            }
            me.set_hidden(true);
        });
    }
}
