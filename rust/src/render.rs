use std::{
    fmt::Write as _,
    io::{self, Write},
};

use leak::ansi;

use crate::{
    project::{Projection, TermCell, TermColor, TermStyle},
    style::{Attrs, Underline},
};

const AUTOWRAP: u16 = 7;

/// Draws [`Projection`]s on a terminal, sending only what changed.
///
/// Each one is sent in a single write, so nothing else can end up in the
/// middle of it. The terminal is left with no attributes set and with
/// autowrap on. Where the cursor ends up isn't specified.
#[derive(Debug)]
pub struct Renderer {
    /// What the terminal shows, if that's known.
    shown: Option<Projection>,
    synchronized: bool,
    buffer: String,
}

impl Default for Renderer {
    fn default() -> Self {
        Self::new()
    }
}

impl Renderer {
    /// A renderer that knows nothing about what the terminal shows, so it
    /// starts by drawing everything.
    pub fn new() -> Self {
        Self {
            shown: None,
            synchronized: true,
            buffer: String::new(),
        }
    }

    /// Whether to ask the terminal to show each update all at once, which is
    /// on to begin with. Terminals that can't do it ignore the request.
    pub fn set_synchronized(&mut self, on: bool) {
        self.synchronized = on;
    }

    /// Makes the next draw start over. Call it when something else may have
    /// written to the terminal.
    pub fn invalidate(&mut self) {
        self.shown = None;
    }

    /// Makes `out` show `next`. Writes nothing if it already does.
    ///
    /// The whole screen is drawn the first time, when the size changed, and
    /// after an error, since there's no telling how much got through.
    pub fn draw(&mut self, out: &mut impl Write, next: Projection) -> io::Result<()> {
        // Stays empty if writing fails.
        let shown = self.shown.take();
        let shown = shown.filter(|s| (s.width(), s.height()) == (next.width(), next.height()));

        self.buffer.clear();
        let mut pen = Pen {
            out: &mut self.buffer,
            style: TermStyle::default(),
            at: None,
        };
        if shown.is_none() {
            pen.send(ansi::reset());
            pen.send(ansi::erase_display(2));
        }
        let mut old_rows = shown.as_ref().map(Projection::rows);
        for (row, cells) in (0..).zip(next.rows()) {
            let old = old_rows.as_mut().and_then(Iterator::next);
            pen.row(row, cells, old);
        }
        if pen.style != TermStyle::default() {
            pen.send(ansi::reset());
        }

        if !self.buffer.is_empty() {
            // Writing to the last column could otherwise scroll the screen.
            let mut start = ansi::private_mode(AUTOWRAP, false).to_string();
            let mut end = ansi::private_mode(AUTOWRAP, true).to_string();
            if self.synchronized {
                start.insert_str(0, &ansi::synchronized_output(true).to_string());
                end += &ansi::synchronized_output(false).to_string();
            }
            self.buffer.insert_str(0, &start);
            self.buffer += &end;
            out.write_all(self.buffer.as_bytes())?;
            out.flush()?;
        }
        self.shown = Some(next);
        Ok(())
    }
}

/// Where and how the terminal would write next.
struct Pen<'a> {
    out: &'a mut String,
    style: TermStyle,
    at: Option<(u16, u16)>,
}

impl Pen<'_> {
    fn send(&mut self, sequence: impl std::fmt::Display) {
        write!(self.out, "{sequence}").expect("writing to a String can't fail");
    }

    fn row(&mut self, row: u16, cells: &[TermCell], old: Option<&[TermCell]>) {
        let changed = |i: usize| old.is_none_or(|old| old.get(i) != cells.get(i));
        for (i, cell) in cells.iter().enumerate() {
            // The first half of a wide cell draws the second. A projection
            // gives both the same style, so neither changes alone.
            if cell.width() == 0 || !changed(i) {
                continue;
            }
            let col = i as u16;
            if self.at != Some((row, col)) {
                self.send(ansi::cursor_position(row + 1, col + 1));
            }
            self.set_style(cell.style());
            self.out.push_str(cell.text());
            self.at = Some((row, col + u16::from(cell.width())));
        }
    }

    fn set_style(&mut self, new: TermStyle) {
        let old = self.style;
        if new == old {
            return;
        }
        // Only a reset turns off just one of bold and dim, or goes back to a
        // default color, in the sequences every terminal knows.
        let lost = |old, new| old != new && new == TermColor::Default;
        let old = if !new.attrs.contains(old.attrs)
            || (old.underline != new.underline && new.underline == Underline::None)
            || lost(old.fg, new.fg)
            || lost(old.bg, new.bg)
            || lost(old.underline_color, new.underline_color)
        {
            self.send(ansi::reset());
            TermStyle::default()
        } else {
            old
        };
        let gained = |attr| new.attrs.contains(attr) && !old.attrs.contains(attr);
        if gained(Attrs::BOLD) {
            self.send(ansi::bold(true));
        }
        if gained(Attrs::DIM) {
            self.send(ansi::dim(true));
        }
        if gained(Attrs::ITALIC) {
            self.send(ansi::italic(true));
        }
        if gained(Attrs::STRIKETHROUGH) {
            self.send(ansi::strike(true));
        }
        if gained(Attrs::REVERSE) {
            self.send(ansi::reverse(true));
        }
        if new.underline != old.underline {
            match new.underline {
                Underline::None => {}
                Underline::Single => self.send(ansi::underline(true)),
                Underline::Double => self.send("\x1b[4:2m"),
                Underline::Curly => self.send("\x1b[4:3m"),
                Underline::Dotted => self.send("\x1b[4:4m"),
                Underline::Dashed => self.send("\x1b[4:5m"),
            }
        }
        if new.fg != old.fg {
            match new.fg {
                TermColor::Default => {}
                TermColor::Ansi(n) => self.send(ansi::fg_color(n)),
                TermColor::Indexed(n) => self.send(ansi::fg_256(n)),
                TermColor::Rgb(r, g, b) => self.send(ansi::fg_true_color(r, g, b)),
            }
        }
        if new.bg != old.bg {
            match new.bg {
                TermColor::Default => {}
                TermColor::Ansi(n) => self.send(ansi::bg_color(n)),
                TermColor::Indexed(n) => self.send(ansi::bg_256(n)),
                TermColor::Rgb(r, g, b) => self.send(ansi::bg_true_color(r, g, b)),
            }
        }
        if new.underline_color != old.underline_color {
            match new.underline_color {
                TermColor::Default => {}
                TermColor::Ansi(n) | TermColor::Indexed(n) => {
                    self.send(format_args!("\x1b[58:5:{n}m"));
                }
                TermColor::Rgb(r, g, b) => self.send(format_args!("\x1b[58:2::{r}:{g}:{b}m")),
            }
        }
        self.style = new;
    }
}
