//! A workaround for a race in GTK's icon cache (seen in GTK 4.22 and 4.24; GNOME/gtk#8286).
//! `GtkIconTheme` keeps pointers to its icons without owning them, and an icon takes itself out
//! only while it is finalized. Its loader threads can drop an icon's last reference; a lookup on
//! the main thread at that moment gets the dying icon, and the application crashes.
//!
//! An icon whose last reference a loader thread would drop is therefore kept for good, so no icon
//! is finalized off the main thread. Only an icon that GTK dropped while it loaded is kept; it
//! comes to a few hundred small ones, and to as many again each time the icon theme changes (145
//! of 150 names after a start, 1,012 after six changes, measured with GTK 4.24.2).
//!
//! To be removed once every GTK that Sealwax is built for (Arch's and the Flatpak runtime's)
//! takes a reference under the cache's lock in its lookup.

use std::sync::OnceLock;

use gtk4::glib;
use gtk4::glib::translate::IntoGlib;
use gtk4::prelude::StaticType;

type Dispose = unsafe extern "C" fn(*mut glib::gobject_ffi::GObject);

static GTK_DISPOSE: OnceLock<Dispose> = OnceLock::new();

/// Installs the workaround; call it on the main thread before the first widget is made.
pub(crate) fn install() {
    if GTK_DISPOSE.get().is_some() {
        return;
    }
    // SAFETY: GtkIconPaintable is a GObject class, so the class struct starts with GObjectClass;
    // the reference taken here is never given back, so the struct stays. No icon exists yet, so
    // no other thread reads the field while it is written.
    unsafe {
        let class =
            glib::gobject_ffi::g_type_class_ref(gtk4::IconPaintable::static_type().into_glib())
                .cast::<glib::gobject_ffi::GObjectClass>();
        if let Some(dispose) = (*class).dispose
            && GTK_DISPOSE.set(dispose).is_ok()
        {
            (*class).dispose = Some(dispose_icon);
        }
    }
}

unsafe extern "C" fn dispose_icon(icon: *mut glib::gobject_ffi::GObject) {
    if gtk4::is_initialized_main_thread() {
        if let Some(dispose) = GTK_DISPOSE.get() {
            // SAFETY: GTK's own handler, called with the object GObject gave this one.
            unsafe { dispose(icon) };
        }
    } else {
        // SAFETY: a live GObject during its dispose, which may take a new reference: GObject
        // then doesn't finalize it.
        unsafe { glib::gobject_ffi::g_object_ref(icon) };
    }
}
