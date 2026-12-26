//! StatLab's pages built at build time (see "Architecture" in CLAUDE.md): the how-to-use guide the
//! app opens from Help (`guide`), and the Learn site (`site`): its articles, hubs, 404 page, sitemap
//! and robots.txt, with the charts and interactive demos drawn into them. The demos' sliders run in
//! the browser on the same code (`demos`, built into its own WebAssembly by statlab-web's `learn`
//! feature), so what the page shows before and after they start is the same.

pub mod articles;
pub mod charts;
pub mod demo_models;
pub mod demos;
pub mod formula_sections;
pub mod glossary;
pub mod guide;
pub mod learning;
pub mod markdown;
pub mod names;
pub mod pages;
pub mod plain_words;
pub mod reference;
pub mod site;

/// The languages of the Learn site.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Lang {
    En,
    Es,
}

impl Lang {
    /// "en" or "es".
    pub fn code(self) -> &'static str {
        self.pick("en", "es")
    }

    /// The English or the Spanish of a pair.
    pub fn pick<T>(self, en: T, es: T) -> T {
        match self {
            Lang::En => en,
            Lang::Es => es,
        }
    }

    pub fn other(self) -> Lang {
        self.pick(Lang::Es, Lang::En)
    }
}

/// `escapeHtml` of v1's Learn site: &, <, > and ".
pub fn escape_html(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
    out
}

impl From<Lang> for statlab_report::i18n::Lang {
    fn from(lang: Lang) -> Self {
        match lang {
            Lang::En => statlab_report::i18n::Lang::En,
            Lang::Es => statlab_report::i18n::Lang::Es,
        }
    }
}
