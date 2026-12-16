//! Make Sealwax the Default Mail App… (PRD C8, ML-078; INTEGRATIONS.md "Default mail handler"):
//! the one change Sealwax makes outside its own folders, and only when the user says yes. A
//! dialog says what changes and how to undo it; on yes, GIO makes Sealwax's desktop entry the
//! handler for `x-scheme-handler/mailto`, writing `$XDG_CONFIG_HOME/mimeapps.list` as
//! `xdg-mime default` does. When Sealwax already is the default it says so and changes nothing;
//! a build whose desktop entry isn't installed (a development build) says why it can't. GIO's
//! reads and the write run off the GTK thread. In a Flatpak GIO would write the sandbox's own
//! `mimeapps.list`, which the desktop never reads, and there is no portal for it, so the dialog
//! says where to choose Sealwax instead and changes nothing.

use crate::window::Window;
use gtk4::prelude::*;
use gtk4::{gio, glib};
use libadwaita as adw;
use libadwaita::prelude::*;
use sealwax_infrastructure::sandbox;
use std::path::{Path, PathBuf};

/// The content type of `mailto:` links.
pub(crate) const MAILTO_TYPE: &str = "x-scheme-handler/mailto";

/// The desktop entry an app-id is installed as (`DBusActivatable` needs the two to match).
pub(crate) fn desktop_id(app_id: &str) -> String {
    format!("{app_id}.desktop")
}

/// An application that handles `mailto:` links.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Handler {
    /// Its desktop entry, `bluemail.desktop`.
    pub id: String,
    pub name: String,
}

impl Handler {
    fn describe(&self) -> String {
        if self.name.is_empty() || self.name == self.id {
            self.id.clone()
        } else {
            format!("{}, {}", self.name, self.id)
        }
    }
}

/// What the desktop looks like before the change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Probe {
    /// Sealwax's desktop entry for this build's app-id.
    pub ours: String,
    /// Whether the desktop knows that entry (it is installed).
    pub installed: bool,
    /// The handler of `mailto:` links now.
    pub current: Option<Handler>,
    /// The file the change is written to.
    pub list: PathBuf,
    /// A development build (`.Devel`), which packaging never installs.
    pub development: bool,
}

/// What the command does with a [`Probe`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Decision {
    /// Sealwax already handles `mailto:` links: nothing to change.
    Already,
    /// No desktop entry to point the handler at.
    Missing,
    /// Ask, then change.
    Ask,
}

pub(crate) fn decide(probe: &Probe) -> Decision {
    if probe
        .current
        .as_ref()
        .is_some_and(|handler| handler.id == probe.ours)
    {
        Decision::Already
    } else if !probe.installed {
        Decision::Missing
    } else {
        Decision::Ask
    }
}

/// Looks the desktop up; blocking (GIO reads the desktop entries and the mimeapps lists).
pub(crate) fn probe(app_id: &str) -> Probe {
    let ours = desktop_id(app_id);
    Probe {
        installed: installed(&ours).is_some(),
        current: current(),
        ours,
        list: glib::user_config_dir().join("mimeapps.list"),
        development: app_id.ends_with(".Devel"),
    }
}

/// The handler of `mailto:` links now; blocking.
pub(crate) fn current() -> Option<Handler> {
    let info = gio::AppInfo::default_for_type(MAILTO_TYPE, false)?;
    Some(Handler {
        id: info.id()?.to_string(),
        name: info.display_name().to_string(),
    })
}

/// The installed application whose desktop entry is `id`; blocking. GIO lists every entry,
/// those hidden from menus too.
fn installed(id: &str) -> Option<gio::AppInfo> {
    gio::AppInfo::all()
        .into_iter()
        .find(|info| info.id().is_some_and(|candidate| candidate == id))
}

/// Makes desktop entry `ours` the handler of `mailto:` links and returns the handler GIO
/// reports afterwards; blocking.
pub(crate) fn apply(ours: &str) -> Result<Option<Handler>, String> {
    let info = installed(ours).ok_or_else(|| tr!("default-app-gone", ours = ours))?;
    info.set_as_default_for_type(MAILTO_TYPE)
        .map_err(|error| error.to_string())?;
    Ok(current())
}

/// `path` with the home folder as `~`.
fn shown(path: &Path) -> String {
    match std::env::home_dir().and_then(|home| path.strip_prefix(home).ok().map(Path::to_owned)) {
        Some(rest) => format!("~/{}", rest.display()),
        None => path.display().to_string(),
    }
}

/// The question: what changes, where, and how to undo it.
pub(crate) fn question(probe: &Probe) -> (String, String) {
    let now = probe
        .current
        .as_ref()
        .map_or_else(|| tr!("default-app-none"), Handler::describe);
    let body = match &probe.current {
        Some(handler) => tr!(
            "default-app-question-undo-command",
            mime = MAILTO_TYPE,
            ours = probe.ours.as_str(),
            list = shown(&probe.list),
            now = now,
            command = format!("xdg-mime default {} {MAILTO_TYPE}", handler.id)
        ),
        None => tr!(
            "default-app-question-undo-line",
            mime = MAILTO_TYPE,
            ours = probe.ours.as_str(),
            list = shown(&probe.list),
            now = now
        ),
    };
    (tr!("default-app-question-title"), body)
}

/// What the dialog says when the command can't or needn't change anything.
pub(crate) fn explanation(probe: &Probe) -> (String, String) {
    match decide(probe) {
        Decision::Already => (
            tr!("default-app-already-title"),
            tr!("default-app-already-body", ours = probe.ours.as_str()),
        ),
        _ if probe.development => (
            tr!("default-app-development-title"),
            tr!("default-app-development-body", ours = probe.ours.as_str()),
        ),
        _ => (
            tr!("default-app-missing-title"),
            tr!("default-app-missing-body", ours = probe.ours.as_str()),
        ),
    }
}

/// In a Flatpak: where the user makes Sealwax the default instead.
pub(crate) fn flatpak_explanation(app_id: &str) -> (String, String) {
    (
        tr!("default-app-flatpak-title"),
        tr!(
            "default-app-flatpak-body",
            command = format!("xdg-mime default {} {MAILTO_TYPE}", desktop_id(app_id))
        ),
    )
}

/// The command: looks the desktop up, asks, changes, and says how it went.
pub(crate) fn run(window: &Window, app_id: &str) {
    let window = window.clone();
    let app_id = app_id.to_owned();
    if sandbox::is_flatpak() {
        glib::spawn_future_local(async move {
            let (heading, body) = flatpak_explanation(&app_id);
            tell(&window, &heading, &body).await;
        });
        return;
    }
    glib::spawn_future_local(async move {
        let Ok(probe) = gio::spawn_blocking(move || probe(&app_id)).await else {
            window.add_toast(crate::window::plain_toast(&tr!(
                "default-app-lookup-failed"
            )));
            return;
        };
        if decide(&probe) != Decision::Ask {
            let (heading, body) = explanation(&probe);
            tell(&window, &heading, &body).await;
            return;
        }
        let (heading, body) = question(&probe);
        let dialog = adw::AlertDialog::builder()
            .heading(heading)
            .body(body)
            .close_response("cancel")
            .default_response("cancel")
            .build();
        dialog.set_widget_name("default-mail-app");
        dialog.add_response("cancel", &tr!("dialog-cancel"));
        dialog.add_response("make-default", &tr!("default-app-make"));
        dialog.set_response_appearance("make-default", adw::ResponseAppearance::Suggested);
        let answer = dialog.choose_future(Some(window.window())).await;
        if answer != "make-default" {
            return;
        }
        let ours = probe.ours.clone();
        match gio::spawn_blocking(move || apply(&ours)).await {
            Ok(Ok(Some(after))) if after.id == probe.ours => {
                tracing::info!("Sealwax is now the desktop's mailto: handler");
                window.add_toast(crate::window::plain_toast(&tr!("default-app-now")));
            }
            Ok(Ok(after)) => {
                let still = after.map_or_else(|| tr!("default-app-none"), |after| after.describe());
                tell(
                    &window,
                    &tr!("default-app-elsewhere-title"),
                    &tr!(
                        "default-app-elsewhere-body",
                        mime = MAILTO_TYPE,
                        list = shown(&probe.list),
                        still = still
                    ),
                )
                .await;
            }
            Ok(Err(error)) => {
                tracing::warn!("the mailto: handler couldn't be set");
                tell(&window, &tr!("default-app-failed-title"), &error).await;
            }
            Err(_) => window.add_toast(crate::window::plain_toast(&tr!("default-app-failed"))),
        }
    });
}

async fn tell(window: &Window, heading: &str, body: &str) {
    let dialog = adw::AlertDialog::builder()
        .heading(heading)
        .body(body)
        .close_response("close")
        .default_response("close")
        .build();
    dialog.set_widget_name("default-mail-app");
    dialog.add_response("close", &tr!("default-app-close"));
    dialog.choose_future(Some(window.window())).await;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn probe(current: Option<&str>, installed: bool) -> Probe {
        Probe {
            ours: "io.github.pixdevsapps.Sealwax.desktop".into(),
            installed,
            current: current.map(|id| Handler {
                id: id.into(),
                name: "Mail".into(),
            }),
            list: PathBuf::from("/nowhere/.config/mimeapps.list"),
            development: false,
        }
    }

    #[test]
    fn asks_only_when_there_is_something_to_change() {
        assert_eq!(
            decide(&probe(Some("io.github.pixdevsapps.Sealwax.desktop"), true)),
            Decision::Already
        );
        assert_eq!(
            decide(&probe(Some("bluemail.desktop"), false)),
            Decision::Missing
        );
        assert_eq!(decide(&probe(None, false)), Decision::Missing);
        assert_eq!(
            decide(&probe(Some("bluemail.desktop"), true)),
            Decision::Ask
        );
        assert_eq!(decide(&probe(None, true)), Decision::Ask);
        assert_eq!(
            desktop_id("io.github.pixdevsapps.Sealwax"),
            "io.github.pixdevsapps.Sealwax.desktop"
        );
    }

    #[test]
    fn the_question_says_what_changes_and_how_to_undo_it() {
        let (heading, body) = question(&probe(Some("bluemail.desktop"), true));
        assert_eq!(heading, "Make Sealwax the default mail app?");
        assert!(
            body.contains("io.github.pixdevsapps.Sealwax.desktop"),
            "{body}"
        );
        assert!(body.contains("now: Mail, bluemail.desktop"), "{body}");
        assert!(
            body.contains("To undo: xdg-mime default bluemail.desktop x-scheme-handler/mailto"),
            "{body}"
        );
        let (_, body) = question(&probe(None, true));
        assert!(body.contains("now: no app"), "{body}");
        assert!(body.contains("To undo: remove the x-scheme-handler/mailto line"));
    }

    #[test]
    fn development_builds_say_why_they_cant() {
        let mut missing = probe(Some("bluemail.desktop"), false);
        missing.development = true;
        let (heading, body) = explanation(&missing);
        assert_eq!(heading, "A development build can't be the default mail app");
        assert!(body.contains("Install Sealwax's package"), "{body}");
        missing.development = false;
        assert_eq!(
            explanation(&missing).0,
            "Sealwax can't be the default mail app yet"
        );
    }

    #[test]
    fn a_flatpak_says_where_to_choose_sealwax() {
        let (_, body) = flatpak_explanation("io.github.pixdevsapps.Sealwax");
        assert!(
            body.contains(
                "xdg-mime default io.github.pixdevsapps.Sealwax.desktop x-scheme-handler/mailto"
            ),
            "{body}"
        );
        assert!(body.contains("Nothing was changed"), "{body}");
    }
}
