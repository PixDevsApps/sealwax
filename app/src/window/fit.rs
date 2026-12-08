//! Keeps the reader whole (issue #60): the layout's breakpoints sit where the panes beside the
//! reader still leave it its minimum width, never nearer than the defaults (`WIDE_WIDTH`,
//! `RAIL_MIN_WIDTH`). The reader's minimum grows with the text size, the language and what the
//! message's card shows; a window narrower than the panes' sum would lay them out wider than
//! itself and cut the reader off at its edge, with no way to scroll to it. [`WidthWatch`]
//! reports a change of that minimum.

use gtk4 as gtk;
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::subclass::prelude::*;

/// The widths the layout needs, in px.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Needs {
    /// The folders pane in the wide layout, and the rail; 0 while Toggle Sidebar hides it.
    pub sidebar: f64,
    pub rail: f64,
    /// The message list, at the width it is given.
    pub list: f64,
    /// The reader's least width.
    pub reader: f64,
    /// Toggle Reading Pane: the list and the reader take turns beside the folders.
    pub reader_hidden: bool,
}

impl Needs {
    /// The window widths below which the rail, then one pane at a time, apply.
    pub(crate) fn breakpoints(&self, wide: f64, rail: f64) -> (f64, f64) {
        let mail = if self.reader_hidden {
            self.list.max(self.reader)
        } else {
            self.list + self.reader
        };
        (
            wide.max((self.sidebar + mail).ceil()),
            rail.max((self.rail + mail).ceil()),
        )
    }
}

mod watch {
    use super::*;
    use std::cell::{Cell, RefCell};

    #[derive(Default)]
    pub struct WidthWatch {
        pub minimum: Cell<i32>,
        pub changed: RefCell<Option<Box<dyn Fn()>>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for WidthWatch {
        const NAME: &'static str = "SealwaxWidthWatch";
        type Type = super::WidthWatch;
        type ParentType = gtk::Widget;
    }

    impl ObjectImpl for WidthWatch {
        fn dispose(&self) {
            self.changed.take();
            while let Some(child) = self.obj().first_child() {
                child.unparent();
            }
        }
    }

    impl WidgetImpl for WidthWatch {
        fn request_mode(&self) -> gtk::SizeRequestMode {
            self.obj()
                .first_child()
                .map_or(gtk::SizeRequestMode::ConstantSize, |child| {
                    child.request_mode()
                })
        }

        fn measure(&self, orientation: gtk::Orientation, for_size: i32) -> (i32, i32, i32, i32) {
            let Some(child) = self.obj().first_child() else {
                return (0, 0, -1, -1);
            };
            let measured = child.measure(orientation, for_size);
            if orientation == gtk::Orientation::Horizontal
                && for_size < 0
                && self.minimum.replace(measured.0) != measured.0
            {
                // Not from inside the layout: what it changes resizes the window's panes.
                let watch = self.obj().downgrade();
                glib::idle_add_local_once(move || {
                    if let Some(watch) = watch.upgrade()
                        && let Some(changed) = watch.imp().changed.borrow().as_ref()
                    {
                        changed();
                    }
                });
            }
            measured
        }

        fn size_allocate(&self, width: i32, height: i32, baseline: i32) {
            if let Some(child) = self.obj().first_child() {
                child.allocate(width, height, baseline, None);
            }
        }
    }
}

glib::wrapper! {
    /// One child, passed through; reports a change of its minimum width, after the layout that
    /// found it.
    pub struct WidthWatch(ObjectSubclass<watch::WidthWatch>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl WidthWatch {
    pub(crate) fn new(child: &impl IsA<gtk::Widget>) -> Self {
        let watch: Self = glib::Object::new();
        child.set_parent(&watch);
        watch
    }

    pub(crate) fn connect_changed(&self, handler: impl Fn() + 'static) {
        self.imp().changed.replace(Some(Box::new(handler)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn needs(reader: f64) -> Needs {
        Needs {
            sidebar: 220.0,
            rail: 56.0,
            list: 380.0,
            reader,
            reader_hidden: false,
        }
    }

    #[test]
    fn a_reader_that_fits_keeps_the_default_breakpoints() {
        assert_eq!(needs(360.0).breakpoints(1280.0, 900.0), (1280.0, 900.0));
    }

    #[test]
    fn a_wider_reader_moves_the_breakpoints_out() {
        // Issue #60's window: a 69 px rail, the 380 px list and a reader needing 755 px.
        let needs = Needs {
            rail: 69.0,
            ..needs(754.6)
        };
        assert_eq!(needs.breakpoints(1280.0, 900.0), (1355.0, 1204.0));
    }

    #[test]
    fn hidden_panes_need_no_room() {
        let hidden = Needs {
            sidebar: 0.0,
            rail: 0.0,
            reader_hidden: true,
            ..needs(700.0)
        };
        assert_eq!(hidden.breakpoints(1280.0, 900.0), (1280.0, 900.0));
        let reader_hidden = Needs {
            reader_hidden: true,
            ..needs(1000.0)
        };
        assert_eq!(reader_hidden.breakpoints(1280.0, 900.0), (1280.0, 1056.0));
    }
}
