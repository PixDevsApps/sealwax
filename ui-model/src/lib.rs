//! The UI model: what the window shows and how it is driven, as pure values. The action
//! registry, the keymap and `keys.toml`, the command palette's matcher, the theme and its
//! stylesheets, the window layout, the search field's suggestions and the catalogs of
//! Sealwax's words in each language (`i18n`, built into the binary). No GTK and no I/O: the
//! app builds widgets from these, and infrastructure reads the files they describe.

#![forbid(unsafe_code)]
#![warn(clippy::unwrap_used)]

pub mod actions;
#[cfg(any(test, feature = "fuzz"))]
#[doc(hidden)]
pub mod fuzz;
pub mod fuzzy;
pub mod i18n;
pub mod keymap;
pub mod layout;
pub mod search_hints;
pub mod theme;
