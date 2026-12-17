//! Self-test commands for long plain text in the app's own reader and in Show Original: how long
//! the window stood still, and that what is copied is the message's own text. The samples
//! (`files-add long-token`, …) are `reader::samples::LONG_NAMES`.
//!
//! | Command | What it does |
//! | --- | --- |
//! | `plain-watch` | Starts timing the main loop, from zero |
//! | `assert-plain stall-below MS` | Since `plain-watch`, the main loop never stood still for MS milliseconds |
//! | `assert-plain copies NAME` | Everything in the reader's body, selected, reaches the clipboard (Ctrl+C) and the primary selection as the sample NAME's text |
//! | `assert-plain original-copies NAME` | The same for Show Original and NAME's source |
//! | `assert-plain links N` | The reader's body has N live links |

use super::{Harness, StepResult, equal, number};
use crate::reader::{links_in, original_dialog};
use gtk4 as gtk;
use gtk4::glib;
use gtk4::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

/// The commands this module adds to the script format, with their argument counts.
pub(super) const COMMANDS: &[(&str, usize, usize)] =
    &[("plain-watch", 0, 0), ("assert-plain", 2, 2)];

/// How often the main loop is expected to turn while it is timed.
const TICK: Duration = Duration::from_millis(5);

thread_local! {
    /// The longest time between two turns, while the main loop is timed.
    static LONGEST: RefCell<Option<Rc<Cell<Duration>>>> = const { RefCell::new(None) };
}

pub(super) fn handles(command: &str) -> bool {
    COMMANDS.iter().any(|(name, _, _)| *name == command)
}

pub(super) async fn step(harness: &Harness, command: &str, args: &[String]) -> StepResult {
    if command == "plain-watch" {
        watch();
        return Ok(());
    }
    let reader = harness.state.reader().ok_or("the reader isn't installed")?;
    let value = args[1].as_str();
    match args[0].as_str() {
        "stall-below" => {
            // A turn under way ends first.
            glib::timeout_future(4 * TICK).await;
            let longest = LONGEST
                .with(|longest| longest.borrow().as_ref().map(|longest| longest.get()))
                .ok_or("run plain-watch first")?;
            println!("  # the longest stall: {longest:?}");
            if longest < Duration::from_millis(number(value)? as u64) {
                Ok(())
            } else {
                Err(format!("the window stood still for {longest:?}"))
            }
        }
        "copies" => {
            let view = super::reader::plain_view(&reader).ok_or("no plain-text body is shown")?;
            // The message's lines end as the sample's source has them.
            let raw = super::files::added_raw(value)?;
            let text = match sealwax_domain::message::parse(&raw).text_parts.first() {
                Some(part) => sealwax_domain::message::part(&raw, *part)
                    .and_then(|part| part.text)
                    .unwrap_or_default(),
                None => return Err(format!("{value} has no plain text")),
            };
            copies(&view, text.trim_end()).await
        }
        "original-copies" => {
            let open = original_dialog().ok_or("Show Original isn't open")?;
            let raw = super::files::added_raw(value)?;
            copies(&open.text, &String::from_utf8_lossy(&raw)).await
        }
        "links" => equal("links", links_in(&reader.widget()).len(), number(value)?),
        other => Err(format!("assert-plain knows no {other}")),
    }
}

/// Times the main loop from now on; a watch already running starts again from zero.
fn watch() {
    let longest = Rc::new(Cell::new(Duration::ZERO));
    LONGEST.with(|current| current.replace(Some(longest.clone())));
    let last = Cell::new(Instant::now());
    glib::timeout_add_local(TICK, move || {
        let now = Instant::now();
        longest.set(longest.get().max(now - last.replace(now)));
        // Until the next watch takes its place.
        if Rc::strong_count(&longest) == 1 {
            glib::ControlFlow::Break
        } else {
            glib::ControlFlow::Continue
        }
    });
}

async fn copies(view: &gtk::TextView, text: &str) -> StepResult {
    let buffer = view.buffer();
    buffer.select_range(&buffer.start_iter(), &buffer.end_iter());
    view.emit_copy_clipboard();
    for (name, clipboard) in [
        ("clipboard", view.clipboard()),
        ("primary selection", view.primary_clipboard()),
    ] {
        let copied = clipboard
            .read_text_future()
            .await
            .map_err(|error| format!("the {name}: {error}"))?
            .ok_or_else(|| format!("no text in the {name}"))?;
        if copied != text {
            let same = copied
                .bytes()
                .zip(text.bytes())
                .take_while(|(copied, text)| copied == text)
                .count();
            return Err(format!(
                "the {name} holds {} bytes, the text {}; they differ from byte {same}",
                copied.len(),
                text.len()
            ));
        }
    }
    buffer.select_range(&buffer.start_iter(), &buffer.start_iter());
    Ok(())
}
