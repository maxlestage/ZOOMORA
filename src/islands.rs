//! The interactive parts of the site. Each island renders on the server like any view
//! and, compiled to WebAssembly, hydrates in the browser from the same code.

use paquets::prelude::*;

use crate::art::hero_svg;
use crate::content::{HERO_ANIMS, HEROES, ui};
use crate::i18n::Lang;

fn lang(props: &str) -> Lang {
    Lang::parse(props).unwrap_or(Lang::Fr)
}

/// Every island, registered under the name used by [`island`].
pub const ISLANDS: [(&str, paquets::active::IslandFn); 3] =
    [("runner", runner), ("heroes", heroes), ("install", install)];

// ----- The playable demo -----------------------------------------------------------------

/// The mini game: a canvas drawn by the browser bundle, its score board, the touch
/// pad and the hero chooser. The server renders the start screen.
pub fn runner(props: &str) -> Node {
    let lang = lang(props);
    let hud = |key: &'static str, label: crate::i18n::Tx, value: &str| {
        div()
            .class(format!("runner__stat runner__stat--{key}"))
            .child(span().class("runner__label").text(label.get(lang)))
            .child(
                strong()
                    .attr("data-hud", key)
                    .attr("aria-live", if key == "score" { "off" } else { "polite" })
                    .text(value.to_owned()),
            )
    };
    let pad = [
        ("left", "⬅️"),
        ("jump", "⬆️"),
        ("slide", "⬇️"),
        ("right", "➡️"),
    ];
    div()
        .class("runner")
        .attr("data-lang", lang.code())
        .attr("data-over", ui::DEMO_OVER.get(lang))
        .attr("data-again", ui::DEMO_AGAIN.get(lang))
        .on_mount(move |_el| {
            #[cfg(target_arch = "wasm32")]
            crate::client::runner::start(_el);
        })
        .child(
            div()
                .class("runner__hud")
                .child(hud("score", ui::DEMO_SCORE, "0"))
                .child(hud("coins", ui::DEMO_COINS, "0"))
                .child(hud("best", ui::DEMO_BEST, "0")),
        )
        .child(
            div()
                .class("runner__stage")
                .child(
                    canvas()
                        .class("runner__canvas")
                        .attr("width", "720")
                        .attr("height", "960")
                        .attr("aria-label", ui::DEMO_TITLE.get(lang))
                        .attr("role", "img"),
                )
                .child(div().class("runner__world").attr("aria-hidden", "true"))
                .child(
                    button()
                        .class("runner__start")
                        .attr("type", "button")
                        .child(span().class("runner__start-icon").text("▶"))
                        .child(
                            span()
                                .class("runner__start-text")
                                .text(ui::DEMO_START.get(lang)),
                        ),
                ),
        )
        .child(
            div()
                .class("runner__pad")
                .children(pad.iter().enumerate().map(|(i, (act, emoji))| {
                    button()
                        .class("runner__key")
                        .attr("type", "button")
                        .attr("data-act", *act)
                        .attr("aria-label", ui::DEMO_CONTROLS[i].get(lang))
                        .text(*emoji)
                })),
        )
        .child(
            div()
                .class("runner__heroes")
                .attr("role", "radiogroup")
                .attr("aria-label", ui::DEMO_HERO.get(lang))
                .children(HEROES.iter().enumerate().map(|(i, hero)| {
                    button()
                        .class("runner__hero")
                        .attr("type", "button")
                        .attr("role", "radio")
                        .attr("aria-checked", (i == 0).to_string())
                        .attr("data-hero", i.to_string())
                        .attr("aria-label", hero.name)
                        .style(format!("--c:{}", hero.tint()))
                        .child(span().class("runner__dot"))
                        .child(span().class("runner__hero-name").text(hero.name))
                })),
        )
        .child(p().class("runner__hint").text(ui::DEMO_HINT.get(lang)))
        .into()
}

// ----- The locker room ------------------------------------------------------------------

/// Pick a hero, then an animation: the big hero plays it.
pub fn heroes(props: &str) -> Node {
    let lang = lang(props);
    let hero = use_state(0usize);
    let anim = use_state(1usize);
    div()
        .class("picker")
        .child(
            div()
                .class("picker__stage")
                .attr_dyn("data-anim", move || HERO_ANIMS[anim.get()].0.to_owned())
                .attr_dyn("style", move || {
                    format!("--c:{}", HEROES[hero.get()].tint())
                })
                .child(div().class("picker__rings").attr("aria-hidden", "true"))
                .child(div().class("picker__floor").attr("aria-hidden", "true"))
                .children(HEROES.iter().enumerate().map(|(i, h)| {
                    div()
                        .class("picker__hero")
                        .bool_attr("hidden", move || hero.get() != i)
                        .html(hero_svg(h))
                }))
                .child(
                    div()
                        .class("picker__card")
                        .attr("aria-live", "polite")
                        .child(
                            h3().class("picker__name")
                                .text_dyn(move || HEROES[hero.get()].name.to_owned()),
                        )
                        .child(
                            p().class("picker__kind")
                                .text_dyn(move || HEROES[hero.get()].kind.get(lang).to_owned()),
                        )
                        .child(span().class("badge").text_dyn(move || {
                            let h = &HEROES[hero.get()];
                            if h.level <= 1 {
                                ui::FREE.get(lang).to_owned()
                            } else {
                                format!(
                                    "{} · {} {}",
                                    h.rarity.get(lang),
                                    ui::UNLOCK_AT.get(lang),
                                    h.level
                                )
                            }
                        })),
                ),
        )
        .child(
            div()
                .class("picker__anims")
                .attr("role", "group")
                .attr("aria-label", ui::ANIMATIONS.get(lang))
                .children(HERO_ANIMS.iter().enumerate().map(|(i, (_, emoji, name))| {
                    button()
                        .class("chip")
                        .class_if("is-active", move || anim.get() == i)
                        .attr("type", "button")
                        .attr_dyn("aria-pressed", move || (anim.get() == i).to_string())
                        .on_click(move |_| anim.set(i))
                        .child(span().attr("aria-hidden", "true").text(*emoji))
                        .child(span().text(name.get(lang)))
                })),
        )
        .child(
            div()
                .class("picker__list")
                .attr("role", "group")
                .attr("aria-label", ui::PICKER_TITLE.get(lang))
                .children(HEROES.iter().enumerate().map(|(i, h)| {
                    button()
                        .class("picker__pick")
                        .class_if("is-active", move || hero.get() == i)
                        .attr("type", "button")
                        .attr_dyn("aria-pressed", move || (hero.get() == i).to_string())
                        .attr("aria-label", h.name)
                        .style(format!("--c:{}", h.tint()))
                        .on_click(move |_| hero.set(i))
                        .child(span().class("picker__thumb").html(hero_svg(h)))
                        .child(span().class("picker__pick-name").text(h.name))
                })),
        )
        .into()
}

// ----- Install the app (PWA) ------------------------------------------------------------

/// The "install the app" button, shown by the browser bundle when the browser offers it,
/// and the instruction for iPhone.
pub fn install(props: &str) -> Node {
    let lang = lang(props);
    div()
        .class("install")
        .on_mount(|_el| {
            #[cfg(target_arch = "wasm32")]
            crate::client::pwa::start(_el);
        })
        .child(
            button()
                .class("btn btn--install")
                .attr("type", "button")
                .attr("hidden", "")
                .child(span().attr("aria-hidden", "true").text("📲"))
                .child(span().text(ui::INSTALL.get(lang))),
        )
        .child(
            p().class("install__ios")
                .attr("hidden", "")
                .text(ui::INSTALL_IOS.get(lang)),
        )
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn islands_render_on_the_server() {
        for (name, island_fn) in ISLANDS {
            for l in Lang::ALL {
                let html = paquets::active::island(name, l.code(), island_fn).render();
                assert!(
                    html.starts_with(&format!(
                        r#"<active-island data-island="{name}" data-props="{}">"#,
                        l.code()
                    )),
                    "{name}"
                );
            }
        }
        let html = paquets::active::island("heroes", "en", heroes).render();
        assert_eq!(
            html.matches("<svg").count(),
            16,
            "8 big heroes and 8 thumbnails"
        );
        assert!(html.contains("Free from the start"));
        let html = paquets::active::island("runner", "es", runner).render();
        assert!(html.contains("<canvas") && html.contains("Toca para correr"));
    }
}
