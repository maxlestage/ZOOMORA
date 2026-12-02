//! Every page of the site, written with active (through Paquets' prelude). Mobile
//! first: one column by default, more on wider screens (`public/zoomora.css`).

use paquets::prelude::*;

use super::Site;
use crate::art::{hero_svg, logo_svg, mystery_svg};
use crate::content::{self as c, Card, HEROES, WORLDS, World, footer as f, ui};
use crate::i18n::{Lang, Tx};
use crate::islands::{heroes as heroes_island, install, runner, stage};
use crate::routes::{Page as PageKind, Route, base, link};

const FONTS: &str = "https://fonts.googleapis.com/css2?family=Fredoka:wght@500;600;700&family=Nunito:wght@500;700;800&display=swap";

/// What a request needs to render a page.
pub struct Ctx<'a> {
    pub site: &'a Site,
    pub route: Route,
    /// Absolute origin of the site, with the base path.
    pub origin: String,
}

impl Ctx<'_> {
    fn lang(&self) -> Lang {
        self.route.lang
    }

    fn t(&self, tx: Tx) -> &'static str {
        tx.get(self.lang())
    }

    fn href(&self, page: PageKind) -> String {
        Route::new(self.lang(), page).href()
    }

    fn anchor(&self, page: PageKind, anchor: &str) -> String {
        format!("{}#{anchor}", self.href(page))
    }
}

// ----- Small pieces ---------------------------------------------------------------------

/// Appears when scrolled into view (`data-reveal`, the browser bundle), after `delay` ms.
fn reveal(el: Element, delay: usize) -> Element {
    // `style_dyn` keeps the style already on the element (`--i`, `--c`…).
    el.attr("data-reveal", "")
        .style_dyn("--d", move || format!("{delay}ms"))
}

/// Each word rises in turn when the title appears.
fn words(text: &str) -> Element {
    let mut root = span()
        .class("words")
        .attr("aria-label", text.to_owned())
        .attr("role", "text");
    let list: Vec<&str> = text.split(' ').collect();
    for (i, word) in list.iter().enumerate() {
        root = root.child(
            span()
                .class("w")
                .attr("aria-hidden", "true")
                .style(format!("--i:{i}"))
                .text((*word).to_owned()),
        );
        if i + 1 < list.len() {
            root = root.text(" ");
        }
    }
    root
}

/// Each letter jumps in turn, forever (the big ZOOMORA).
fn bouncy(text: &str, class: &str) -> Element {
    span()
        .class(format!("bouncy {class}"))
        .attr("aria-label", text.to_owned())
        .attr("role", "text")
        .children(text.chars().enumerate().map(|(i, ch)| {
            span()
                .class("bouncy__l")
                .attr("aria-hidden", "true")
                .style(format!("--i:{i}"))
                .text(ch.to_string())
        }))
}

fn eyebrow(text: &str) -> Element {
    p().class("eyebrow")
        .child(span().class("eyebrow__dot").attr("aria-hidden", "true"))
        .text(text.to_owned())
}

/// The heading of a section: eyebrow, title (words rise), lead.
fn head(kicker: &str, title: &str, lead: Option<&str>) -> Element {
    let mut root = div()
        .class("head")
        .child(reveal(eyebrow(kicker), 0))
        .child(reveal(h2().class("title").child(words(title)), 80));
    if let Some(lead) = lead {
        root = root.child(reveal(p().class("lead").text(lead.to_owned()), 160));
    }
    root
}

fn emoji(e: &str) -> Element {
    span()
        .class("emoji")
        .attr("aria-hidden", "true")
        .text(e.to_owned())
}

/// A button-like link with a shine that sweeps across it.
fn button_link(href: String, class: &str, label: &str, icon: &str) -> Element {
    a().class(format!("btn {class}"))
        .href(href)
        .attr("data-magnetic", "")
        .child(span().class("btn__shine").attr("aria-hidden", "true"))
        .child(emoji(icon))
        .child(span().text(label.to_owned()))
}

/// A store badge (coming soon).
fn store(ctx: &Ctx<'_>, icon: &str, store: Tx) -> Element {
    div()
        .class("store")
        .attr(
            "aria-label",
            format!("{} — {}", ctx.t(store), ctx.t(ui::SOON)),
        )
        .child(
            span()
                .class("store__icon")
                .attr("aria-hidden", "true")
                .text(icon.to_owned()),
        )
        .child(
            span()
                .class("store__text")
                .child(small().text(ctx.t(ui::SOON)))
                .child(strong().text(ctx.t(store))),
        )
}

fn stores(ctx: &Ctx<'_>) -> Element {
    div()
        .class("stores")
        .child(store(ctx, "🍎", ui::APP_STORE))
        .child(store(ctx, "▶️", ui::GOOGLE_PLAY))
}

/// A hero, drawn, playing an animation.
fn hero_figure(hero: &c::Hero, anim: &str, class: &str) -> Element {
    div()
        .class(format!("figure {class}"))
        .attr("data-anim", anim.to_owned())
        .style(format!("--c:{}", hero.tint()))
        .html(hero_svg(hero))
}

/// Floating decorations behind a section.
fn blobs(count: usize) -> Element {
    div()
        .class("blobs")
        .attr("aria-hidden", "true")
        .children((0..count).map(|i| span().class("blob").style(format!("--i:{i}"))))
        .children((0..count + 2).map(|i| span().class("orb").style(format!("--i:{i}"))))
}

/// Twinkling stars and confetti in a section.
fn confetti(count: usize) -> Element {
    div()
        .class("confetti")
        .attr("aria-hidden", "true")
        .children((0..count).map(|i| span().style(format!("--i:{i}"))))
}

/// The animated little scene of a world.
fn scene(world: &World, big: bool) -> Element {
    let mut root = div()
        .class(format!("scene scene--{}", world.id))
        .attr("aria-hidden", "true")
        .child(div().class("scene__sky"))
        .child(div().class("scene__orb"))
        .child(div().class("scene__far"))
        .child(div().class("scene__near"))
        .child(
            div()
                .class("scene__ground")
                .child(span().class("scene__lanes")),
        )
        .child(
            div()
                .class("scene__fx")
                .children((0..14).map(|i| span().style(format!("--i:{i}")))),
        )
        .child(span().class("scene__emoji").text(world.emoji));
    if big {
        root = root.class("scene--big");
    }
    root
}

/// A grid of cards (emoji, title, text).
fn cards(ctx: &Ctx<'_>, list: &[Card], class: &str) -> Element {
    div()
        .class(format!("cards {class}"))
        .children(list.iter().enumerate().map(|(i, card)| {
            reveal(
                article()
                    .class("card")
                    .attr("data-tilt", "")
                    .child(
                        span()
                            .class("card__emoji")
                            .attr("aria-hidden", "true")
                            .text(card.emoji),
                    )
                    .child(h3().class("card__title").text(ctx.t(card.title)))
                    .child(p().class("card__text").text(ctx.t(card.text))),
                (i % 5) * 90,
            )
        }))
}

/// A list of emoji chips.
fn chips(ctx: &Ctx<'_>, list: &[(&str, Tx)], class: &str) -> Element {
    ul().class(format!("chips {class}"))
        .children(list.iter().enumerate().map(|(i, (e, t))| {
            reveal(
                li().class("pill")
                    .style(format!("--i:{i}"))
                    .child(emoji(e))
                    .child(span().text(ctx.t(*t))),
                (i % 6) * 60,
            )
        }))
}

/// A checklist that ticks itself when it appears.
fn checklist(ctx: &Ctx<'_>, list: &[Tx]) -> Element {
    ul().class("checks")
        .children(list.iter().enumerate().map(|(i, t)| {
            reveal(
                li().style(format!("--i:{i}"))
                    .child(span().class("checks__box").attr("aria-hidden", "true"))
                    .child(span().text(ctx.t(*t))),
                i * 70,
            )
        }))
}

fn section(id: &str, class: &str) -> Element {
    let s = paquets::prelude::section().class(format!("section {class}"));
    if id.is_empty() {
        s
    } else {
        s.id(id.to_owned())
    }
}

fn wrap() -> Element {
    div().class("wrap")
}

/// The year, for the copyright.
fn year() -> u64 {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    // Days to a civil date (Howard Hinnant's algorithm), the year only.
    let z = (secs / 86_400) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(month <= 2)) as u64
}

// ----- Layout -----------------------------------------------------------------------------

fn layout(ctx: &Ctx<'_>, title: &str, description: &str, content: Element) -> Page {
    let lang = ctx.lang();
    let route = ctx.route;
    let mut seo = Seo::new()
        .site_name(c::NAME)
        .base_url(ctx.origin.clone())
        .image("/assets/og-image.png")
        .meta_property("og:image:width", "1200")
        .meta_property("og:image:height", "630")
        .meta_property("og:image:alt", c::TAGLINE)
        .og_type("website")
        .locale(lang.locale());
    if route.page == PageKind::NotFound {
        seo = seo.noindex(true);
    } else {
        seo = seo.canonical(route.path());
        for l in Lang::ALL {
            seo = seo.alternate(l.code(), route.with_lang(l).path());
        }
        seo = seo.alternate("x-default", route.with_lang(Lang::Fr).path());
    }
    let head = format!(
        concat!(
            r##"<meta name="color-scheme" content="light dark"/>"##,
            r##"<meta name="apple-mobile-web-app-capable" content="yes"/>"##,
            r##"<meta name="mobile-web-app-capable" content="yes"/>"##,
            r##"<meta name="apple-mobile-web-app-title" content="ZOOMORA"/>"##,
            r##"<meta name="apple-mobile-web-app-status-bar-style" content="black-translucent"/>"##,
            r##"<link rel="icon" href="{icon}" type="image/svg+xml"/>"##,
            r##"<link rel="apple-touch-icon" href="{touch}"/>"##,
            r##"<link rel="preconnect" href="https://fonts.googleapis.com"/>"##,
            r##"<link rel="preconnect" href="https://fonts.gstatic.com" crossorigin=""/>"##,
        ),
        icon = link("/assets/icon.svg"),
        touch = link("/assets/apple-touch-icon.png"),
    );
    let root = div()
        .class(format!("site site--{}", route.page.slug_class()))
        .id("top")
        .attr("data-base", base())
        .attr("data-page", route.page.slug_class())
        .child(a().class("skip").href("#main").text(ctx.t(ui::SKIP)))
        .child(div().class("progress").attr("aria-hidden", "true"))
        .child(div().class("sparks").attr("aria-hidden", "true"))
        .child(div().class("defs").html(crate::art::shading_defs()))
        .child(navbar(ctx))
        .child(content.id("main"))
        .child(site_footer(ctx));
    Page::new(title)
        .lang(lang.code())
        .description(description)
        .seo(seo)
        .plain()
        .view_transitions()
        .prefetch(Prefetch::Hover)
        .stylesheet(FONTS)
        .stylesheet(format!(
            "{}?v={}",
            link("/zoomora.css"),
            ctx.site.css_version
        ))
        .head(head)
        .body(root)
}

trait SlugClass {
    fn slug_class(self) -> &'static str;
}

impl SlugClass for PageKind {
    fn slug_class(self) -> &'static str {
        match self {
            PageKind::Home => "home",
            other => other.slug(),
        }
    }
}

fn lang_switch(ctx: &Ctx<'_>) -> Element {
    let current = ctx.lang();
    details()
        .class("langs")
        .child(
            summary()
                .class("langs__toggle")
                .attr("aria-label", ctx.t(ui::LANGUAGE))
                .child(emoji("🌐"))
                .child(
                    span()
                        .class("langs__code")
                        .text(current.code().to_uppercase()),
                ),
        )
        .child(ul().class("langs__list").children(Lang::ALL.map(|l| {
            let item = a()
                .href(ctx.route.with_lang(l).href())
                .attr("hreflang", l.code())
                .attr("lang", l.code())
                .child(emoji(l.flag()))
                .child(span().text(l.name()));
            let item = if l == current {
                item.attr("aria-current", "true").class("is-active")
            } else {
                item
            };
            li().child(item)
        })))
}

fn navbar(ctx: &Ctx<'_>) -> Element {
    let current = ctx.route.page;
    let nav_link = |page: PageKind, i: usize| {
        let link = a()
            .class("nav__link")
            .href(ctx.href(page))
            .style(format!("--i:{i}"))
            .child(
                span()
                    .class("nav__emoji")
                    .attr("aria-hidden", "true")
                    .text(page.emoji()),
            )
            .child(span().text(ctx.t(page.name())));
        if page == current {
            link.attr("aria-current", "page").class("is-active")
        } else {
            link
        }
    };
    let mut menu_pages = vec![PageKind::Home];
    menu_pages.extend(PageKind::NAV);
    menu_pages.extend([PageKind::Faq, PageKind::Press]);
    header().class("nav").child(
        div()
            .class("nav__inner")
            .child(
                a().class("nav__logo")
                    .href(ctx.href(PageKind::Home))
                    .attr("aria-label", "ZOOMORA")
                    .html(logo_svg("logo")),
            )
            .child(
                nav()
                    .class("nav__links")
                    .attr("aria-label", ctx.t(ui::MENU))
                    .children(
                        PageKind::NAV
                            .iter()
                            .enumerate()
                            .map(|(i, p)| nav_link(*p, i)),
                    ),
            )
            .child(
                div()
                    .class("nav__right")
                    .child(lang_switch(ctx))
                    .child(
                        a().class("nav__play")
                            .href(ctx.anchor(PageKind::Home, "demo"))
                            .child(emoji("🎮"))
                            .child(span().text(ctx.t(ui::PLAY_NOW))),
                    )
                    .child(
                        details()
                            .class("menu")
                            .child(
                                summary()
                                    .class("menu__toggle")
                                    .attr("aria-label", ctx.t(ui::MENU))
                                    .child(span().class("menu__bar"))
                                    .child(span().class("menu__bar"))
                                    .child(span().class("menu__bar")),
                            )
                            .child(
                                nav()
                                    .class("menu__panel")
                                    .attr("aria-label", ctx.t(ui::MENU))
                                    .child(confetti(10))
                                    .child(
                                        ul().class("menu__list").children(
                                            menu_pages
                                                .iter()
                                                .enumerate()
                                                .map(|(i, p)| li().child(nav_link(*p, i))),
                                        ),
                                    )
                                    .child(div().class("menu__langs").children(Lang::ALL.map(
                                        |l| {
                                            a().href(ctx.route.with_lang(l).href())
                                                .attr("hreflang", l.code())
                                                .class_if_static(l == ctx.lang(), "is-active")
                                                .text(format!("{} {}", l.flag(), l.name()))
                                        },
                                    ))),
                            ),
                    ),
            ),
    )
}

/// `class` when `on` (a static condition, unlike `class_if`).
trait ClassIfStatic {
    fn class_if_static(self, on: bool, class: &str) -> Self;
}

impl ClassIfStatic for Element {
    fn class_if_static(self, on: bool, class: &str) -> Self {
        if on {
            self.class(class.to_owned())
        } else {
            self
        }
    }
}

fn site_footer(ctx: &Ctx<'_>) -> Element {
    let col = |title: Tx, links: Vec<(String, String, &str)>| {
        div()
            .class("footer__col")
            .child(h3().class("footer__title").text(ctx.t(title)))
            .child(ul().children(links.into_iter().map(|(href, label, e)| {
                li().child(
                    a().href(href)
                        .class("footer__link")
                        .child(emoji(e))
                        .child(span().text(label)),
                )
            })))
    };
    let page = |p: PageKind| (ctx.href(p), ctx.t(p.name()).to_owned(), p.emoji());
    let anchor =
        |p: PageKind, a: &str, t: Tx, e: &'static str| (ctx.anchor(p, a), ctx.t(t).to_owned(), e);
    footer()
        .class("footer")
        .child(
            div()
                .class("footer__wave")
                .attr("aria-hidden", "true")
                .html(r##"<svg viewBox="0 0 1200 80" preserveAspectRatio="none"><path class="wave wave--1" d="M0 40 C150 80 350 0 600 40 C850 80 1050 0 1200 40 V80 H0 Z"/><path class="wave wave--2" d="M0 50 C200 10 400 90 600 50 C800 10 1000 90 1200 50 V80 H0 Z"/></svg>"##),
        )
        .child(
            div()
                .class("footer__parade")
                .attr("aria-hidden", "true")
                .children(HEROES.iter().enumerate().map(|(i, h)| {
                    div().class("footer__runner")
                        .style(format!("--i:{i}"))
                        .child(hero_figure(h, "run", "figure--tiny"))
                })),
        )
        .child(
            wrap()
                .class("footer__inner")
                .child(
                    div()
                        .class("footer__top")
                        .child(
                            div()
                                .class("footer__brand")
                                .child(
                                    a().class("footer__logo")
                                        .href(ctx.href(PageKind::Home))
                                        .attr("aria-label", "ZOOMORA")
                                        .html(logo_svg("logo logo--footer")),
                                )
                                .child(p().class("footer__tagline").text(c::TAGLINE))
                                .child(p().class("footer__about").text(ctx.t(f::ABOUT)))
                                .child(stores(ctx)),
                        )
                        .child(
                            div()
                                .class("footer__news")
                                .child(emoji("📲").class("footer__news-icon"))
                                .child(h3().text(ctx.t(f::NEWS_TITLE)))
                                .child(p().text(ctx.t(f::NEWS_TEXT)))
                                .child(island("install", ctx.lang().code(), install)),
                        ),
                )
                .child(
                    div()
                        .class("footer__cols")
                        .child(col(
                            f::GAME,
                            vec![
                                anchor(PageKind::Home, "demo", f::PLAY_DEMO, "🎮"),
                                page(PageKind::Gameplay),
                                anchor(PageKind::Gameplay, "modes", f::MODES, "🕹️"),
                                anchor(PageKind::Gameplay, "boss", f::BOSSES, "👹"),
                                page(PageKind::Roadmap),
                            ],
                        ))
                        .child(col(
                            f::UNIVERSE,
                            vec![
                                page(PageKind::Heroes),
                                page(PageKind::Worlds),
                                page(PageKind::Features),
                                anchor(PageKind::Worlds, "seasons", f::SEASONS, "🎄"),
                                anchor(PageKind::Heroes, "shop", f::SHOP, "🛍️"),
                            ],
                        ))
                        .child(col(
                            f::RESOURCES,
                            vec![
                                page(PageKind::Faq),
                                page(PageKind::Press),
                                anchor(PageKind::Press, "kit", f::PRESS_KIT, "🎨"),
                                (link("/assets/logo.svg"), ctx.t(f::LOGO).to_owned(), "🖼️"),
                                (link("/sitemap.xml"), ctx.t(f::SITEMAP).to_owned(), "🗺️"),
                                (c::REPO.to_owned(), ctx.t(f::SOURCE).to_owned(), "💻"),
                            ],
                        ))
                        .child(col(
                            f::LEGAL,
                            vec![page(PageKind::Legal), page(PageKind::Privacy)],
                        )),
                )
                .child(
                    div()
                        .class("footer__heroes")
                        .children(HEROES.iter().enumerate().map(|(i, h)| {
                            a().class("footer__face")
                                .href(ctx.anchor(PageKind::Heroes, h.id))
                                .attr("aria-label", h.name)
                                .style(format!("--i:{i};--c:{}", h.tint()))
                                .child(hero_figure(h, "idle", "figure--face"))
                        })),
                )
                .child(
                    ul().class("footer__badges")
                        .child(li().child(emoji("✈️")).child(span().text(ctx.t(f::OFFLINE))))
                        .child(li().child(emoji("🍪")).child(span().text(ctx.t(f::NO_COOKIES))))
                        .child(li().child(emoji("📱")).child(span().text(ctx.t(f::ACCESSIBLE))))
                        .child(li().child(span().class("live-dot").attr("aria-hidden", "true")).child(span().text(ctx.t(f::STATUS)))),
                )
                .child(
                    div()
                        .class("footer__langs")
                        .attr("aria-label", ctx.t(ui::LANGUAGE))
                        .children(Lang::ALL.map(|l| {
                            a().href(ctx.route.with_lang(l).href())
                                .attr("hreflang", l.code())
                                .attr("lang", l.code())
                                .class_if_static(l == ctx.lang(), "is-active")
                                .child(emoji(l.flag()))
                                .child(span().text(l.name()))
                        })),
                )
                .child(
                    div()
                        .class("footer__bottom")
                        .child(p().text(format!("© {} ZOOMORA. {}", year(), ctx.t(f::RIGHTS))))
                        .child(p().class("footer__built").text(ctx.t(f::BUILT)))
                        .child(
                            a().class("footer__up")
                                .href("#top")
                                .attr("aria-label", ctx.t(ui::BACK_TOP))
                                .child(emoji("🚀"))
                                .child(span().text(ctx.t(ui::BACK_TOP))),
                        ),
                ),
        )
}

/// The top of an inner page: emoji, title, lead, floating decorations.
fn page_head(ctx: &Ctx<'_>, page: PageKind, title: &str, lead: &str) -> Element {
    section("", "page-head")
        .child(blobs(5))
        .child(confetti(16))
        .child(
            wrap()
                .child(
                    span()
                        .class("page-head__emoji")
                        .attr("aria-hidden", "true")
                        .text(page.emoji()),
                )
                .child(eyebrow(ctx.t(page.name())))
                .child(h1().class("page-head__title").child(words(title)))
                .child(p().class("lead").text(lead.to_owned())),
        )
}

// ----- Home ---------------------------------------------------------------------------------

fn home(ctx: &Ctx<'_>) -> Page {
    let lang = ctx.lang();
    let zippy = &HEROES[0];
    let hero = section("", "hero")
        .child(blobs(4))
        .child(
            div()
                .class("hero__inner wrap")
                .child(
                    div()
                        .class("hero__text")
                        .child(eyebrow(ctx.t(ui::HERO_EYEBROW)))
                        .child(
                            h1().class("hero__title")
                                .child(bouncy("ZOOMORA", "hero__word")),
                        )
                        .child(
                            p().class("rotator")
                                .attr("aria-label", c::TAGLINE)
                                .children(ui::ROTATE.iter().enumerate().map(|(i, t)| {
                                    span()
                                        .class("rotator__item")
                                        .attr("aria-hidden", "true")
                                        .style(format!("--i:{i}"))
                                        .text(t.get(lang))
                                })),
                        )
                        .child(p().class("lead hero__lead").text(ctx.t(ui::HERO_LEAD)))
                        .child(
                            div()
                                .class("hero__actions")
                                .child(button_link(
                                    ctx.anchor(PageKind::Home, "demo"),
                                    "btn--primary btn--lg",
                                    ctx.t(ui::PLAY_NOW),
                                    "🎮",
                                ))
                                .child(button_link(
                                    ctx.href(PageKind::Heroes),
                                    "btn--ghost btn--lg",
                                    ctx.t(ui::DISCOVER),
                                    "✨",
                                )),
                        )
                        .child(stores(ctx)),
                )
                .child(
                    div()
                        .class("stage")
                        .attr("aria-hidden", "true")
                        .attr("data-parallax", "0.06")
                        .child(div().class("stage__sky"))
                        .child(div().class("stage__sun"))
                        .child(div().class("stage__clouds").children(
                            (0..4).map(|i| span().class("cloud").style(format!("--i:{i}"))),
                        ))
                        .child(
                            div()
                                .class("stage__city")
                                .children((0..9).map(|i| span().style(format!("--i:{i}")))),
                        )
                        .child(
                            div()
                                .class("stage__track")
                                .child(span().class("stage__lane stage__lane--l"))
                                .child(span().class("stage__lane stage__lane--r"))
                                .children((0..6).map(|i| {
                                    span()
                                        .class("stage__coin")
                                        .style(format!("--i:{i}"))
                                        .text("🪙")
                                }))
                                .child(
                                    span()
                                        .class("stage__obstacle stage__obstacle--a")
                                        .text("🚧"),
                                )
                                .child(
                                    span()
                                        .class("stage__obstacle stage__obstacle--b")
                                        .text("🚆"),
                                ),
                        )
                        .child(hero_figure(zippy, "run", "stage__hero"))
                        .child(
                            div()
                                .class("stage__speed")
                                .children((0..6).map(|i| span().style(format!("--i:{i}")))),
                        )
                        .child(span().class("stage__bubble").text("Zoom! 💨"))
                        .child(island("stage", format!("{}|city|home", lang.code()), stage)),
                ),
        )
        .child(
            a().class("scroll-cue")
                .href("#pillars")
                .child(
                    span()
                        .class("scroll-cue__mouse")
                        .attr("aria-hidden", "true"),
                )
                .child(span().text(ctx.t(ui::SCROLL))),
        );

    let marquee_row = |reverse: bool| {
        let items: Vec<Node> = WORLDS
            .iter()
            .chain(WORLDS.iter())
            .map(|w| {
                span()
                    .class("marquee__item")
                    .child(emoji(w.emoji))
                    .text(w.name)
                    .into()
            })
            .collect();
        div()
            .class(if reverse {
                "marquee__track marquee__track--rev"
            } else {
                "marquee__track"
            })
            .children(items)
    };
    let marquee = div()
        .class("marquee")
        .attr("aria-hidden", "true")
        .child(marquee_row(false))
        .child(marquee_row(true));

    let pillars = section("pillars", "pillars").child(
        wrap()
            .child(head(
                "ZOOMORA",
                ctx.t(ui::PILLARS_TITLE),
                Some(ctx.t(ui::PILLARS_LEAD)),
            ))
            .child(cards(ctx, &c::PILLARS, "cards--pillars")),
    );

    let stats = section("", "stats").child(confetti(12)).child(
        wrap().child(
            div()
                .class("stats__grid")
                .children(ui::STATS.iter().enumerate().map(|(i, (n, t))| {
                    reveal(
                        div()
                            .class("stat")
                            .child(
                                strong()
                                    .class("stat__num")
                                    .attr("data-count", n.to_string())
                                    .text(n.to_string()),
                            )
                            .child(span().class("stat__label").text(ctx.t(*t))),
                        i * 100,
                    )
                })),
        ),
    );

    let demo = section("demo", "demo").child(blobs(3)).child(
        wrap()
            .child(head(
                ctx.t(ui::DEMO_EYEBROW),
                ctx.t(ui::DEMO_TITLE),
                Some(ctx.t(ui::DEMO_LEAD)),
            ))
            .child(reveal(
                div()
                    .class("demo__frame")
                    .child(island("runner", lang.code(), runner)),
                120,
            )),
    );

    let controls = section("controls", "controls").child(
        wrap()
            .child(head(
                ctx.t(PageKind::Gameplay.name()),
                ctx.t(Tx(
                    "Quatre gestes. Zéro tutoriel.",
                    "Four gestures. Zero tutorial.",
                    "Cuatro gestos. Cero tutorial.",
                )),
                None,
            ))
            .child(
                div()
                    .class("controls__grid")
                    .child(phone(zippy))
                    .child(controls_list(ctx)),
            ),
    );

    let parade = section("", "parade").child(
        wrap()
            .child(head(
                ctx.t(PageKind::Heroes.name()),
                ctx.t(ui::HEROES_TITLE),
                Some(ctx.t(ui::HEROES_LEAD)),
            ))
            .child(
                div()
                    .class("parade__row")
                    .children(HEROES.iter().enumerate().map(|(i, h)| {
                        reveal(
                            a().class("parade__hero")
                                .href(ctx.anchor(PageKind::Heroes, h.id))
                                .style(format!("--i:{i};--c:{}", h.tint()))
                                .child(hero_figure(h, "idle", "figure--parade"))
                                .child(strong().text(h.name))
                                .child(small().text(ctx.t(h.kind))),
                            i * 70,
                        )
                    })),
            )
            .child(div().class("center").child(button_link(
                ctx.href(PageKind::Heroes),
                "btn--primary",
                ctx.t(ui::ALL_HEROES),
                "🦊",
            ))),
    );

    let worlds = section("", "worlds-teaser").child(
        wrap()
            .child(head(
                ctx.t(PageKind::Worlds.name()),
                ctx.t(ui::WORLDS_TITLE),
                Some(ctx.t(ui::WORLDS_LEAD)),
            ))
            .child(
                div()
                    .class("world-grid")
                    .children(WORLDS.iter().enumerate().map(|(i, w)| {
                        reveal(
                            a().class("world-card")
                                .href(ctx.anchor(PageKind::Worlds, w.id))
                                .attr("data-tilt", "")
                                .child(scene(w, false))
                                .child(span().class("world-card__name").text(w.name)),
                            (i % 4) * 80,
                        )
                    })),
            )
            .child(div().class("center").child(button_link(
                ctx.href(PageKind::Worlds),
                "btn--ghost",
                ctx.t(ui::ALL_WORLDS),
                "🌍",
            ))),
    );

    let boss = boss_section(ctx);

    let bonus = section("", "bonus").child(
        wrap()
            .child(head(
                "Power-ups",
                ctx.t(Tx(
                    "Douze bonus pour tout renverser.",
                    "Twelve power-ups to turn things around.",
                    "Doce potenciadores para darle la vuelta a todo.",
                )),
                Some(ctx.t(c::BONUS_NOTE)),
            ))
            .child(bonus_grid(ctx)),
    );

    let features = section("", "features-teaser").child(
        wrap()
            .child(head(
                ctx.t(PageKind::Features.name()),
                ctx.t(ui::FEATURES_TITLE),
                Some(ctx.t(ui::FEATURES_LEAD)),
            ))
            .child(numbered(ctx, &c::FEATURES[..6]))
            .child(div().class("center").child(button_link(
                ctx.href(PageKind::Features),
                "btn--primary",
                ctx.t(ui::LEARN_MORE),
                "✨",
            ))),
    );

    let content = main()
        .class("home")
        .child(hero)
        .child(marquee)
        .child(pillars)
        .child(stats)
        .child(demo)
        .child(controls)
        .child(parade)
        .child(worlds)
        .child(boss)
        .child(bonus)
        .child(features)
        .child(cta(ctx));
    layout(ctx, ctx.t(ui::META_TITLE), ctx.t(ui::META_DESC), content)
}

/// A phone that plays the four gestures, the hero answering each one.
fn phone(hero: &c::Hero) -> Element {
    reveal(
        div()
            .class("phone")
            .attr("aria-hidden", "true")
            .child(
                div()
                    .class("phone__screen")
                    .child(div().class("phone__lanes"))
                    .child(div().class("phone__hero").child(hero_figure(
                        hero,
                        "run",
                        "figure--phone",
                    )))
                    .child(span().class("phone__finger").text("👆"))
                    .child(span().class("phone__trail")),
            )
            .child(span().class("phone__notch")),
        0,
    )
}

fn controls_list(ctx: &Ctx<'_>) -> Element {
    ul().class("controls__list")
        .children(
            c::CONTROLS
                .iter()
                .enumerate()
                .map(|(i, (e, action, gesture))| {
                    reveal(
                        li().class("control")
                            .style(format!("--i:{i}"))
                            .child(
                                span()
                                    .class("control__key")
                                    .attr("aria-hidden", "true")
                                    .text(*e),
                            )
                            .child(strong().text(ctx.t(*action)))
                            .child(span().class("control__gesture").text(ctx.t(*gesture))),
                        i * 70,
                    )
                }),
        )
}

fn bonus_grid(ctx: &Ctx<'_>) -> Element {
    div()
        .class("bonus-grid")
        .children(c::BONUSES.iter().enumerate().map(|(i, (e, name, text))| {
            reveal(
                article()
                    .class("bonus-card")
                    .style(format!("--i:{i}"))
                    .attr("data-tilt", "")
                    .child(
                        span()
                            .class(format!("bonus-card__icon bonus-card__icon--{i}"))
                            .attr("aria-hidden", "true")
                            .text(*e),
                    )
                    .child(h3().text(ctx.t(*name)))
                    .child(p().text(ctx.t(*text))),
                (i % 4) * 70,
            )
        }))
}

/// Cards with a big animated number.
fn numbered(ctx: &Ctx<'_>, list: &[Card]) -> Element {
    ol().class("numbered")
        .children(list.iter().enumerate().map(|(i, card)| {
            reveal(
                li().class("numbered__item")
                    .style(format!("--i:{i}"))
                    .child(
                        span()
                            .class("numbered__num")
                            .attr("aria-hidden", "true")
                            .text(format!("{:02}", i + 1)),
                    )
                    .child(
                        span()
                            .class("numbered__emoji")
                            .attr("aria-hidden", "true")
                            .text(card.emoji),
                    )
                    .child(h3().text(ctx.t(card.title)))
                    .child(p().text(ctx.t(card.text))),
                (i % 3) * 90,
            )
        }))
}

fn boss_section(ctx: &Ctx<'_>) -> Element {
    let bosses = WORLDS.iter().filter_map(|w| w.boss.map(|b| (w, b)));
    section("boss", "boss")
        .child(div().class("boss__alarm").attr("aria-hidden", "true"))
        .child(
            wrap()
                .child(head(
                    "Boss Chase",
                    ctx.t(ui::BOSS_TITLE),
                    Some(ctx.t(ui::BOSS_LEAD)),
                ))
                .child(
                    div()
                        .class("chase")
                        .attr("aria-hidden", "true")
                        .child(div().class("chase__ground"))
                        .child(span().class("chase__boss").text("🤖"))
                        .child(
                            span().class("chase__rocks").children(
                                (0..5).map(|i| span().style(format!("--i:{i}")).text("☄️")),
                            ),
                        )
                        .child(div().class("chase__hero").child(hero_figure(
                            &HEROES[0],
                            "run",
                            "figure--chase",
                        )))
                        .child(
                            span()
                                .class("chase__dust")
                                .children((0..6).map(|i| span().style(format!("--i:{i}")))),
                        ),
                )
                .child(
                    ul().class("boss__list")
                        .children(bosses.enumerate().map(|(i, (w, b))| {
                            reveal(
                                li().class("boss__item")
                                    .child(emoji(w.emoji))
                                    .child(strong().text(ctx.t(b)))
                                    .child(small().text(w.name)),
                                i * 80,
                            )
                        })),
                )
                .child(chips(ctx, &c::BOSS_ACTIONS, "chips--boss")),
        )
}

fn cta(ctx: &Ctx<'_>) -> Element {
    section("", "cta").child(confetti(24)).child(
        wrap()
            .class("cta__inner")
            .child(
                div()
                    .class("cta__heroes")
                    .attr("aria-hidden", "true")
                    .children(
                        [&HEROES[1], &HEROES[0], &HEROES[7]]
                            .into_iter()
                            .enumerate()
                            .map(|(i, h)| {
                                div()
                                    .class("cta__hero")
                                    .style(format!("--i:{i}"))
                                    .child(hero_figure(h, "win", "figure--cta"))
                            }),
                    ),
            )
            .child(reveal(
                h2().class("title title--xl")
                    .child(words(ctx.t(ui::CTA_TITLE))),
                0,
            ))
            .child(reveal(p().class("lead").text(ctx.t(ui::CTA_LEAD)), 100))
            .child(reveal(
                div()
                    .class("hero__actions")
                    .child(button_link(
                        ctx.anchor(PageKind::Home, "demo"),
                        "btn--primary btn--lg",
                        ctx.t(ui::PLAY_NOW),
                        "🎮",
                    ))
                    .child(button_link(
                        ctx.href(PageKind::Roadmap),
                        "btn--ghost btn--lg",
                        ctx.t(PageKind::Roadmap.name()),
                        "🚀",
                    )),
                200,
            ))
            .child(reveal(stores(ctx), 280)),
    )
}

// ----- Heroes ---------------------------------------------------------------------------------

fn heroes_page(ctx: &Ctx<'_>) -> Page {
    let lang = ctx.lang();
    let picker = section("", "locker").child(
        wrap()
            .child(head(ctx.t(ui::PICKER_TITLE), ctx.t(ui::PICKER_LEAD), None))
            .child(reveal(
                div().child(island("heroes", lang.code(), heroes_island)),
                100,
            )),
    );
    let roster = section("roster", "roster").child(
        wrap()
            .child(head(
                ctx.t(PageKind::Heroes.name()),
                ctx.t(Tx("La collection", "The collection", "La colección")),
                Some(ctx.t(ui::HEROES_LEAD)),
            ))
            .child(
                div()
                    .class("roster__grid")
                    .children(HEROES.iter().enumerate().map(|(i, h)| {
                        reveal(
                            article()
                                .class("hero-card")
                                .id(h.id)
                                .attr("data-tilt", "")
                                .style(format!("--c:{};--c2:{}", h.tint(), h.colors.2))
                                .child(div().class("hero-card__art").child(hero_figure(
                                    h,
                                    if i % 2 == 0 { "idle" } else { "win" },
                                    "figure--card",
                                )))
                                .child(
                                    div()
                                        .class("hero-card__body")
                                        .child(span().class("badge").text(if h.level <= 1 {
                                            ctx.t(ui::FREE).to_owned()
                                        } else {
                                            format!(
                                                "{} · {} {}",
                                                ctx.t(h.rarity),
                                                ctx.t(ui::UNLOCK_AT),
                                                h.level
                                            )
                                        }))
                                        .child(h3().text(h.name))
                                        .child(p().class("hero-card__kind").text(ctx.t(h.kind)))
                                        .child(p().text(ctx.t(h.bio))),
                                ),
                            (i % 2) * 90,
                        )
                    }))
                    .children((0..2).map(|i| {
                        reveal(
                            article()
                                .class("hero-card hero-card--mystery")
                                .child(
                                    div().class("hero-card__art").child(
                                        div()
                                            .class("figure figure--card")
                                            .attr("data-anim", "idle")
                                            .html(mystery_svg()),
                                    ),
                                )
                                .child(
                                    div()
                                        .class("hero-card__body")
                                        .child(span().class("badge").text(ctx.t(ui::SOON)))
                                        .child(h3().text("???"))
                                        .child(p().text(ctx.t(c::SPECIAL_HEROES))),
                                ),
                            i * 90,
                        )
                    })),
            ),
    );
    let anims = section("", "anims").child(
        wrap()
            .child(head(
                ctx.t(ui::ANIMATIONS),
                ctx.t(Tx(
                    "Chaque héros a son style.",
                    "Every hero has their own style.",
                    "Cada héroe tiene su estilo.",
                )),
                None,
            ))
            .child(
                div()
                    .class("anim-strip")
                    .children(
                        c::HERO_ANIMS
                            .iter()
                            .enumerate()
                            .map(|(i, (anim, e, name))| {
                                reveal(
                                    div()
                                        .class("anim-strip__item")
                                        .child(hero_figure(
                                            &HEROES[i % HEROES.len()],
                                            anim,
                                            "figure--strip",
                                        ))
                                        .child(span().child(emoji(e)).text(ctx.t(*name))),
                                    i * 60,
                                )
                            }),
                    ),
            )
            .child(checklist(ctx, &c::HERO_HAS)),
    );
    let companions =
        section("companions", "companions").child(
            wrap()
                .child(head(
                    ctx.t(ui::COMPANIONS),
                    ctx.t(Tx(
                        "Jamais seul sur la piste.",
                        "Never alone on the track.",
                        "Nunca solo en la pista.",
                    )),
                    Some(ctx.t(c::FEATURES[1].text)),
                ))
                .child(div().class("companions__row").children(
                    c::COMPANIONS.iter().enumerate().map(|(i, (e, name))| {
                        reveal(
                            div()
                                .class("companion")
                                .style(format!("--i:{i}"))
                                .child(
                                    span()
                                        .class("companion__icon")
                                        .attr("aria-hidden", "true")
                                        .text(*e),
                                )
                                .child(span().text(ctx.t(*name))),
                            i * 80,
                        )
                    }),
                )),
        );
    let custom = section("custom", "custom").child(
        wrap()
            .child(head(
                ctx.t(Tx("Personnalisation", "Customization", "Personalización")),
                ctx.t(Tx(
                    "Ton héros, ton style.",
                    "Your hero, your style.",
                    "Tu héroe, tu estilo.",
                )),
                Some(ctx.t(c::CUSTOM_NOTE)),
            ))
            .child(chips(ctx, &c::CUSTOM, "chips--grid")),
    );
    let shop = section("shop", "shop").child(
        wrap()
            .child(head(ctx.t(f::SHOP), ctx.t(c::FAIR_TITLE), None))
            .child(
                div()
                    .class("shop__grid")
                    .children(c::SHOP.iter().enumerate().map(|(i, (e, name, text))| {
                        reveal(
                            article()
                                .class("shop-card")
                                .attr("data-tilt", "")
                                .child(
                                    span()
                                        .class("shop-card__icon")
                                        .attr("aria-hidden", "true")
                                        .text(*e),
                                )
                                .child(h3().text(ctx.t(*name)))
                                .child(p().text(ctx.t(*text))),
                            i * 80,
                        )
                    })),
            )
            .child(
                div()
                    .class("fair")
                    .child(chips(ctx, &c::FAIR, "chips--fair"))
                    .child(
                        ul().class("never").children(
                            c::NEVER
                                .iter()
                                .map(|t| li().child(emoji("🚫")).child(span().text(ctx.t(*t)))),
                        ),
                    ),
            ),
    );
    let content = main()
        .class("heroes-page")
        .child(page_head(
            ctx,
            PageKind::Heroes,
            ctx.t(ui::HEROES_TITLE),
            ctx.t(ui::HEROES_LEAD),
        ))
        .child(picker)
        .child(roster)
        .child(anims)
        .child(companions)
        .child(custom)
        .child(shop)
        .child(cta(ctx));
    layout(
        ctx,
        &title(ctx, PageKind::Heroes),
        ctx.t(ui::HEROES_LEAD),
        content,
    )
}

fn title(ctx: &Ctx<'_>, page: PageKind) -> String {
    format!("{} — ZOOMORA", ctx.t(page.name()))
}

// ----- Worlds ---------------------------------------------------------------------------------

fn worlds_page(ctx: &Ctx<'_>) -> Page {
    let list =
        section("", "worlds").child(wrap().children(WORLDS.iter().enumerate().map(|(i, w)| {
            let unlock = match w.level {
                Some(level) => format!("{} {level}", ctx.t(ui::UNLOCK_AT)),
                None => ctx.t(ui::EVENT_WORLD).to_owned(),
            };
            let mut info = div()
                .class("world__info")
                .child(reveal(
                    span()
                        .class("world__num")
                        .text(format!("{:02} / 08", i + 1)),
                    0,
                ))
                .child(reveal(
                    h2().class("world__name").child(emoji(w.emoji)).text(w.name),
                    60,
                ))
                .child(reveal(p().class("lead").text(ctx.t(w.text)), 120))
                .child(reveal(
                    ul().class("tags")
                        .children(w.tags.iter().map(|t| li().text(ctx.t(*t)))),
                    180,
                ))
                .child(reveal(
                    dl().class("world__facts").child(
                        div()
                            .child(dt().text(ctx.t(ui::UNLOCK)))
                            .child(dd().text(unlock)),
                    ),
                    240,
                ));
            if let Some(boss) = w.boss {
                info = info.child(reveal(
                    p().class("world__boss")
                        .child(emoji("👹"))
                        .child(strong().text(format!("{} : ", ctx.t(ui::BOSS))))
                        .text(ctx.t(boss)),
                    300,
                ));
            }
            article()
                .class(format!("world world--{}", w.id))
                .id(w.id)
                .child(reveal(scene(w, true), 0))
                .child(info)
        })));
    let has = section("", "world-has").child(
        wrap()
            .child(head(
                ctx.t(PageKind::Worlds.name()),
                ctx.t(Tx(
                    "Chaque monde contient…",
                    "Every world has…",
                    "Cada mundo tiene…",
                )),
                None,
            ))
            .child(checklist(ctx, &c::WORLD_HAS)),
    );
    let seasons = section("seasons", "seasons").child(confetti(20)).child(
        wrap()
            .child(head(
                ctx.t(f::SEASONS),
                ctx.t(Tx(
                    "Une fête à chaque saison.",
                    "A party every season.",
                    "Una fiesta cada temporada.",
                )),
                None,
            ))
            .child(
                div()
                    .class("season-grid")
                    .children(c::SEASONS.iter().enumerate().map(|(i, (e, name))| {
                        reveal(
                            div()
                                .class("season")
                                .style(format!("--i:{i}"))
                                .attr("data-tilt", "")
                                .child(
                                    span()
                                        .class("season__icon")
                                        .attr("aria-hidden", "true")
                                        .text(*e),
                                )
                                .child(strong().text(ctx.t(*name))),
                            (i % 4) * 70,
                        )
                    })),
            )
            .child(checklist(ctx, &c::SEASON_BRINGS)),
    );
    let content = main()
        .class("worlds-page")
        .child(page_head(
            ctx,
            PageKind::Worlds,
            ctx.t(ui::WORLDS_TITLE),
            ctx.t(ui::WORLDS_LEAD),
        ))
        .child(
            section("explore", "explore").child(
                wrap()
                    .child(head(
                        "3D",
                        ctx.t(Tx(
                            "Explore les mondes en 3D.",
                            "Explore the worlds in 3D.",
                            "Explora los mundos en 3D.",
                        )),
                        Some(ctx.t(Tx(
                            "Choisis un monde : un héros y court tout seul, en vraie 3D calculée par Rust et WebGL.",
                            "Pick a world: a hero runs through it on its own, in real 3D computed by Rust and WebGL.",
                            "Elige un mundo: un héroe lo recorre solo, en 3D real calculado por Rust y WebGL.",
                        ))),
                    ))
                    .child(reveal(
                        div().class("explore__frame").child(island(
                            "stage",
                            format!("{}|city|tabs", ctx.lang().code()),
                            stage,
                        )),
                        100,
                    )),
            ),
        )
        .child(list)
        .child(has)
        .child(seasons)
        .child(cta(ctx));
    layout(
        ctx,
        &title(ctx, PageKind::Worlds),
        ctx.t(ui::WORLDS_LEAD),
        content,
    )
}

// ----- Gameplay -------------------------------------------------------------------------------

fn gameplay_page(ctx: &Ctx<'_>) -> Page {
    let lead = ctx.t(Tx(
        "Le personnage court tout seul. Toi, tu choisis la trajectoire, avec des gestes simples.",
        "Your hero runs on their own. You pick the path, with simple gestures.",
        "El personaje corre solo. Tú eliges la trayectoria, con gestos sencillos.",
    ));
    let controls = section("controls", "controls").child(
        wrap()
            .child(head(
                ctx.t(Tx("Commandes", "Controls", "Controles")),
                ctx.t(Tx(
                    "Quatre gestes. Zéro tutoriel.",
                    "Four gestures. Zero tutorial.",
                    "Cuatro gestos. Cero tutorial.",
                )),
                None,
            ))
            .child(
                div()
                    .class("controls__grid")
                    .child(phone(&HEROES[1]))
                    .child(controls_list(ctx)),
            ),
    );
    let obstacles = section("obstacles", "obstacles").child(
        wrap()
            .child(head(
                ctx.t(Tx("Obstacles", "Obstacles", "Obstáculos")),
                ctx.t(Tx(
                    "Esquive tout ce qui bouge.",
                    "Dodge everything that moves.",
                    "Esquiva todo lo que se mueve.",
                )),
                Some(ctx.t(c::OBSTACLES_NOTE)),
            ))
            .child(chips(ctx, &c::OBSTACLES, "chips--grid chips--obstacles")),
    );
    let collectibles =
        section("collectibles", "collectibles").child(
            wrap()
                .child(head(
                    ctx.t(Tx("Collectibles", "Collectibles", "Coleccionables")),
                    ctx.t(Tx(
                        "Tout ce qui brille sert à quelque chose.",
                        "Everything that shines is useful.",
                        "Todo lo que brilla sirve para algo.",
                    )),
                    None,
                ))
                .child(
                    div()
                        .class("loot")
                        .children(c::COLLECTIBLES.iter().enumerate().map(
                            |(i, (e, name, use_))| {
                                reveal(
                                    div()
                                        .class("loot__item")
                                        .style(format!("--i:{i}"))
                                        .child(
                                            span()
                                                .class("loot__icon")
                                                .attr("aria-hidden", "true")
                                                .text(*e),
                                        )
                                        .child(strong().text(ctx.t(*name)))
                                        .child(span().text(ctx.t(*use_))),
                                    (i % 3) * 80,
                                )
                            },
                        )),
                ),
        );
    let bonus = section("bonus", "bonus").child(
        wrap()
            .child(head(
                "Power-ups",
                ctx.t(Tx(
                    "Douze bonus pour tout renverser.",
                    "Twelve power-ups to turn things around.",
                    "Doce potenciadores para darle la vuelta a todo.",
                )),
                Some(ctx.t(c::BONUS_NOTE)),
            ))
            .child(bonus_grid(ctx)),
    );
    let modes = section("modes", "modes").child(
        wrap()
            .child(head(
                ctx.t(f::MODES),
                ctx.t(Tx(
                    "Sept façons de courir.",
                    "Seven ways to run.",
                    "Siete formas de correr.",
                )),
                None,
            ))
            .child(
                div()
                    .class("modes__grid")
                    .children(c::MODES.iter().enumerate().map(|(i, m)| {
                        reveal(
                            article()
                                .class("mode")
                                .style(format!("--i:{i}"))
                                .child(
                                    span()
                                        .class("mode__icon")
                                        .attr("aria-hidden", "true")
                                        .text(m.emoji),
                                )
                                .child(h3().text(m.name))
                                .child(p().text(ctx.t(m.text))),
                            (i % 3) * 80,
                        )
                    })),
            ),
    );
    let missions = section("missions", "missions").child(
        wrap()
            .child(head(
                ctx.t(Tx("Missions", "Missions", "Misiones")),
                ctx.t(Tx(
                    "Toujours un objectif.",
                    "Always a goal.",
                    "Siempre un objetivo.",
                )),
                Some(ctx.t(c::MISSIONS_NOTE)),
            ))
            .child(
                div()
                    .class("missions__grid")
                    .child(
                        div()
                            .class("mission-box")
                            .child(h3().child(emoji("📅")).text(ctx.t(Tx(
                                "Quotidiennes",
                                "Daily",
                                "Diarias",
                            ))))
                            .child(checklist(ctx, &c::MISSIONS_DAILY)),
                    )
                    .child(
                        div()
                            .class("mission-box")
                            .child(h3().child(emoji("🗓️")).text(ctx.t(Tx(
                                "Hebdomadaires",
                                "Weekly",
                                "Semanales",
                            ))))
                            .child(checklist(ctx, &c::MISSIONS_WEEKLY)),
                    ),
            ),
    );
    let progression = section("progression", "progression").child(
        wrap()
            .child(head(
                ctx.t(Tx("Progression", "Progression", "Progresión")),
                ctx.t(Tx(
                    "Une carte des mondes à conquérir.",
                    "A world map to conquer.",
                    "Un mapa de mundos por conquistar.",
                )),
                Some(ctx.t(Tx(
                    "Exemple de progression, entièrement ajustable.",
                    "Example progression, fully adjustable.",
                    "Ejemplo de progresión, totalmente ajustable.",
                ))),
            ))
            .child(ol().class("path").attr("data-reveal", "").children(
                c::LEVELS.iter().enumerate().map(|(i, (lvl, e, t))| {
                    li().class("path__step")
                        .style(format!("--i:{i}"))
                        .child(
                            span()
                                .class("path__node")
                                .attr("aria-hidden", "true")
                                .text(*e),
                        )
                        .child(
                            span()
                                .class("path__level")
                                .text(format!("{} {lvl}", ctx.t(ui::UNLOCK_AT))),
                        )
                        .child(strong().text(ctx.t(*t)))
                }),
            ))
            .child(chips(
                ctx,
                &c::PROGRESSION.map(|t| ("🏅", t)),
                "chips--small",
            )),
    );
    let leaderboards = section("leaderboards", "leaderboards").child(
        wrap()
            .child(head(
                ctx.t(Tx("Classements", "Leaderboards", "Clasificaciones")),
                ctx.t(Tx(
                    "Grimpe sur le podium.",
                    "Climb the podium.",
                    "Sube al podio.",
                )),
                Some(ctx.t(c::LEADERBOARD_NOTE)),
            ))
            .child(
                div()
                    .class("podium")
                    .attr("aria-hidden", "true")
                    .child(
                        div()
                            .class("podium__step podium__step--2")
                            .child(hero_figure(&HEROES[1], "idle", "figure--podium"))
                            .child(span().text("2")),
                    )
                    .child(
                        div()
                            .class("podium__step podium__step--1")
                            .child(hero_figure(&HEROES[0], "win", "figure--podium"))
                            .child(span().text("1")),
                    )
                    .child(
                        div()
                            .class("podium__step podium__step--3")
                            .child(hero_figure(&HEROES[3], "idle", "figure--podium"))
                            .child(span().text("3")),
                    ),
            )
            .child(chips(ctx, &c::LEADERBOARDS, "chips--grid")),
    );
    let screens = section("screens", "screens").child(
        wrap()
            .child(head(
                ctx.t(Tx("Interface", "Interface", "Interfaz")),
                ctx.t(Tx(
                    "Moderne et minimaliste.",
                    "Modern and minimal.",
                    "Moderna y minimalista.",
                )),
                None,
            ))
            .child(
                div()
                    .class("screens__grid")
                    .children(c::SCREENS.iter().enumerate().map(|(i, (e, name, items))| {
                        reveal(
                            div()
                                .class("mock")
                                .style(format!("--i:{i}"))
                                .child(
                                    div()
                                        .class("mock__top")
                                        .child(emoji(e))
                                        .child(strong().text(ctx.t(*name))),
                                )
                                .child(ul().class("mock__list").children(
                                    items.iter().enumerate().map(|(j, t)| {
                                        li().style(format!("--j:{j}")).text(ctx.t(*t))
                                    }),
                                )),
                            i * 100,
                        )
                    })),
            ),
    );
    let content = main()
        .class("gameplay-page")
        .child(page_head(
            ctx,
            PageKind::Gameplay,
            ctx.t(Tx(
                "Facile à prendre en main, difficile à lâcher.",
                "Easy to pick up, hard to put down.",
                "Fácil de empezar, difícil de soltar.",
            )),
            lead,
        ))
        .child(controls)
        .child(obstacles)
        .child(collectibles)
        .child(bonus)
        .child(modes)
        .child(boss_section(ctx))
        .child(missions)
        .child(progression)
        .child(leaderboards)
        .child(screens)
        .child(cta(ctx));
    layout(ctx, &title(ctx, PageKind::Gameplay), lead, content)
}

// ----- Features -------------------------------------------------------------------------------

fn features_page(ctx: &Ctx<'_>) -> Page {
    let ideas = section("ideas", "ideas").child(wrap().child(numbered(ctx, &c::FEATURES)));
    let art = section("art", "art").child(blobs(4)).child(
        wrap()
            .child(head(ctx.t(Tx("Direction artistique", "Art direction", "Dirección artística")), ctx.t(Tx("Une identité qui donne envie de regarder.", "An identity you want to look at.", "Una identidad que da ganas de mirar.")), Some(ctx.t(Tx("Des héros reconnaissables en silhouette, avec des proportions propres à ZOOMORA.", "Heroes you recognize from their silhouette, with ZOOMORA’s own proportions.", "Héroes reconocibles por su silueta, con proporciones propias de ZOOMORA.")))))
            .child(div().class("silhouettes").attr("aria-hidden", "true").children(HEROES.iter().enumerate().map(|(i, h)| {
                div().class("silhouette").style(format!("--i:{i}")).child(hero_figure(h, "idle", "figure--silhouette"))
            })))
            .child(checklist(ctx, &c::ART))
            .child(div().class("palette").children(c::PALETTE.iter().enumerate().map(|(i, (name, hex))| {
                reveal(
                    div().class("swatch").style(format!("--c:{hex};--i:{i}")).child(strong().text(*name)).child(code().text(*hex)),
                    i * 60,
                )
            }))),
    );
    let sound = section("sound", "sound").child(
        wrap()
            .child(head(
                ctx.t(Tx("Le son", "Sound", "El sonido")),
                ctx.t(Tx(
                    "Une identité sonore complète.",
                    "A complete sound identity.",
                    "Una identidad sonora completa.",
                )),
                None,
            ))
            .child(
                div()
                    .class("eq")
                    .attr("aria-hidden", "true")
                    .children((0..24).map(|i| span().style(format!("--i:{i}")))),
            )
            .child(chips(ctx, &c::SOUND, "chips--grid")),
    );
    let tech = section("tech", "tech").child(
        wrap()
            .child(head(
                "iOS & Android",
                ctx.t(Tx(
                    "Conçu nativement pour le mobile.",
                    "Built natively for mobile.",
                    "Diseñado de forma nativa para móvil.",
                )),
                None,
            ))
            .child(
                div()
                    .class("platforms")
                    .children(c::PLATFORMS.iter().enumerate().map(|(i, (e, name, text))| {
                        reveal(
                            article()
                                .class("platform")
                                .attr("data-tilt", "")
                                .child(
                                    span()
                                        .class("platform__icon")
                                        .attr("aria-hidden", "true")
                                        .text(*e),
                                )
                                .child(h3().text(*name))
                                .child(p().text(ctx.t(*text))),
                            i * 100,
                        )
                    })),
            )
            .child(chips(ctx, &c::TECH, "chips--grid")),
    );
    let content = main()
        .class("features-page")
        .child(page_head(
            ctx,
            PageKind::Features,
            ctx.t(ui::FEATURES_TITLE),
            ctx.t(ui::FEATURES_LEAD),
        ))
        .child(ideas)
        .child(art)
        .child(sound)
        .child(tech)
        .child(cta(ctx));
    layout(
        ctx,
        &title(ctx, PageKind::Features),
        ctx.t(ui::FEATURES_LEAD),
        content,
    )
}

// ----- Version 1 -------------------------------------------------------------------------------

fn roadmap_page(ctx: &Ctx<'_>) -> Page {
    let v1 = section("v1", "v1").child(
        wrap()
            .child(head(
                "ZOOMORA V1",
                ctx.t(Tx(
                    "Un vrai jeu dès le premier jour.",
                    "A real game from day one.",
                    "Un juego de verdad desde el primer día.",
                )),
                Some(ctx.t(c::V1_LEAD)),
            ))
            .child(
                div()
                    .class("v1__grid")
                    .children(c::V1.iter().enumerate().map(|(i, (e, name, value))| {
                        let numeric = value.parse::<u32>().ok();
                        let num = match numeric {
                            Some(n) => strong()
                                .class("v1__value")
                                .attr("data-count", n.to_string())
                                .text(*value),
                            None => strong().class("v1__value v1__value--check").text(*value),
                        };
                        reveal(
                            div()
                                .class("v1__item")
                                .style(format!(
                                    "--i:{i};--fill:{}",
                                    numeric.map_or(100, |n| (n * 3).min(100))
                                ))
                                .child(
                                    span()
                                        .class("v1__icon")
                                        .attr("aria-hidden", "true")
                                        .text(*e),
                                )
                                .child(span().class("v1__name").text(ctx.t(*name)))
                                .child(num)
                                .child(span().class("v1__bar").attr("aria-hidden", "true")),
                            (i % 4) * 60,
                        )
                    })),
            ),
    );
    let steps = section("steps", "steps").child(
        wrap()
            .child(head(
                ctx.t(Tx("Étapes", "Milestones", "Etapas")),
                ctx.t(Tx(
                    "De l’idée à ton écran d’accueil.",
                    "From idea to your home screen.",
                    "De la idea a tu pantalla de inicio.",
                )),
                None,
            ))
            .child(
                ol().class("timeline")
                    .children(c::STEPS.iter().enumerate().map(|(i, (e, name, text))| {
                        reveal(
                            li().class("timeline__step")
                                .class_if_static(i == 0, "is-done")
                                .style(format!("--i:{i}"))
                                .child(
                                    span()
                                        .class("timeline__dot")
                                        .attr("aria-hidden", "true")
                                        .text(*e),
                                )
                                .child(h3().text(ctx.t(*name)))
                                .child(p().text(ctx.t(*text))),
                            i * 100,
                        )
                    })),
            ),
    );
    let content = main()
        .class("roadmap-page")
        .child(page_head(
            ctx,
            PageKind::Roadmap,
            ctx.t(Tx(
                "Ce que contiendra la version 1.",
                "What version 1 will hold.",
                "Lo que tendrá la versión 1.",
            )),
            ctx.t(c::V1_LEAD),
        ))
        .child(v1)
        .child(steps)
        .child(cta(ctx));
    layout(
        ctx,
        &title(ctx, PageKind::Roadmap),
        ctx.t(c::V1_LEAD),
        content,
    )
}

// ----- FAQ, press, legal ------------------------------------------------------------------------

fn faq_page(ctx: &Ctx<'_>) -> Page {
    let lead = ctx.t(Tx(
        "Tout ce que tu veux savoir sur ZOOMORA.",
        "Everything you want to know about ZOOMORA.",
        "Todo lo que quieres saber sobre ZOOMORA.",
    ));
    let list = section("", "faq").child(wrap().class("wrap--narrow").children(
        c::FAQ.iter().enumerate().map(|(i, (q, a))| {
            reveal(
                details()
                    .class("faq__item")
                    .child(
                        summary()
                            .child(span().text(ctx.t(*q)))
                            .child(span().class("faq__plus").attr("aria-hidden", "true")),
                    )
                    .child(p().text(ctx.t(*a))),
                (i % 5) * 50,
            )
        }),
    ));
    let content = main()
        .class("faq-page")
        .child(page_head(
            ctx,
            PageKind::Faq,
            ctx.t(PageKind::Faq.name()),
            lead,
        ))
        .child(list)
        .child(cta(ctx));
    layout(ctx, &title(ctx, PageKind::Faq), lead, content)
}

fn press_page(ctx: &Ctx<'_>) -> Page {
    let lead = ctx.t(Tx(
        "La présentation officielle de ZOOMORA.",
        "ZOOMORA’s official presentation.",
        "La presentación oficial de ZOOMORA.",
    ));
    let about = section("about", "press").child(
        wrap()
            .class("wrap--narrow")
            .child(reveal(
                div()
                    .class("press__logo")
                    .html(logo_svg("logo logo--press")),
                0,
            ))
            .child(reveal(p().class("press__tagline").text(c::TAGLINE), 80))
            .children(
                c::PRESS_TEXT
                    .iter()
                    .enumerate()
                    .map(|(i, t)| reveal(p().class("press__text").text(ctx.t(*t)), 120 + i * 60)),
            ),
    );
    let kit = section("kit", "kit").child(
        wrap()
            .child(head(
                ctx.t(f::PRESS_KIT),
                ctx.t(Tx("En un coup d’œil", "At a glance", "De un vistazo")),
                None,
            ))
            .child(
                dl().class("facts")
                    .children(c::FACTS.iter().enumerate().map(|(i, (k, v))| {
                        reveal(
                            div()
                                .class("fact")
                                .child(dt().text(ctx.t(*k)))
                                .child(dd().text(ctx.t(*v))),
                            i * 60,
                        )
                    })),
            )
            .child(
                div()
                    .class("palette")
                    .children(c::PALETTE.iter().enumerate().map(|(i, (name, hex))| {
                        reveal(
                            div()
                                .class("swatch")
                                .style(format!("--c:{hex};--i:{i}"))
                                .child(strong().text(*name))
                                .child(code().text(*hex)),
                            i * 60,
                        )
                    })),
            )
            .child(
                div()
                    .class("kit__downloads")
                    .child(button_link(
                        link("/assets/logo.svg"),
                        "btn--ghost",
                        ctx.t(f::LOGO),
                        "🖼️",
                    ))
                    .child(button_link(
                        link("/assets/icon.svg"),
                        "btn--ghost",
                        "Icon (SVG)",
                        "🟪",
                    ))
                    .child(button_link(
                        link("/assets/og-image.png"),
                        "btn--ghost",
                        "Key art (PNG)",
                        "🖼️",
                    )),
            )
            .child(div().class("lineup").attr("aria-hidden", "true").children(
                HEROES.iter().enumerate().map(|(i, h)| {
                    div()
                        .class("lineup__hero")
                        .style(format!("--i:{i}"))
                        .child(hero_figure(h, "win", "figure--lineup"))
                }),
            )),
    );
    let content = main()
        .class("press-page")
        .child(page_head(ctx, PageKind::Press, "ZOOMORA", lead))
        .child(about)
        .child(kit);
    layout(ctx, &title(ctx, PageKind::Press), lead, content)
}

fn text_page(ctx: &Ctx<'_>, page: PageKind, blocks: &[(Tx, Tx)]) -> Page {
    let lead = ctx.t(match page {
        PageKind::Privacy => c::PRIVACY[0].1,
        _ => Tx(
            "Les informations légales du site ZOOMORA.",
            "The legal information of the ZOOMORA website.",
            "La información legal del sitio ZOOMORA.",
        ),
    });
    let body = section("", "prose").child(wrap().class("wrap--narrow").children(
        blocks.iter().enumerate().map(|(i, (h, t))| {
            reveal(
                div()
                    .class("prose__block")
                    .child(h2().text(ctx.t(*h)))
                    .child(p().text(ctx.t(*t))),
                i * 60,
            )
        }),
    ));
    let name = ctx.t(page.name());
    let content = main()
        .class("text-page")
        .child(page_head(ctx, page, name, lead))
        .child(body);
    layout(ctx, &title(ctx, page), lead, content)
}

pub fn not_found(ctx: &Ctx<'_>) -> Page {
    let content = main().class("lost").child(
        section("", "lost__inner").child(confetti(14)).child(
            wrap()
                .child(
                    div()
                        .class("lost__hero")
                        .child(hero_figure(&HEROES[0], "fall", "figure--lost"))
                        .child(span().class("lost__q").text("?")),
                )
                .child(p().class("lost__code").child(bouncy("404", "lost__num")))
                .child(h1().class("title").child(words(ctx.t(ui::NOT_FOUND_TITLE))))
                .child(p().class("lead").text(ctx.t(ui::NOT_FOUND_TEXT)))
                .child(div().class("hero__actions").child(button_link(
                    ctx.href(PageKind::Home),
                    "btn--primary btn--lg",
                    ctx.t(ui::BACK_HOME),
                    "🏠",
                ))),
        ),
    );
    layout(
        ctx,
        &title(ctx, PageKind::NotFound),
        ctx.t(ui::NOT_FOUND_TEXT),
        content,
    )
    .status(404)
}

/// The page a static host serves at the root (`target` empty) and for an unknown
/// address (`target` = `404/`): the browser bundle sends the visitor to their language
/// (`data-lang-redirect`), and every language is linked.
pub fn language_picker(site: &Site, origin: &str, target: &str) -> Page {
    let ctx = Ctx {
        site,
        route: Route::new(Lang::Fr, PageKind::NotFound),
        origin: origin.to_owned(),
    };
    let content = main()
        .class("lost")
        .attr("data-lang-redirect", target.to_owned())
        .child(
            section("", "lost__inner").child(confetti(14)).child(
                wrap()
                    .child(div().class("lost__hero").child(hero_figure(
                        &HEROES[0],
                        "run",
                        "figure--lost",
                    )))
                    .child(
                        h1().class("title")
                            .child(bouncy("ZOOMORA", "lost__num lost__brand")),
                    )
                    .child(
                        p().class("lead")
                            .text(Lang::ALL.map(|l| ui::CHOOSE_LANG.get(l)).join(" · ")),
                    )
                    .child(div().class("hero__actions").children(Lang::ALL.map(|l| {
                        button_link(
                            link(&format!("/{}/{target}", l.code())),
                            "btn--ghost btn--lg",
                            l.name(),
                            l.flag(),
                        )
                        .attr("hreflang", l.code())
                        .attr("lang", l.code())
                    })))
                    // The bundle only loads on pages with islands.
                    .child(
                        div()
                            .class("visually-hidden")
                            .child(island("install", "fr", install)),
                    ),
            ),
        );
    let fallback = link(&format!("/fr/{target}"));
    layout(&ctx, "ZOOMORA", ctx.t(ui::META_DESC), content).head(format!(
        r#"<noscript><meta http-equiv="refresh" content="0; url={fallback}"/></noscript>"#
    ))
}

/// The page of a route.
pub fn render(ctx: &Ctx<'_>) -> Page {
    match ctx.route.page {
        PageKind::Home => home(ctx),
        PageKind::Heroes => heroes_page(ctx),
        PageKind::Worlds => worlds_page(ctx),
        PageKind::Gameplay => gameplay_page(ctx),
        PageKind::Features => features_page(ctx),
        PageKind::Roadmap => roadmap_page(ctx),
        PageKind::Faq => faq_page(ctx),
        PageKind::Press => press_page(ctx),
        PageKind::Privacy => text_page(ctx, PageKind::Privacy, &c::PRIVACY),
        PageKind::Legal => text_page(ctx, PageKind::Legal, &c::LEGAL),
        PageKind::NotFound => not_found(ctx),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_year_is_sensible() {
        let y = year();
        assert!((2025..2200).contains(&y), "{y}");
    }
}
