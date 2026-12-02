//! The pages of the site and their addresses: `/{lang}/` and `/{lang}/{page}/`.

use std::sync::RwLock;

use crate::i18n::{Lang, Tx};

/// The path the site is published under (`""` on Heroku, `/ZOOMORA` on GitHub Pages).
static BASE: RwLock<String> = RwLock::new(String::new());

/// Sets the base path (`""` or `/ZOOMORA`).
pub fn set_base(base: &str) {
    let base = base.trim().trim_end_matches('/');
    let base = if base.is_empty() || base.starts_with('/') {
        base.to_owned()
    } else {
        format!("/{base}")
    };
    if let Ok(mut b) = BASE.write() {
        *b = base;
    }
}

pub fn base() -> String {
    BASE.read().map(|b| b.clone()).unwrap_or_default()
}

/// An absolute path of the site behind the base path.
pub fn link(path: &str) -> String {
    format!("{}{path}", base())
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Page {
    Home,
    Heroes,
    Worlds,
    Gameplay,
    Features,
    Roadmap,
    Faq,
    Press,
    Privacy,
    Legal,
    NotFound,
}

impl Page {
    /// Every page with an address.
    pub const ALL: [Page; 10] = [
        Page::Home,
        Page::Heroes,
        Page::Worlds,
        Page::Gameplay,
        Page::Features,
        Page::Roadmap,
        Page::Faq,
        Page::Press,
        Page::Privacy,
        Page::Legal,
    ];

    /// The pages of the main navigation.
    pub const NAV: [Page; 5] = [
        Page::Heroes,
        Page::Worlds,
        Page::Gameplay,
        Page::Features,
        Page::Roadmap,
    ];

    pub const fn slug(self) -> &'static str {
        match self {
            Page::Home => "",
            Page::Heroes => "heroes",
            Page::Worlds => "worlds",
            Page::Gameplay => "gameplay",
            Page::Features => "features",
            Page::Roadmap => "roadmap",
            Page::Faq => "faq",
            Page::Press => "press",
            Page::Privacy => "privacy",
            Page::Legal => "legal",
            Page::NotFound => "404",
        }
    }

    pub fn from_slug(slug: &str) -> Option<Page> {
        Page::ALL.into_iter().find(|p| p.slug() == slug)
    }

    /// The name of the page in the menus.
    pub const fn name(self) -> Tx {
        match self {
            Page::Home => Tx("Accueil", "Home", "Inicio"),
            Page::Heroes => Tx("Héros", "Heroes", "Héroes"),
            Page::Worlds => Tx("Mondes", "Worlds", "Mundos"),
            Page::Gameplay => Tx("Gameplay", "Gameplay", "Jugabilidad"),
            Page::Features => Tx("Originalités", "Features", "Novedades"),
            Page::Roadmap => Tx("Version 1", "Version 1", "Versión 1"),
            Page::Faq => Tx("FAQ", "FAQ", "Preguntas"),
            Page::Press => Tx("Presse", "Press", "Prensa"),
            Page::Privacy => Tx("Confidentialité", "Privacy", "Privacidad"),
            Page::Legal => Tx("Mentions légales", "Legal notice", "Aviso legal"),
            Page::NotFound => Tx("Page introuvable", "Page not found", "Página no encontrada"),
        }
    }

    /// The emoji of the page in the menus.
    pub const fn emoji(self) -> &'static str {
        match self {
            Page::Home => "🏠",
            Page::Heroes => "🦊",
            Page::Worlds => "🌍",
            Page::Gameplay => "🎮",
            Page::Features => "✨",
            Page::Roadmap => "🚀",
            Page::Faq => "💬",
            Page::Press => "📰",
            Page::Privacy => "🔒",
            Page::Legal => "⚖️",
            Page::NotFound => "🕳️",
        }
    }
}

/// A page in a language.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct Route {
    pub lang: Lang,
    pub page: Page,
}

impl Route {
    pub const fn new(lang: Lang, page: Page) -> Route {
        Route { lang, page }
    }

    /// Every page in every language.
    pub fn all() -> impl Iterator<Item = Route> {
        Lang::ALL.into_iter().flat_map(|lang| {
            Page::ALL
                .into_iter()
                .map(move |page| Route::new(lang, page))
        })
    }

    /// `/fr/` or `/fr/heroes/`, without the base path.
    pub fn path(self) -> String {
        match self.page {
            Page::Home => format!("/{}/", self.lang.code()),
            page => format!("/{}/{}/", self.lang.code(), page.slug()),
        }
    }

    /// The link to the page, with the base path.
    pub fn href(self) -> String {
        link(&self.path())
    }

    pub const fn with_lang(self, lang: Lang) -> Route {
        Route::new(lang, self.page)
    }

    /// The route of a path (without the base path): `/fr/`, `/en/worlds/`…
    pub fn parse(path: &str) -> Option<Route> {
        let mut parts = path.trim_matches('/').split('/');
        let lang = Lang::parse(parts.next()?)?;
        let page = match parts.next() {
            None | Some("") => Page::Home,
            Some(slug) => Page::from_slug(slug).unwrap_or(Page::NotFound),
        };
        if parts.next().is_some() {
            return Some(Route::new(lang, Page::NotFound));
        }
        Some(Route::new(lang, page))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_round_trip() {
        for route in Route::all() {
            assert_eq!(Route::parse(&route.path()), Some(route));
        }
        assert_eq!(Route::parse("/de/"), None);
        assert_eq!(
            Route::parse("/es/nope/").map(|r| r.page),
            Some(Page::NotFound)
        );
        assert_eq!(Route::all().count(), 30);
    }
}
