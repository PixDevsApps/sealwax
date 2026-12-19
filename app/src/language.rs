//! The language of Sealwax's words (ADR-033): chosen when Sealwax starts, before GTK, from
//! `config.toml`'s `[appearance] language` and the environment, and the Language… dialog that
//! writes that line. A change applies at the next start: the catalogs and GTK's own words
//! (through `LANGUAGE`) are fixed for the process.

use crate::application::AppState;
use crate::config;
use gtk4 as gtk;
use gtk4::prelude::*;
use gtk4::{gio, glib};
use libadwaita as adw;
use libadwaita::prelude::*;
use sealwax_domain::config::Config;
use sealwax_infrastructure::settings_files::{self, LanguageWriteError, read_optional};
use sealwax_infrastructure::xdg::SealwaxDirs;
use sealwax_ui_model::i18n::{self, Language, LanguageChoice, LocaleEnv};
use std::ffi::OsString;
use std::process::Command;
use std::rc::Rc;
use std::sync::OnceLock;

/// `LANGUAGE` as Sealwax was started with, when [`start`] put another in its place.
static LANGUAGE_BEFORE: OnceLock<Option<OsString>> = OnceLock::new();

/// The language for a test build's run, whatever `config.toml` and the environment say: the
/// self-test runner sets it (English, or a script's `language`), and the Sealwaxes it starts
/// inherit it.
#[cfg(feature = "test-hooks")]
pub(crate) const TEST_LANGUAGE_ENV: &str = "SEALWAX_TEST_LANGUAGE";

/// The locale variables "system" follows, as they are now.
pub(crate) fn locale_env() -> LocaleEnv {
    let var = |name: &str| std::env::var(name).ok();
    LocaleEnv {
        language: var("LANGUAGE"),
        lc_all: var("LC_ALL"),
        lc_messages: var("LC_MESSAGES"),
        lang: var("LANG"),
    }
}

/// `config.toml`'s choice; "system" when the file is missing, can't be read or has mistakes
/// (which the settings' first read reports).
fn configured() -> LanguageChoice {
    #[cfg(feature = "test-hooks")]
    if let Some(choice) = std::env::var(TEST_LANGUAGE_ENV)
        .ok()
        .and_then(|tag| LanguageChoice::from_tag(&tag))
    {
        return choice;
    }
    let path = SealwaxDirs::named(config::DIR_NAME).config_file();
    match read_optional(&path) {
        Ok(Some(text)) => {
            Config::parse(&text).map_or_else(|_| LanguageChoice::System, |c| c.language)
        }
        Ok(None) | Err(_) => LanguageChoice::System,
    }
}

/// Chooses the language for this run and sets `LANGUAGE` to a chosen one, so GTK's and
/// libadwaita's words follow it. Call it once, before any thread starts.
pub(crate) fn start() -> Language {
    let choice = configured();
    let language = choice.resolve(&locale_env());
    if let LanguageChoice::Fixed(fixed) = choice {
        let _ = LANGUAGE_BEFORE.set(std::env::var_os("LANGUAGE"));
        // SAFETY: Sealwax has one thread here (GTK, WebKit, the logger and the engine start
        // theirs later), so nothing else reads or writes the environment meanwhile.
        unsafe { std::env::set_var("LANGUAGE", fixed.gettext_list()) };
    }
    i18n::set_language(language);
    language
}

/// Gives a Sealwax that takes this one's place the `LANGUAGE` this one was started with: its own
/// settings may say "system", which follows it.
pub(crate) fn undo(command: &mut Command) {
    match LANGUAGE_BEFORE.get() {
        Some(Some(before)) => command.env("LANGUAGE", before),
        Some(None) => command.env_remove("LANGUAGE"),
        None => command,
    };
}

/// A choice's name in the dialog: the language's own name, or "System (English)".
fn choice_name(choice: LanguageChoice) -> String {
    match choice {
        LanguageChoice::System => tr!(
            "language-system",
            language = LanguageChoice::System.resolve(&locale_env()).native_name()
        ),
        LanguageChoice::Fixed(language) => language.native_name().to_owned(),
    }
}

/// The dialog's choices, in its order: System, then each listed language. A choice the file
/// names that isn't listed (the pseudo-locale) is offered too, so the dialog shows it.
fn choices(current: LanguageChoice) -> Vec<LanguageChoice> {
    let mut choices = vec![LanguageChoice::System];
    choices.extend(Language::LISTED.map(LanguageChoice::Fixed));
    if !choices.contains(&current) {
        choices.push(current);
    }
    choices
}

/// The Language… command: a dialog with the choices, saved into `config.toml`.
pub(crate) fn present(state: &Rc<AppState>) {
    let Some(window) = state.window() else {
        return;
    };
    let current = state
        .preferences()
        .map_or(LanguageChoice::System, |prefs| prefs.config().language);
    let path = state.config().dirs.config_file();
    let choices = choices(current);
    let names: Vec<String> = choices.iter().map(|choice| choice_name(*choice)).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    // The choice under the title, so a long name has the dialog's width (a pseudo-locale run
    // found "System (…)" cut short beside it).
    let row = adw::ComboRow::builder()
        .title(tr!("language-choice"))
        .model(&gtk::StringList::new(&names))
        .use_subtitle(true)
        .build();
    row.set_widget_name("language-choice");
    if let Some(index) = choices.iter().position(|choice| *choice == current) {
        row.set_selected(u32::try_from(index).unwrap_or_default());
    }
    let list = gtk::ListBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .css_classes(["boxed-list"])
        .build();
    list.append(&row);
    list.update_property(&[gtk::accessible::Property::Label(&tr!("language-choice"))]);
    let dialog = adw::AlertDialog::builder()
        .heading(tr!("language-heading"))
        .body(tr!("language-body"))
        .extra_child(&list)
        .close_response("cancel")
        .default_response("save")
        .build();
    dialog.set_widget_name("language");
    dialog.add_response("cancel", &tr!("dialog-cancel"));
    dialog.add_response("save", &tr!("dialog-save"));
    dialog.set_response_appearance("save", adw::ResponseAppearance::Suggested);
    glib::spawn_future_local(async move {
        let answer = dialog.choose_future(Some(window.window())).await;
        if answer != "save" {
            return;
        }
        let index = usize::try_from(row.selected()).unwrap_or_default();
        let Some(choice) = choices.get(index).copied() else {
            return;
        };
        // Written even when it is the choice last read: the file may have changed since, and
        // an unchanged file isn't rewritten.
        let written = gio::spawn_blocking(move || settings_files::write_language(&path, choice))
            .await
            .unwrap_or(Err(LanguageWriteError::Busy));
        let text = match written {
            Ok(()) if choice.resolve(&locale_env()) == i18n::language() => tr!("language-saved"),
            Ok(()) => tr!("language-saved-restart", language = choice_name(choice)),
            Err(LanguageWriteError::Invalid(_)) => tr!("language-file-mistakes"),
            Err(error) => {
                tracing::warn!(%error, "the language couldn't be written to config.toml");
                tr!("language-not-saved")
            }
        };
        window.add_toast(crate::window::plain_toast(&text));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dialog_offers_system_and_every_listed_language() {
        assert_eq!(
            choices(LanguageChoice::System),
            [
                LanguageChoice::System,
                LanguageChoice::Fixed(Language::English),
                LanguageChoice::Fixed(Language::NorwegianBokmal),
                LanguageChoice::Fixed(Language::SimplifiedChinese),
                LanguageChoice::Fixed(Language::French),
            ]
        );
        // A choice only the file can make is shown as it is, last.
        let pseudo = LanguageChoice::Fixed(Language::Pseudo);
        assert_eq!(choices(pseudo).last(), Some(&pseudo));
        assert_eq!(
            choice_name(LanguageChoice::Fixed(Language::English)),
            "English"
        );
        assert!(choice_name(LanguageChoice::System).starts_with("System ("));
    }
}
