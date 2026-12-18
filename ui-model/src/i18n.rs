//! Sealwax's own words in the user's language (ADR-033): Fluent catalogs, one per language,
//! built into the binary from `ui-model/i18n/<tag>.ftl`. English is the source catalog; a
//! message a translation lacks, or one it can't format, comes from English. The language is
//! set once, when Sealwax starts ([`set_language`]); until then, and in tests, it is English.
//!
//! Words are looked up with [`tr!`](crate::tr): `tr!("action-archive")`,
//! `tr!("list-selected", count = 3)`. Plurals and word order belong to the catalogs, so a
//! sentence is one message with its variables, never pieces joined in code.

use std::borrow::Cow;
use std::sync::OnceLock;

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource};

pub use sealwax_domain::language::{Language, LanguageChoice, LocaleEnv};

/// A message's variables, as [`tr!`](crate::tr) builds them.
pub type Args<'a> = FluentArgs<'a>;

/// The English catalog, the source of every other one.
pub const ENGLISH: &str = include_str!("../i18n/en.ftl");

/// Norwegian Bokmål (ADR-033).
pub const NORWEGIAN_BOKMAL: &str = include_str!("../i18n/nb.ftl");

/// Simplified Chinese.
pub const SIMPLIFIED_CHINESE: &str = include_str!("../i18n/zh-CN.ftl");

/// French.
pub const FRENCH: &str = include_str!("../i18n/fr.ftl");

/// The catalogs the maintainer keeps complete: the catalog tests fail when English has a
/// message one of them lacks, so a new word can't fall back to English unnoticed. Other
/// catalogs may leave messages out (English shows for them).
pub const COMPLETE: [Language; 1] = [Language::NorwegianBokmal];

/// The catalog's source for `language`; the pseudo-locale is English, rewritten as it is
/// formatted.
pub const fn source(language: Language) -> &'static str {
    match language {
        Language::English | Language::Pseudo => ENGLISH,
        Language::NorwegianBokmal => NORWEGIAN_BOKMAL,
        Language::SimplifiedChinese => SIMPLIFIED_CHINESE,
        Language::French => FRENCH,
    }
}

/// Looks up a message in the language in use: `tr!("id")` or `tr!("id", name = value, ...)`,
/// each value a string or a number (`$name` in the catalog).
#[macro_export]
macro_rules! tr {
    ($id:expr $(,)?) => {
        $crate::i18n::text($id)
    };
    ($id:expr, $($name:ident = $value:expr),+ $(,)?) => {{
        let mut args = $crate::i18n::Args::new();
        $(args.set(stringify!($name), $value);)+
        $crate::i18n::text_with($id, &args)
    }};
}

static LANGUAGE: OnceLock<Language> = OnceLock::new();

/// Sets the language for the rest of the process. Only the first call counts: the catalogs
/// change at the next start. Returns whether `language` is the one in use.
pub fn set_language(language: Language) -> bool {
    *LANGUAGE.get_or_init(|| language) == language
}

/// The language in use: English until [`set_language`].
pub fn language() -> Language {
    LANGUAGE.get().copied().unwrap_or_default()
}

/// The message `id` in the language in use.
pub fn text(id: &str) -> String {
    text_in(language(), id, None)
}

/// The message `id` with its variables, in the language in use.
pub fn text_with(id: &str, args: &Args<'_>) -> String {
    text_in(language(), id, Some(args))
}

/// The message `id` in `language`: from its catalog, else from English, else the id itself
/// (a key English lacks is a mistake the catalog test finds).
pub fn text_in(language: Language, id: &str, args: Option<&Args<'_>>) -> String {
    let chosen = catalog(language);
    if let Some(text) = chosen.format(id, args) {
        return if chosen.pseudo {
            pseudo_wrap(&text)
        } else {
            text
        };
    }
    if language != Language::English
        && let Some(text) = catalog(Language::English).format(id, args)
    {
        return text;
    }
    id.to_owned()
}

/// Whether the English catalog has the message `id`.
pub fn has(id: &str) -> bool {
    catalog(Language::English).bundle.has_message(id)
}

struct Catalog {
    bundle: FluentBundle<FluentResource>,
    pseudo: bool,
    /// Whether a message that formats with errors is still shown: English's is (it has no
    /// fallback); a translation's falls back to English.
    lenient: bool,
}

impl Catalog {
    fn new(language: Language) -> Self {
        let tag = match language {
            Language::Pseudo => Language::English.tag(),
            other => other.tag(),
        };
        let mut bundle = FluentBundle::new_concurrent(vec![tag.parse().unwrap_or_default()]);
        // Isolation marks only matter beside right-to-left text, and no catalog is one yet.
        bundle.set_use_isolating(false);
        let pseudo = language == Language::Pseudo;
        if pseudo {
            bundle.set_transform(Some(pseudo_text));
        }
        // A catalog with a mistake keeps the messages it could read; the catalog test fails.
        let resource = FluentResource::try_new(source(language).to_owned())
            .unwrap_or_else(|(resource, _)| resource);
        let _ = bundle.add_resource(resource);
        Self {
            bundle,
            pseudo,
            lenient: matches!(language, Language::English | Language::Pseudo),
        }
    }

    fn format(&self, id: &str, args: Option<&Args<'_>>) -> Option<String> {
        let pattern = self.bundle.get_message(id)?.value()?;
        let mut errors = Vec::new();
        let text = self.bundle.format_pattern(pattern, args, &mut errors);
        (errors.is_empty() || self.lenient).then(|| text.into_owned())
    }
}

fn catalog(language: Language) -> &'static Catalog {
    static ENGLISH_CATALOG: OnceLock<Catalog> = OnceLock::new();
    static PSEUDO_CATALOG: OnceLock<Catalog> = OnceLock::new();
    static NORWEGIAN_BOKMAL_CATALOG: OnceLock<Catalog> = OnceLock::new();
    static SIMPLIFIED_CHINESE_CATALOG: OnceLock<Catalog> = OnceLock::new();
    static FRENCH_CATALOG: OnceLock<Catalog> = OnceLock::new();
    let cell = match language {
        Language::English => &ENGLISH_CATALOG,
        Language::NorwegianBokmal => &NORWEGIAN_BOKMAL_CATALOG,
        Language::SimplifiedChinese => &SIMPLIFIED_CHINESE_CATALOG,
        Language::French => &FRENCH_CATALOG,
        Language::Pseudo => &PSEUDO_CATALOG,
    };
    cell.get_or_init(|| Catalog::new(language))
}

/// The pseudo-locale's letters: English's with accents, so text that skipped the catalogs
/// stands out, and still readable.
fn pseudo_text(text: &str) -> Cow<'_, str> {
    let mut out = String::with_capacity(text.len() * 2);
    // Pango markup and entities stay as they are.
    let mut in_tag = false;
    let mut in_entity = false;
    for c in text.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            '&' => in_entity = true,
            ';' if in_entity => in_entity = false,
            _ => {}
        }
        if in_tag || in_entity || c == '>' || c == ';' {
            out.push(c);
            continue;
        }
        out.push(match c {
            'a' => 'à',
            'c' => 'ç',
            'e' => 'é',
            'i' => 'ï',
            'l' => 'ľ',
            'n' => 'ñ',
            'o' => 'ö',
            's' => 'š',
            'u' => 'û',
            'w' => 'ŵ',
            'x' => 'ẋ',
            'y' => 'ý',
            'z' => 'ž',
            'A' => 'Å',
            'C' => 'Ç',
            'E' => 'É',
            'I' => 'Î',
            'N' => 'Ñ',
            'O' => 'Ö',
            'S' => 'Ŝ',
            'U' => 'Ü',
            'Y' => 'Ý',
            other => other,
        });
    }
    Cow::Owned(out)
}

/// A pseudo-locale message: in brackets, about a third longer, as many translations are. A
/// message inside it (a variable holding another message, already lengthened) doesn't count
/// again, so nesting doesn't lengthen a line more than a translation would.
fn pseudo_wrap(text: &str) -> String {
    let mut depth = 0_usize;
    let mut own = 0;
    for c in text.chars() {
        match c {
            '[' => depth += 1,
            ']' => depth = depth.saturating_sub(1),
            _ if depth == 0 => own += 1,
            _ => {}
        }
    }
    let padding = (own * 3 / 10).max(1);
    format!("[{text} {}]", "~".repeat(padding))
}

#[cfg(test)]
mod tests;
