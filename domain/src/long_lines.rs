//! Long lines of plain text, broken for display only. GTK lays a line out in time that grows
//! faster than the line's length, on the thread that draws the window, and a message's lines
//! have no limit (a pasted token, minified JSON, a paragraph that was never wrapped). The views
//! show a long line as pieces, each laid out as a line of its own, and leave the breaks out of
//! what is copied; the text itself isn't changed.

use std::ops::Range;

/// The characters of a line laid out at once. An ordinary paragraph is far below it.
pub const PIECE_CHARS: usize = 4096;
/// A piece with this many characters and no place to wrap among them is wrapped anywhere:
/// looking for a better place is what takes GTK the most time.
const UNBROKEN_CHARS: usize = 1024;

/// How a text's long lines are shown, in bytes of the text.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Layout {
    /// Where a line is broken, in order: after a space where there is one.
    pub breaks: Vec<usize>,
    /// The pieces wrapped between any two characters, in order.
    pub unbroken: Vec<Range<usize>>,
}

/// The characters that end a line in GTK's text view.
const LINE_ENDS: [char; 3] = ['\n', '\r', '\u{2029}'];

/// The layout of `text`; empty for a text whose lines are all short.
pub fn layout(text: &str) -> Layout {
    let mut layout = Layout::default();
    let mut start = 0;
    for line in text.split_inclusive(LINE_ENDS) {
        let content = line.trim_end_matches(LINE_ENDS);
        if content.len() > PIECE_CHARS && content.chars().nth(PIECE_CHARS).is_some() {
            break_line(content, start, &mut layout);
        }
        start += line.len();
    }
    layout
}

/// Breaks `line`, which starts at byte `start` of the text.
fn break_line(line: &str, mut start: usize, layout: &mut Layout) {
    let mut rest = line;
    while !rest.is_empty() {
        let (piece, after) = rest.split_at(piece_end(rest));
        if rest.len() < line.len() {
            layout.breaks.push(start);
        }
        let unbroken = |run: &str| {
            run.len() >= UNBROKEN_CHARS && run.chars().nth(UNBROKEN_CHARS - 1).is_some()
        };
        if piece.split(wraps_at).any(unbroken) {
            layout.unbroken.push(start..start + piece.len());
        }
        start += piece.len();
        rest = after;
    }
}

/// A line wraps at `c`: a space, or a character of a script written without spaces.
fn wraps_at(c: char) -> bool {
    c.is_whitespace() || matches!(c, '\u{2e80}'..='\u{9fff}' | '\u{ac00}'..='\u{d7a3}')
}

/// Where the first piece of `line` ends: at its end when it is short enough, else after the
/// last space of the second half of [`PIECE_CHARS`], else there.
fn piece_end(line: &str) -> usize {
    let Some((limit, _)) = line.char_indices().nth(PIECE_CHARS) else {
        return line.len();
    };
    line[..limit]
        .char_indices()
        .rev()
        .take(PIECE_CHARS / 2)
        .find(|(_, c)| c.is_whitespace())
        .map_or(limit, |(at, space)| at + space.len_utf8())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pieces of `text`, with whether each is wrapped anywhere.
    fn pieces(text: &str) -> Vec<(&str, bool)> {
        let layout = layout(text);
        let mut ends = layout.breaks.clone();
        ends.push(text.len());
        let mut start = 0;
        ends.into_iter()
            .map(|end| {
                let unbroken = layout.unbroken.iter().any(|range| range.contains(&start));
                let piece = &text[start..end];
                start = end;
                (piece, unbroken)
            })
            .collect()
    }

    #[test]
    fn ordinary_text_is_left_alone() {
        let paragraph = "plain words here ".repeat(PIECE_CHARS / 17);
        let token = "x".repeat(PIECE_CHARS);
        let text = format!("Hi,\n\n{paragraph}\r\n> {paragraph}\n{token}\n\nAda\n");
        assert_eq!(layout(&text), Layout::default());
        assert_eq!(layout(""), Layout::default());
        assert_eq!(layout(&"æ".repeat(PIECE_CHARS)), Layout::default());
    }

    #[test]
    fn a_long_paragraph_is_broken_after_a_space() {
        let text = format!("{}end\n", "plain words here ".repeat(1000));
        let pieces = pieces(&text);
        assert_eq!(pieces.len(), 5);
        for (piece, unbroken) in &pieces {
            assert!(piece.len() <= PIECE_CHARS && !unbroken);
            assert!(piece.ends_with([' ', '\n']), "{piece:?}");
        }
    }

    #[test]
    fn a_long_run_is_broken_anywhere() {
        for unit in ["x", ")", "æ", "-_", "🙂"] {
            let count = 10_000 / unit.chars().count();
            let text = format!("Key:\n{}\nAda", unit.repeat(count));
            let pieces = pieces(&text);
            assert_eq!(pieces.len(), 3, "{unit}");
            assert!(
                pieces[1].1 && pieces[1].0.chars().count() == PIECE_CHARS,
                "{unit}"
            );
        }
        let text = format!("The key is {} and no more.", "x".repeat(9000));
        let last = pieces(&text).pop();
        assert_eq!(
            last.map(|(piece, _)| piece.ends_with(" and no more.")),
            Some(true)
        );
    }

    #[test]
    fn text_without_spaces_keeps_its_own_wrapping() {
        let text = "日本語の文章には空白がない。".repeat(500);
        let pieces = pieces(&text);
        assert_eq!(pieces.len(), 2);
        assert!(pieces.iter().all(|(_, unbroken)| !unbroken));
    }

    #[test]
    fn no_break_stands_at_a_line_s_end_or_inside_it() {
        for end in ["\n", "\r\n", "\r", "\u{2029}"] {
            let text = format!("{}{end}", "x".repeat(2 * PIECE_CHARS));
            assert_eq!(layout(&text).breaks, [PIECE_CHARS], "{end:?}");
        }
        for text in [
            "x".repeat(1 << 20),
            " ".repeat(1 << 20),
            "a ".repeat(1 << 19),
        ] {
            let layout = layout(&text);
            assert!(layout.breaks.is_sorted());
            assert!(layout.breaks.len() <= text.len() / (PIECE_CHARS / 2));
            let longest = layout.breaks.windows(2).map(|pair| pair[1] - pair[0]).max();
            assert!(longest.is_some_and(|longest| longest <= PIECE_CHARS));
        }
    }
}
