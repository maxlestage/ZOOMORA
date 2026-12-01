//! The three languages of the site and the translated texts.

/// A language of the site.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Lang {
    Fr,
    En,
    Es,
}

impl Lang {
    /// Every language, French first (the default).
    pub const ALL: [Lang; 3] = [Lang::Fr, Lang::En, Lang::Es];

    pub const fn code(self) -> &'static str {
        match self {
            Lang::Fr => "fr",
            Lang::En => "en",
            Lang::Es => "es",
        }
    }

    /// The name of the language, in that language.
    pub const fn name(self) -> &'static str {
        match self {
            Lang::Fr => "Français",
            Lang::En => "English",
            Lang::Es => "Español",
        }
    }

    pub const fn flag(self) -> &'static str {
        match self {
            Lang::Fr => "🇫🇷",
            Lang::En => "🇬🇧",
            Lang::Es => "🇪🇸",
        }
    }

    /// The Open Graph locale.
    pub const fn locale(self) -> &'static str {
        match self {
            Lang::Fr => "fr_FR",
            Lang::En => "en_US",
            Lang::Es => "es_ES",
        }
    }

    pub fn parse(code: &str) -> Option<Lang> {
        Lang::ALL.into_iter().find(|l| l.code() == code)
    }
}

/// The preferred language of an `Accept-Language` header (French by default).
pub fn pick_lang(accept: &str) -> Lang {
    let mut best: Option<(f32, Lang)> = None;
    for part in accept.split(',') {
        let mut pieces = part.trim().split(';');
        let tag = pieces.next().unwrap_or("").trim().to_ascii_lowercase();
        let q = pieces
            .find_map(|p| p.trim().strip_prefix("q="))
            .and_then(|q| q.parse::<f32>().ok())
            .unwrap_or(1.0);
        let Some(lang) = tag.get(..2).and_then(Lang::parse) else {
            continue;
        };
        if best.is_none_or(|(b, _)| q > b) {
            best = Some((q, lang));
        }
    }
    best.map_or(Lang::Fr, |(_, l)| l)
}

/// A text in French, English and Spanish.
#[derive(Clone, Copy, Debug)]
pub struct Tx(pub &'static str, pub &'static str, pub &'static str);

impl Tx {
    pub const fn get(&self, lang: Lang) -> &'static str {
        match lang {
            Lang::Fr => self.0,
            Lang::En => self.1,
            Lang::Es => self.2,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_the_preferred_language() {
        assert_eq!(pick_lang(""), Lang::Fr);
        assert_eq!(pick_lang("en-US,en;q=0.9"), Lang::En);
        assert_eq!(pick_lang("de-DE,es;q=0.8,en;q=0.5"), Lang::Es);
        assert_eq!(pick_lang("it"), Lang::Fr);
    }
}
