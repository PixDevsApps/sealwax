//! The containers the reader needs. [`HeaderRow`] lays a card's header out on one line or two
//! (issue #60). [`BodyBox`] holds a WebView at exactly its requested
//! height (S2: a WebView's natural height is WebKit's contents size, which never drops below
//! its viewport), or, once its view has gone back to the pool, keeps that height empty (ADR-011:
//! released bodies keep their measured height, so nothing jumps). [`Stage`] shows one page and
//! lays the next one out unseen at the same width, so a conversation appears once its bodies
//! have their heights, with no jump and no blank frame. [`hand_over_focus`] keeps GTK from
//! moving the focus out of a page that has left the window.

use gtk4 as gtk;
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::subclass::prelude::*;

mod body_box {
    use super::*;
    use std::cell::Cell;

    #[derive(Default)]
    pub struct BodyBox {
        /// The height kept while there is no child.
        pub placeholder: Cell<i32>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for BodyBox {
        const NAME: &'static str = "SealwaxReaderBodyBox";
        type Type = super::BodyBox;
        type ParentType = gtk::Widget;
    }

    impl ObjectImpl for BodyBox {
        fn dispose(&self) {
            while let Some(child) = self.obj().first_child() {
                child.unparent();
            }
        }
    }

    impl WidgetImpl for BodyBox {
        fn measure(&self, orientation: gtk::Orientation, _for_size: i32) -> (i32, i32, i32, i32) {
            let height = self.obj().first_child().map_or_else(
                || self.placeholder.get().max(0),
                |child| child.size_request().1.max(0),
            );
            match orientation {
                gtk::Orientation::Vertical => (height, height, -1, -1),
                _ => (0, 0, -1, -1),
            }
        }

        fn size_allocate(&self, width: i32, height: i32, baseline: i32) {
            if let Some(child) = self.obj().first_child() {
                child.allocate(width, height, baseline, None);
            }
        }
    }
}

glib::wrapper! {
    /// One child at exactly its height request and the full width; without one, the height
    /// given to [`BodyBox::set_placeholder`].
    pub struct BodyBox(ObjectSubclass<body_box::BodyBox>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl BodyBox {
    #[cfg(feature = "test-hooks")]
    pub fn new(child: &impl IsA<gtk::Widget>) -> Self {
        let body = Self::empty();
        body.set_child(Some(child));
        body
    }

    /// A box with no child yet, as tall as its placeholder.
    pub fn empty() -> Self {
        glib::Object::new()
    }

    /// The height kept while the box has no child.
    pub fn set_placeholder(&self, height: i32) {
        if self.imp().placeholder.replace(height) != height && self.first_child().is_none() {
            self.queue_resize();
        }
    }

    #[cfg(feature = "test-hooks")]
    pub fn child(&self) -> Option<gtk::Widget> {
        self.first_child()
    }

    pub fn set_child(&self, child: Option<&impl IsA<gtk::Widget>>) {
        while let Some(old) = self.first_child() {
            old.unparent();
        }
        if let Some(child) = child {
            if child.parent().is_some() {
                child.unparent();
            }
            child.set_parent(self);
        }
        self.queue_resize();
    }
}

mod stage {
    use super::*;
    use std::cell::RefCell;

    #[derive(Default)]
    pub struct Stage {
        pub shown: RefCell<Option<gtk::Widget>>,
        pub staged: RefCell<Option<gtk::Widget>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Stage {
        const NAME: &'static str = "SealwaxReaderStage";
        type Type = super::Stage;
        type ParentType = gtk::Widget;
    }

    impl ObjectImpl for Stage {
        fn dispose(&self) {
            for child in [self.shown.take(), self.staged.take()]
                .into_iter()
                .flatten()
            {
                child.unparent();
            }
        }
    }

    impl WidgetImpl for Stage {
        fn request_mode(&self) -> gtk::SizeRequestMode {
            self.shown
                .borrow()
                .as_ref()
                .map_or(gtk::SizeRequestMode::ConstantSize, |child| {
                    child.request_mode()
                })
        }

        fn measure(&self, orientation: gtk::Orientation, for_size: i32) -> (i32, i32, i32, i32) {
            match self.shown.borrow().as_ref() {
                Some(child) => child.measure(orientation, for_size),
                None => (0, 0, -1, -1),
            }
        }

        fn size_allocate(&self, width: i32, height: i32, baseline: i32) {
            if let Some(child) = self.shown.borrow().as_ref() {
                child.allocate(width, height, baseline, None);
            }
            if let Some(child) = self.staged.borrow().as_ref() {
                let (_, natural, _, _) = child.measure(gtk::Orientation::Vertical, width);
                child.allocate(width, natural.max(1), -1, None);
            }
        }

        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            if let Some(child) = self.shown.borrow().as_ref() {
                self.obj().snapshot_child(child, snapshot);
            }
            // A web view takes the frames its web process rendered only when it is drawn: a
            // page laid out unseen would come on screen with a stale frame (a blank white page,
            // or the message its view showed before), one frame long. Drawn here at no
            // opacity, its views keep up while it waits.
            if let Some(child) = self.staged.borrow().as_ref() {
                snapshot.push_opacity(0.0);
                self.obj().snapshot_child(child, snapshot);
                snapshot.pop();
            }
        }
    }
}

glib::wrapper! {
    /// The page on screen, and at most one page being laid out at the same width without being
    /// drawn or reachable by pointer or keyboard.
    pub struct Stage(ObjectSubclass<stage::Stage>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Default for Stage {
    fn default() -> Self {
        glib::Object::new()
    }
}

impl Stage {
    #[cfg(feature = "test-hooks")]
    pub fn shown(&self) -> Option<gtk::Widget> {
        self.imp().shown.borrow().clone()
    }

    pub fn staged(&self) -> Option<gtk::Widget> {
        self.imp().staged.borrow().clone()
    }

    /// Lays `page` out unseen, replacing any page already waiting.
    pub fn stage(&self, page: &impl IsA<gtk::Widget>) {
        let page = page.as_ref();
        page.set_can_target(false);
        page.set_can_focus(false);
        if let Some(old) = self.imp().staged.replace(Some(page.clone())) {
            old.unparent();
        }
        page.set_parent(self);
        self.queue_resize();
    }

    /// Drops the waiting page, if any.
    pub fn unstage(&self) {
        if let Some(old) = self.imp().staged.take() {
            old.unparent();
            self.queue_resize();
        }
    }

    /// Shows the waiting page in place of the shown one; returns the page it replaced. If the
    /// focus was in the replaced page, `focus` takes it.
    pub fn promote(&self, focus: Option<&gtk::Widget>) -> Option<gtk::Widget> {
        let page = self.imp().staged.take()?;
        page.set_can_target(true);
        page.set_can_focus(true);
        let old = self.imp().shown.replace(Some(page));
        if let Some(old) = &old {
            hand_over_focus(old, focus);
            old.unparent();
        }
        self.queue_resize();
        old
    }

    /// Shows `page` at once; returns the page it replaced. If the focus was in the replaced
    /// page, `focus` takes it. A waiting page stays waiting.
    pub fn show(
        &self,
        page: Option<&impl IsA<gtk::Widget>>,
        focus: Option<&gtk::Widget>,
    ) -> Option<gtk::Widget> {
        let page = page.map(|page| page.as_ref().clone());
        if let Some(page) = &page {
            page.set_parent(self);
        }
        let old = self.imp().shown.replace(page);
        if let Some(old) = &old {
            hand_over_focus(old, focus);
            old.unparent();
        }
        self.queue_resize();
        old
    }
}

/// The space between a card header's sender block and its buttons, as the row's box had, in
/// px; the buttons' own CSS margin adds the theme's spacing to it.
const HEADER_SPACING: i32 = 12;

/// The space between the sender block and the buttons once they wrap under it, in px.
const HEADER_LINE_GAP: i32 = 6;

mod header_row {
    use super::*;
    use std::cell::RefCell;

    #[derive(Default)]
    pub struct HeaderRow {
        pub lead: RefCell<Option<gtk::Widget>>,
        pub actions: RefCell<Option<gtk::Widget>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for HeaderRow {
        const NAME: &'static str = "SealwaxReaderHeaderRow";
        type Type = super::HeaderRow;
        type ParentType = gtk::Widget;
    }

    impl ObjectImpl for HeaderRow {
        fn dispose(&self) {
            for child in [self.lead.take(), self.actions.take()]
                .into_iter()
                .flatten()
            {
                child.unparent();
            }
        }
    }

    impl HeaderRow {
        fn children(&self) -> Option<(gtk::Widget, gtk::Widget)> {
            Some((self.lead.borrow().clone()?, self.actions.borrow().clone()?))
        }
    }

    /// The sender block's minimum width and the buttons' natural width.
    fn widths(lead: &gtk::Widget, actions: &gtk::Widget) -> (i32, i32) {
        let (lead_min, ..) = lead.measure(gtk::Orientation::Horizontal, -1);
        let (_, actions_natural, ..) = actions.measure(gtk::Orientation::Horizontal, -1);
        (lead_min, actions_natural)
    }

    /// Whether the sender block and the buttons share one line at `width`.
    fn one_line(width: i32, lead_min: i32, actions: i32) -> bool {
        width >= lead_min + HEADER_SPACING + actions
    }

    impl WidgetImpl for HeaderRow {
        fn request_mode(&self) -> gtk::SizeRequestMode {
            gtk::SizeRequestMode::HeightForWidth
        }

        fn measure(&self, orientation: gtk::Orientation, for_size: i32) -> (i32, i32, i32, i32) {
            let Some((lead, actions)) = self.children() else {
                return (0, 0, -1, -1);
            };
            let (lead_min, actions_width) = widths(&lead, &actions);
            if orientation == gtk::Orientation::Horizontal {
                let (_, lead_natural, ..) = lead.measure(orientation, -1);
                return (
                    lead_min.max(actions_width),
                    lead_natural + HEADER_SPACING + actions_width,
                    -1,
                    -1,
                );
            }
            let (actions_min, actions_natural, ..) = actions.measure(orientation, actions_width);
            if for_size < 0 || one_line(for_size, lead_min, actions_width) {
                let lead_width = if for_size < 0 {
                    -1
                } else {
                    for_size - HEADER_SPACING - actions_width
                };
                let (min, natural, ..) = lead.measure(orientation, lead_width);
                (
                    min.max(actions_min),
                    natural.max(actions_natural),
                    -1,
                    -1,
                )
            } else {
                let (min, natural, ..) = lead.measure(orientation, for_size);
                (
                    min + HEADER_LINE_GAP + actions_min,
                    natural + HEADER_LINE_GAP + actions_natural,
                    -1,
                    -1,
                )
            }
        }

        fn size_allocate(&self, width: i32, height: i32, _baseline: i32) {
            let Some((lead, actions)) = self.children() else {
                return;
            };
            let (lead_min, actions_width) = widths(&lead, &actions);
            let rtl = self.obj().direction() == gtk::TextDirection::Rtl;
            let place = |child: &gtk::Widget, x: i32, y: i32, w: i32, h: i32| {
                let x = if rtl { width - x - w } else { x };
                child.size_allocate(&gtk::Allocation::new(x, y, w.max(0), h.max(0)), -1);
            };
            if one_line(width, lead_min, actions_width) {
                place(&lead, 0, 0, width - HEADER_SPACING - actions_width, height);
                place(&actions, width - actions_width, 0, actions_width, height);
            } else {
                let (_, actions_height, ..) =
                    actions.measure(gtk::Orientation::Vertical, actions_width);
                let lead_height = (height - HEADER_LINE_GAP - actions_height).max(0);
                place(&lead, 0, 0, width, lead_height);
                let top = lead_height + HEADER_LINE_GAP;
                place(&actions, width - actions_width, top, actions_width, height - top);
            }
        }
    }
}

glib::wrapper! {
    /// A message card's header (issue #60): the sender block and the buttons after it on one
    /// line while the sender block keeps its minimum width beside them; otherwise the buttons
    /// go on a line of their own under it, at its end, so the card never asks for more width
    /// than the wider of the two.
    pub struct HeaderRow(ObjectSubclass<header_row::HeaderRow>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl HeaderRow {
    pub fn new(lead: &impl IsA<gtk::Widget>, actions: &impl IsA<gtk::Widget>) -> Self {
        let row: Self = glib::Object::new();
        let (lead, actions) = (lead.as_ref(), actions.as_ref());
        lead.set_parent(&row);
        actions.set_parent(&row);
        row.imp().lead.replace(Some(lead.clone()));
        row.imp().actions.replace(Some(actions.clone()));
        row
    }
}

/// Before `old` leaves the window: if the focus is in it, `target` takes it, or nothing does.
/// Left to GTK 4.22, the focus moves later, from a widget no longer in the window, through the
/// whole window's focus chain (a Gtk-CRITICAL on the way), to the first selectable label.
pub(super) fn hand_over_focus(old: &impl IsA<gtk::Widget>, target: Option<&gtk::Widget>) {
    let old = old.as_ref();
    let Some(root) = old.root() else {
        return;
    };
    let inside = root
        .focus()
        .is_some_and(|focus| &focus == old || focus.is_ancestor(old));
    if inside && !target.is_some_and(|target| target.grab_focus()) {
        root.set_focus(None::<&gtk::Widget>);
    }
}
