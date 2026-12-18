//! The languages Sealwax's own words come in (ADR-033) and `config.toml`'s choice among them.
//! Plain values: the catalogs and the lookup are `sealwax-ui-model`'s (`i18n`), and the app
//! reads the environment for "system".

/// A language with a catalog. English is the source catalog and every other one's fallback.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Language {
    #[default]
    English,
    /// Norwegian Bokmål, kept complete by the maintainer (ADR-033).
    NorwegianBokmal,
    /// Simplified Chinese.
    SimplifiedChinese,
    /// French.
    French,
    /// English, accented and lengthened, inside brackets (`[Ŝéàľŵàẋ ~~]`): for finding words
    /// that don't come from a catalog and labels too narrow for longer translations. Never
    /// offered in the app; `language = "pseudo"` in `config.toml` turns it on.
    Pseudo,
}

impl Language {
    /// The languages the Language dialog offers, in its order.
    pub const LISTED: [Self; 4] = [
        Self::English,
        Self::NorwegianBokmal,
        Self::SimplifiedChinese,
        Self::French,
    ];

    /// Every language, the pseudo-locale too.
    pub const ALL: [Self; 5] = [
        Self::English,
        Self::NorwegianBokmal,
        Self::SimplifiedChinese,
        Self::French,
        Self::Pseudo,
    ];

    /// The tag `config.toml` writes: a BCP 47 language tag, as Fluent and the catalogs' file
    /// names use it.
    pub const fn tag(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::NorwegianBokmal => "nb",
            Self::SimplifiedChinese => "zh-CN",
            Self::French => "fr",
            Self::Pseudo => "pseudo",
        }
    }

    /// The language's name in itself, as the Language dialog lists it.
    pub const fn native_name(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::NorwegianBokmal => "Norsk bokmål",
            Self::SimplifiedChinese => "简体中文",
            Self::French => "Français",
            Self::Pseudo => "[Ƥšéûðö]",
        }
    }

    /// The value for `LANGUAGE`, gettext's list, so GTK's and libadwaita's own words follow a
    /// language chosen in `config.toml`. The pseudo-locale's are English.
    pub const fn gettext_list(self) -> &'static str {
        match self {
            Self::English | Self::Pseudo => "en",
            Self::NorwegianBokmal => "nb_NO:nb:no_NO:no",
            Self::SimplifiedChinese => "zh_CN:zh",
            Self::French => "fr_FR:fr",
        }
    }

    /// The language `config.toml` names with `tag`, ignoring case and `-` against `_`.
    pub fn from_tag(tag: &str) -> Option<Self> {
        let tag = tag.trim();
        Self::ALL
            .into_iter()
            .find(|language| same_tag(language.tag(), tag))
    }

    /// The language a POSIX locale name or a `LANGUAGE` entry asks for (`nb_NO.UTF-8`,
    /// `en_GB`, `en`), when a catalog has it; `C` and `POSIX` are English.
    pub fn from_locale(locale: &str) -> Option<Self> {
        let name = locale.split(['.', '@']).next().unwrap_or_default().trim();
        if name.is_empty() {
            return None;
        }
        if name == "C" || name == "POSIX" {
            return Some(Self::English);
        }
        let mut subtags = name.split(['_', '-']);
        let primary = subtags.next().unwrap_or_default();
        // "no" is Norwegian before Bokmål and Nynorsk had codes of their own; it was Bokmål.
        if primary.eq_ignore_ascii_case("no") {
            return Some(Self::NorwegianBokmal);
        }
        // Chinese defaults to Simplified when neither a script nor a region is specified.
        if primary.eq_ignore_ascii_case("zh")
            && subtags.next().is_none_or(|subtag| {
                ["Hans", "CN", "SG"]
                    .into_iter()
                    .any(|simplified| subtag.eq_ignore_ascii_case(simplified))
            })
        {
            return Some(Self::SimplifiedChinese);
        }
        Self::LISTED
            .into_iter()
            .find(|language| same_tag(language.tag(), name) || same_tag(language.tag(), primary))
    }
}

fn same_tag(a: &str, b: &str) -> bool {
    a.len() == b.len()
        && a.chars().zip(b.chars()).all(|(a, b)| {
            a.eq_ignore_ascii_case(&b) || (matches!(a, '-' | '_') && matches!(b, '-' | '_'))
        })
}

/// `[appearance] language`: "system" (the default) or a language's tag.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum LanguageChoice {
    /// The desktop's language, from `LANGUAGE`, `LC_ALL`, `LC_MESSAGES` and `LANG`.
    #[default]
    System,
    Fixed(Language),
}

impl LanguageChoice {
    /// The value `config.toml` writes.
    pub const fn tag(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Fixed(language) => language.tag(),
        }
    }

    pub fn from_tag(tag: &str) -> Option<Self> {
        if tag.trim().eq_ignore_ascii_case("system") {
            Some(Self::System)
        } else {
            Language::from_tag(tag).map(Self::Fixed)
        }
    }
}

/// The locale variables "system" reads, as gettext does: `LANGUAGE` (a list separated by
/// colons) first, then `LC_ALL`, `LC_MESSAGES` and `LANG`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LocaleEnv {
    pub language: Option<String>,
    pub lc_all: Option<String>,
    pub lc_messages: Option<String>,
    pub lang: Option<String>,
}

impl LocaleEnv {
    /// The first language with a catalog the variables ask for, else English. As in gettext,
    /// `LANGUAGE` counts only when the locale isn't `C` or `POSIX`, and an empty variable is
    /// skipped.
    pub fn language(&self) -> Language {
        let set = |value: &Option<String>| value.clone().filter(|value| !value.is_empty());
        let locale = set(&self.lc_all)
            .or_else(|| set(&self.lc_messages))
            .or_else(|| set(&self.lang));
        let c_locale = locale.as_deref().is_none_or(|locale| {
            let name = locale.split(['.', '@']).next().unwrap_or_default();
            name == "C" || name == "POSIX"
        });
        if !c_locale
            && let Some(list) = set(&self.language)
            && let Some(language) = list.split(':').find_map(Language::from_locale)
        {
            return language;
        }
        locale
            .as_deref()
            .and_then(Language::from_locale)
            .unwrap_or_default()
    }
}

impl LanguageChoice {
    /// The language in use: the fixed one, or the environment's.
    pub fn resolve(self, env: &LocaleEnv) -> Language {
        match self {
            Self::Fixed(language) => language,
            Self::System => env.language(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(language: &str, lc_all: &str, lc_messages: &str, lang: &str) -> LocaleEnv {
        let some = |value: &str| (!value.is_empty()).then(|| value.to_owned());
        LocaleEnv {
            language: some(language),
            lc_all: some(lc_all),
            lc_messages: some(lc_messages),
            lang: some(lang),
        }
    }

    #[test]
    fn tags_round_trip_and_ignore_case() {
        for language in Language::ALL {
            assert_eq!(Language::from_tag(language.tag()), Some(language));
            assert_eq!(
                LanguageChoice::from_tag(LanguageChoice::Fixed(language).tag()),
                Some(LanguageChoice::Fixed(language))
            );
        }
        assert_eq!(Language::from_tag(" EN "), Some(Language::English));
        assert_eq!(
            LanguageChoice::from_tag("System"),
            Some(LanguageChoice::System)
        );
        assert_eq!(Language::from_tag("xx"), None);
        assert!(!Language::LISTED.contains(&Language::Pseudo));
    }

    #[test]
    fn locales_name_a_catalog_by_language() {
        assert_eq!(
            Language::from_locale("en_GB.UTF-8"),
            Some(Language::English)
        );
        assert_eq!(Language::from_locale("en_US@euro"), Some(Language::English));
        assert_eq!(Language::from_locale("C.UTF-8"), Some(Language::English));
        assert_eq!(Language::from_locale("POSIX"), Some(Language::English));
        assert_eq!(Language::from_locale("de_DE.UTF-8"), None);
        assert_eq!(
            Language::from_locale("nb_NO.UTF-8"),
            Some(Language::NorwegianBokmal)
        );
        assert_eq!(
            Language::from_locale("no_NO"),
            Some(Language::NorwegianBokmal)
        );
        assert_eq!(Language::from_locale("nn_NO.UTF-8"), None);
        assert_eq!(Language::from_locale(""), None);
        // The pseudo-locale is only ever chosen by its tag.
        assert_eq!(Language::from_locale("pseudo"), None);
    }

    #[test]
    fn chinese_locales_respect_the_requested_script() {
        for locale in ["zh", "zh_CN.UTF-8", "zh-Hans-CN", "zh_SG.UTF-8"] {
            assert_eq!(
                Language::from_locale(locale),
                Some(Language::SimplifiedChinese),
                "{locale}"
            );
        }
        for locale in ["zh-Hant", "zh-TW", "zh_HK.UTF-8"] {
            assert_eq!(Language::from_locale(locale), None, "{locale}");
        }
        assert_eq!(
            env("zh-Hant:zh_CN:en", "", "", "en_US.UTF-8").language(),
            Language::SimplifiedChinese
        );
    }

    #[test]
    fn french_locales_name_french() {
        for locale in ["fr", "fr_FR.UTF-8", "fr_BE.UTF-8", "fr_CA", "fr-CH"] {
            assert_eq!(
                Language::from_locale(locale),
                Some(Language::French),
                "{locale}"
            );
        }
        assert_eq!(Language::from_tag("fr"), Some(Language::French));
        assert_eq!(env("", "", "", "fr_FR.UTF-8").language(), Language::French);
    }

    #[test]
    fn system_reads_the_variables_as_gettext_does() {
        assert_eq!(LocaleEnv::default().language(), Language::English);
        assert_eq!(env("", "", "", "de_DE.UTF-8").language(), Language::English);
        assert_eq!(env("", "", "", "en_US.UTF-8").language(), Language::English);
        // LANGUAGE's list, first match wins; it counts only outside the C locale.
        assert_eq!(
            env("de:en", "", "", "de_DE.UTF-8").language(),
            Language::English
        );
        assert_eq!(env("de:en", "C", "", "").language(), Language::English);
        assert_eq!(
            env("de:nb:en", "", "", "en_US.UTF-8").language(),
            Language::NorwegianBokmal
        );
        assert_eq!(
            env("", "", "", "nb_NO.UTF-8").language(),
            Language::NorwegianBokmal
        );
        // LC_ALL before LC_MESSAGES before LANG; an empty one is skipped.
        assert_eq!(
            env("", "", "en_GB.UTF-8", "de_DE.UTF-8").language(),
            Language::English
        );
    }

    #[test]
    fn a_fixed_choice_wins_over_the_environment() {
        let german = env("de", "", "", "de_DE.UTF-8");
        assert_eq!(
            LanguageChoice::Fixed(Language::Pseudo).resolve(&german),
            Language::Pseudo
        );
        assert_eq!(LanguageChoice::System.resolve(&german), Language::English);
    }
}
