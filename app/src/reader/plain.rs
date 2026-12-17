//! A plain-text body (M1; M5: links, quotes): the reading font in a GTK text view, no
//! WebView. Links are found in the text (`sealwax_domain::links::find`: http(s), `www.`,
//! mailto and bare addresses, never `javascript:`, `file:`, `data:` or relative targets), show
//! their target in the reader's status strip on hover, and open through the reader's vetted
//! opener. Quoted lines are muted, and when the page asks, the trailing quoted history
//! collapses behind a "…" toggle (`sealwax_domain::quotes`). A very long line is laid out in
//! pieces (`sealwax_domain::long_lines`), whose breaks aren't copied with the text.

use super::links::Links;
use super::view::{Hover, Link};
use crate::theme::{ListenerId, ThemeController};
use gtk4 as gtk;
use gtk4::prelude::*;
use gtk4::subclass::prelude::*;
use gtk4::{gdk, glib};
use sealwax_ui_model::theme::{Rgb, Theme};
use sealwax_domain::{links, long_lines, quotes};
use std::cell::Cell;
use std::rc::Rc;

const LINK_TAG: &str = "sw-link";
const QUOTED_TAG: &str = "sw-quoted";
const HIDDEN_TAG: &str = "sw-quote-hidden";
const BREAK_TAG: &str = "sw-break";
const UNBROKEN_TAG: &str = "sw-unbroken";

/// A link in a [`Text`]: the chars it stands at, and where it leads.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Placed {
    start: i32,
    end: i32,
    target: String,
}

mod imp {
    use super::{Placed, gtk};
    use gtk4::glib;
    use gtk4::subclass::prelude::*;
    use std::cell::RefCell;

    #[derive(Default)]
    pub struct Text {
        pub(super) links: RefCell<Vec<Placed>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Text {
        const NAME: &'static str = "SealwaxPlainText";
        type Type = super::Text;
        type ParentType = gtk::TextBuffer;
    }

    impl ObjectImpl for Text {}
    impl TextBufferImpl for Text {}
}

glib::wrapper! {
    /// A body's text with its links, in order. One tag marks them all: GTK takes longer for
    /// every tag a buffer already has, and a text may have very many links.
    pub struct Text(ObjectSubclass<imp::Text>) @extends gtk::TextBuffer;
}

impl Text {
    /// `view`'s text, where [`plain_view`] made it.
    fn of(view: &gtk::TextView) -> Option<Text> {
        view.buffer().downcast().ok()
    }

    /// The link that holds the char at `offset`.
    fn link_at(&self, offset: i32) -> Option<Placed> {
        let links = self.imp().links.borrow();
        let after = links.partition_point(|link| link.end <= offset);
        links.get(after).filter(|link| link.start <= offset).cloned()
    }
}

/// A plain-text body in the reading font, selectable, wrapped, with no WebView.
pub(super) fn plain_text(text: &str) -> gtk::TextView {
    plain_view(text.trim_end()).0
}

/// [`plain_text`]'s view of `text`, with the places of its bytes in the view.
fn plain_view(text: &str) -> (gtk::TextView, Places<'_>) {
    let view = gtk::TextView::builder()
        .buffer(&glib::Object::new::<Text>())
        .editable(false)
        .cursor_visible(false)
        .accepts_tab(false)
        .css_classes(["sw-reading", "sw-reader-plain"])
        .build();
    view.set_widget_name("reader-plain");
    view.update_property(&[gtk::accessible::Property::Label(&tr!("reader-text-label"))]);
    let places = fill(&view, text);
    // GTK 4.22 leaves a text view that holds a single line at no height until something
    // resizes it, so a one-paragraph message showed no text (M1 gate previews). A resize once
    // it is on screen, after its first validation, gives it its height.
    view.connect_map(|view| {
        glib::idle_add_local_once(glib::clone!(
            #[weak]
            view,
            move || view.queue_resize()
        ));
    });
    (view, places)
}

/// Puts `text` in `view`, wrapped, with its long lines in pieces.
pub(super) fn fill<'a>(view: &gtk::TextView, text: &'a str) -> Places<'a> {
    let buffer = view.buffer();
    let layout = long_lines::layout(text);
    let mut shown = String::with_capacity(text.len() + layout.breaks.len());
    let mut from = 0;
    for &at in &layout.breaks {
        shown.push_str(&text[from..at]);
        shown.push('\n');
        from = at;
    }
    shown.push_str(&text[from..]);
    buffer.set_text(&shown);
    let places = Places {
        text,
        breaks: layout.breaks,
    };
    // GTK copies, drags and reads out only the text that isn't invisible.
    tag_ranges(
        &buffer,
        BREAK_TAG,
        &[("invisible", &true)],
        places.breaks().map(|at| (at, at + 1)),
    );
    // Without the hyphens GTK would show where it wraps, which aren't in the text.
    let mut walk = places.walk();
    tag_ranges(
        &buffer,
        UNBROKEN_TAG,
        &[
            ("wrap-mode", &gtk::WrapMode::Char),
            ("insert-hyphens", &false),
        ],
        layout
            .unbroken
            .iter()
            .map(|range| (walk.at(range.start), walk.at(range.end))),
    );
    wrap_when_placed(view);
    places
}

/// Wraps `view`'s text from the moment it has a width. GTK lays the first line out before that,
/// and wrapping it to no width at all takes far longer than the real layout.
fn wrap_when_placed(view: &gtk::TextView) {
    const WRAP: gtk::WrapMode = gtk::WrapMode::WordChar;
    let Some(adjustment) = view.hadjustment().filter(|known| known.page_size() <= 1.0) else {
        view.set_wrap_mode(WRAP);
        return;
    };
    view.set_wrap_mode(gtk::WrapMode::None);
    let weak = view.downgrade();
    adjustment.connect_page_size_notify(move |adjustment| {
        if adjustment.page_size() > 1.0
            && let Some(view) = weak.upgrade()
        {
            view.set_wrap_mode(WRAP);
        }
    });
}

/// Applies a tag named `name` to the char ranges of `buffer`, if there are any.
fn tag_ranges(
    buffer: &gtk::TextBuffer,
    name: &str,
    properties: &[(&str, &dyn ToValue)],
    ranges: impl Iterator<Item = (i32, i32)>,
) {
    let mut ranges = ranges.peekable();
    if ranges.peek().is_none() {
        return;
    }
    let tag = match buffer.tag_table().lookup(name) {
        Some(tag) => tag,
        None => match buffer.create_tag(Some(name), properties) {
            Some(tag) => tag,
            None => return,
        },
    };
    for (start, end) in ranges {
        buffer.apply_tag(
            &tag,
            &buffer.iter_at_offset(start),
            &buffer.iter_at_offset(end),
        );
    }
}

/// Where the bytes of a text stand in the buffer [`fill`] put it in.
pub(super) struct Places<'a> {
    text: &'a str,
    breaks: Vec<usize>,
}

impl Places<'_> {
    fn walk(&self) -> Walk<'_> {
        Walk {
            text: self.text,
            breaks: &self.breaks,
            byte: 0,
            offset: 0,
        }
    }

    /// The char offsets of the breaks.
    fn breaks(&self) -> impl Iterator<Item = i32> + '_ {
        let mut walk = self.walk();
        self.breaks.iter().map(move |&at| walk.at(at) - 1)
    }
}

/// Reads char offsets out of [`Places`] in one pass over the text: the bytes asked for must
/// come in order.
struct Walk<'a> {
    text: &'a str,
    breaks: &'a [usize],
    byte: usize,
    offset: i32,
}

impl Walk<'_> {
    /// The char offset of the text's byte `at`; after the break, where there is one.
    fn at(&mut self, at: usize) -> i32 {
        debug_assert!(at >= self.byte, "the bytes come in order");
        let at = at.clamp(self.byte, self.text.len());
        self.offset += self.text[self.byte..at].chars().count() as i32;
        self.byte = at;
        let passed = self.breaks.partition_point(|&place| place <= at);
        self.offset += passed as i32;
        self.breaks = &self.breaks[passed..];
        self.offset
    }
}

/// The quoted lines of `text`, runs of them as one range of bytes.
fn quoted_ranges(text: &str) -> Vec<(usize, usize)> {
    let mut ranges: Vec<(usize, usize)> = Vec::new();
    let mut start = 0;
    for line in text.split_inclusive('\n') {
        let end = start + line.len();
        if line.trim_start().starts_with('>') {
            match ranges.last_mut() {
                Some(last) if last.1 == start => last.1 = end,
                _ => ranges.push((start, end)),
            }
        }
        start = end;
    }
    ranges
}

/// A message's plain-text body: [`plain_text`] with its links live, its quoted lines muted
/// in `theme`'s colours, and, with `collapse_quotes`, its trailing quoted history behind "…".
pub(super) fn message_text(
    text: &str,
    links: &Rc<Links>,
    theme: &Rc<ThemeController>,
    collapse_quotes: bool,
) -> gtk::TextView {
    let text = text.trim_end();
    let (view, places) = plain_view(text);
    let buffer = view.buffer();
    let mut walk = places.walk();
    tag_ranges(
        &buffer,
        QUOTED_TAG,
        &[],
        quoted_ranges(text)
            .into_iter()
            .map(|(start, end)| (walk.at(start), walk.at(end))),
    );
    let mut walk = places.walk();
    let mut placed: Vec<Placed> = links::find(text)
        .into_iter()
        .map(|found| Placed {
            start: walk.at(found.start),
            end: walk.at(found.end),
            target: found.target,
        })
        .collect();
    tag_ranges(
        &buffer,
        LINK_TAG,
        &[("underline", &gtk::pango::Underline::Single)],
        placed.iter().map(|link| (link.start, link.end)),
    );
    if collapse_quotes && let Some(quote) = quotes::trailing_quote(text) {
        let start = places.walk().at(quote.start);
        let added = collapse(&view, start);
        for link in placed.iter_mut().filter(|link| link.start >= start) {
            link.start += added;
            link.end += added;
        }
    }
    if let Some(text) = Text::of(&view) {
        text.imp().links.replace(placed);
    }
    colour(&view, &theme.theme());
    let weak = view.downgrade();
    let listener = theme.connect_changed(move |theme| {
        if let Some(view) = weak.upgrade() {
            colour(&view, theme);
        }
    });
    let id: Rc<Cell<Option<ListenerId>>> = Rc::new(Cell::new(Some(listener)));
    let theme = Rc::downgrade(theme);
    view.connect_destroy(move |_| {
        if let (Some(theme), Some(id)) = (theme.upgrade(), id.take()) {
            theme.disconnect(id);
        }
    });
    follow_links(&view, links);
    view
}

/// The text a reader shows of the first plain-text body under `widget`, without what is
/// collapsed or the toggle, for checks. WebKit keeps a text view of its own inside each web
/// view, so only the reader's text views count.
#[cfg(feature = "test-hooks")]
pub fn shown_text(widget: &gtk::Widget) -> String {
    let mut stack = vec![widget.clone()];
    while let Some(widget) = stack.pop() {
        if let Some(view) = reader_text(&widget) {
            let buffer = view.buffer();
            return buffer
                .text(&buffer.start_iter(), &buffer.end_iter(), false)
                .to_string();
        }
        let mut child = widget.last_child();
        while let Some(widget) = child {
            child = widget.prev_sibling();
            stack.push(widget);
        }
    }
    String::new()
}

#[cfg(feature = "test-hooks")]
fn reader_text(widget: &gtk::Widget) -> Option<&gtk::TextView> {
    widget
        .downcast_ref::<gtk::TextView>()
        .filter(|view| view.widget_name() == "reader-plain")
}

/// The targets of the links in the plain-text bodies under `widget`, in order, for checks.
#[cfg(feature = "test-hooks")]
pub fn links_in(widget: &gtk::Widget) -> Vec<String> {
    let mut found = Vec::new();
    let mut stack = vec![widget.clone()];
    while let Some(widget) = stack.pop() {
        if let Some(text) = reader_text(&widget).and_then(Text::of) {
            let links = text.imp().links.borrow();
            found.extend(links.iter().map(|link| link.target.clone()));
        }
        let mut child = widget.last_child();
        while let Some(widget) = child {
            child = widget.prev_sibling();
            stack.push(widget);
        }
    }
    found
}

/// Link and quote colours from the theme: the accent and the secondary text.
fn colour(view: &gtk::TextView, theme: &Theme) {
    let rgba = |color: Rgb| {
        gdk::RGBA::new(
            f32::from(color.r) / 255.0,
            f32::from(color.g) / 255.0,
            f32::from(color.b) / 255.0,
            1.0,
        )
    };
    let table = view.buffer().tag_table();
    table.foreach(|tag| {
        let name = tag.name().unwrap_or_default();
        if name == LINK_TAG {
            tag.set_foreground_rgba(Some(&rgba(theme.palette.accent)));
        } else if name == QUOTED_TAG {
            tag.set_foreground_rgba(Some(&rgba(theme.mail.secondary_text)));
        }
    });
}

/// Hides the text from char `start` to the end behind a "…" toggle placed where it starts. How
/// many chars the toggle takes in the buffer.
fn collapse(view: &gtk::TextView, start: i32) -> i32 {
    let buffer = view.buffer();
    let Some(hidden) = buffer.create_tag(Some(HIDDEN_TAG), &[("invisible", &true)]) else {
        return 0;
    };
    // Under the breaks' tag, so that showing the history again doesn't show them.
    hidden.set_priority(0);
    let mut at = buffer.iter_at_offset(start);
    let anchor = buffer.create_child_anchor(&mut at);
    buffer.insert(&mut at, "\n");
    let added = at.offset() - start;
    buffer.apply_tag(
        &hidden,
        &buffer.iter_at_offset(start + 1),
        &buffer.end_iter(),
    );
    // A label child, not the button's own label: GTK names a button by its own label ("…"),
    // over the label property a screen reader should hear.
    let toggle = gtk::Button::builder()
        .child(&gtk::Label::new(Some("…")))
        .tooltip_text(tr!("reader-quote-show"))
        .css_classes(["text-button", "sw-quote-toggle"])
        .build();
    toggle.set_widget_name("reader-quote-toggle");
    toggle.update_property(&[gtk::accessible::Property::Label(&tr!("reader-quote-show"))]);
    toggle.update_state(&[gtk::accessible::State::Expanded(Some(false))]);
    toggle.connect_clicked(move |toggle| {
        let expand = hidden.is_invisible();
        hidden.set_invisible(!expand);
        let label = if expand {
            tr!("reader-quote-hide")
        } else {
            tr!("reader-quote-show")
        };
        toggle.set_tooltip_text(Some(&label));
        toggle.update_property(&[gtk::accessible::Property::Label(&label)]);
        toggle.update_state(&[gtk::accessible::State::Expanded(Some(expand))]);
    });
    view.add_child_at_anchor(&toggle, &anchor);
    added
}

/// The link at a point of `view`'s widget coordinates: its target, text and box.
fn link_at(view: &gtk::TextView, x: f64, y: f64) -> Option<Hover> {
    let (bx, by) = view.window_to_buffer_coords(gtk::TextWindowType::Widget, x as i32, y as i32);
    let iter = view.iter_at_location(bx, by)?;
    let link = Text::of(view)?.link_at(iter.offset())?;
    let buffer = view.buffer();
    let (start, end) = (
        buffer.iter_at_offset(link.start),
        buffer.iter_at_offset(link.end),
    );
    Some(hover_over(view, &start, &end, link.target, false))
}

/// The link from `start` to `end` with its box in `view`'s widget coordinates.
fn hover_over(
    view: &gtk::TextView,
    start: &gtk::TextIter,
    end: &gtk::TextIter,
    target: String,
    focused: bool,
) -> Hover {
    let text = view.buffer().text(start, end, false).to_string();
    let first = view.iter_location(start);
    let (x, y) = view.buffer_to_window_coords(gtk::TextWindowType::Widget, first.x(), first.y());
    let last = view.iter_location(end);
    let width = if last.y() == first.y() {
        (last.x() - first.x()).max(1)
    } else {
        view.width() - x
    };
    Hover {
        link: Link { uri: target, text },
        x,
        y,
        width,
        height: first.height(),
        focused,
    }
}

/// The links of `view` a reader can see, in order; links in the collapsed quoted history don't
/// count while it is hidden.
fn visible_links(view: &gtk::TextView) -> Vec<Placed> {
    let Some(text) = Text::of(view) else {
        return Vec::new();
    };
    let hidden = text
        .tag_table()
        .lookup(HIDDEN_TAG)
        .filter(|tag| tag.is_invisible());
    let links = text.imp().links.borrow();
    links
        .iter()
        .filter(|link| {
            hidden
                .as_ref()
                .is_none_or(|hidden| !text.iter_at_offset(link.start).has_tag(hidden))
        })
        .cloned()
        .collect()
}

/// Tab and Shift+Tab in a plain-text body go from link to link, as they do in an HTML body:
/// the link is selected, its target shows in the strip (with the warning, when its text names
/// another address), and Enter opens it. Past the last link the focus goes on.
fn keyboard_links(view: &gtk::TextView, links: &Rc<Links>) {
    let chosen: Rc<Cell<Option<(i32, i32)>>> = Rc::default();
    let keys = gtk::EventControllerKey::new();
    // Before the text view's own Tab, which moves the focus on.
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    let weak = Rc::downgrade(links);
    keys.connect_key_pressed(glib::clone!(
        #[strong]
        chosen,
        move |keys, key, _, state| {
            let (Some(links), Some(view)) = (
                weak.upgrade(),
                keys.widget().and_downcast::<gtk::TextView>(),
            ) else {
                return glib::Propagation::Proceed;
            };
            if !view.has_focus()
                || state.intersects(gdk::ModifierType::CONTROL_MASK | gdk::ModifierType::ALT_MASK)
            {
                return glib::Propagation::Proceed;
            }
            let buffer = view.buffer();
            match key {
                gdk::Key::Tab | gdk::Key::KP_Tab | gdk::Key::ISO_Left_Tab => {
                    let backward = key == gdk::Key::ISO_Left_Tab
                        || state.contains(gdk::ModifierType::SHIFT_MASK);
                    let all = visible_links(&view);
                    let at = chosen.get().map(|(start, _)| start);
                    let next = if backward {
                        all.iter()
                            .rev()
                            .find(|link| at.is_none_or(|at| link.start < at))
                    } else {
                        all.iter()
                            .find(|link| at.is_none_or(|at| link.start > at))
                    };
                    let Some(Placed { start, end, target }) = next.cloned() else {
                        release(&view, &chosen);
                        links.hover(None, None);
                        return glib::Propagation::Proceed;
                    };
                    let (from, to) = (buffer.iter_at_offset(start), buffer.iter_at_offset(end));
                    buffer.select_range(&from, &to);
                    chosen.set(Some((start, end)));
                    let hover = hover_over(&view, &from, &to, target, true);
                    reveal(&view, &hover);
                    links.hover(Some(view.upcast_ref()), Some(&hover));
                    glib::Propagation::Stop
                }
                gdk::Key::Return | gdk::Key::KP_Enter | gdk::Key::ISO_Enter
                    if !state.contains(gdk::ModifierType::SHIFT_MASK) =>
                {
                    let Some((start, end)) = chosen.get() else {
                        return glib::Propagation::Proceed;
                    };
                    let Some(Placed { target, .. }) = visible_links(&view)
                        .into_iter()
                        .find(|link| (link.start, link.end) == (start, end))
                    else {
                        return glib::Propagation::Proceed;
                    };
                    let (from, to) = (buffer.iter_at_offset(start), buffer.iter_at_offset(end));
                    let text = buffer.text(&from, &to, false).to_string();
                    links.open(&Link { uri: target, text });
                    glib::Propagation::Stop
                }
                _ => glib::Propagation::Proceed,
            }
        }
    ));
    view.add_controller(keys);
    let focus = gtk::EventControllerFocus::new();
    let weak = Rc::downgrade(links);
    focus.connect_leave(move |focus| {
        if let Some(view) = focus.widget().and_downcast::<gtk::TextView>()
            && chosen.get().is_some()
        {
            release(&view, &chosen);
            if let Some(links) = weak.upgrade() {
                links.hover(None, None);
            }
        }
    });
    view.add_controller(focus);
}

/// Drops the link Tab chose: its selection and the record of it.
fn release(view: &gtk::TextView, chosen: &Cell<Option<(i32, i32)>>) {
    if let Some((start, end)) = chosen.take() {
        let buffer = view.buffer();
        if let Some((from, to)) = buffer.selection_bounds()
            && (from.offset(), to.offset()) == (start, end)
        {
            buffer.select_range(&from, &from);
        }
    }
}

/// Scrolls the reader's column just enough to show the link `hover` describes.
fn reveal(view: &gtk::TextView, hover: &Hover) {
    let Some(scrolled) = view
        .ancestor(gtk::ScrolledWindow::static_type())
        .and_downcast::<gtk::ScrolledWindow>()
    else {
        return;
    };
    let Some(content) = scrolled.child() else {
        return;
    };
    let Some(point) = view.compute_point(
        &content,
        &gtk::graphene::Point::new(hover.x as f32, hover.y as f32),
    ) else {
        return;
    };
    let adjustment = scrolled.vadjustment();
    let (top, bottom) = (
        f64::from(point.y()),
        f64::from(point.y()) + f64::from(hover.height.max(1)),
    );
    if top < adjustment.value() {
        adjustment.set_value(top);
    } else if bottom > adjustment.value() + adjustment.page_size() {
        adjustment.set_value(bottom - adjustment.page_size());
    }
}

/// The strip on hover, a pointer cursor over links, and a click (without a selection) opens.
fn follow_links(view: &gtk::TextView, links: &Rc<Links>) {
    let over = Rc::new(Cell::new(false));
    let motion = gtk::EventControllerMotion::new();
    let weak = Rc::downgrade(links);
    motion.connect_motion(glib::clone!(
        #[strong]
        over,
        move |motion, x, y| {
            let (Some(links), Some(view)) = (
                weak.upgrade(),
                motion.widget().and_downcast::<gtk::TextView>(),
            ) else {
                return;
            };
            let hover = link_at(&view, x, y);
            view.set_cursor_from_name(Some(if hover.is_some() { "pointer" } else { "text" }));
            if hover.is_some() || over.get() {
                links.hover(Some(view.upcast_ref()), hover.as_ref());
            }
            over.set(hover.is_some());
        }
    ));
    let weak = Rc::downgrade(links);
    motion.connect_leave(glib::clone!(
        #[strong]
        over,
        move |_| {
            if over.replace(false)
                && let Some(links) = weak.upgrade()
            {
                links.hover(None, None);
            }
        }
    ));
    view.add_controller(motion);
    let click = gtk::GestureClick::builder().button(0).build();
    let weak = Rc::downgrade(links);
    click.connect_released(move |click, _, x, y| {
        let button = click.current_button();
        let (Some(links), Some(view)) = (
            weak.upgrade(),
            click.widget().and_downcast::<gtk::TextView>(),
        ) else {
            return;
        };
        if !(button == gdk::BUTTON_PRIMARY || button == gdk::BUTTON_MIDDLE)
            || view.buffer().has_selection()
        {
            return;
        }
        if let Some(hover) = link_at(&view, x, y) {
            links.open(&hover.link);
        }
    });
    view.add_controller(click);
    keyboard_links(view, links);
}
