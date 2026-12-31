use std::{collections::HashMap, fmt};

use crate::{
    cell::{Cell, Text},
    color::{Color, Oklch, Palette},
    convert,
    style::{Attrs, Underline},
    surface::Surface,
};

/// The colors a terminal can show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorDepth {
    /// None. Attributes are still shown.
    Mono,
    /// The sixteen colors the user's theme sets, with their values if the
    /// terminal told them.
    Ansi16(Option<[[u8; 3]; 16]>),
    /// The 256-color palette.
    Indexed256,
    /// Any 8-bit RGB color.
    TrueColor,
}

/// What a terminal can show. drop sends nothing that isn't in here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Capabilities {
    /// Its colors.
    pub colors: ColorDepth,
    /// Double, curly, dotted and dashed underlines. Without them every
    /// underline is a plain one.
    pub styled_underlines: bool,
    /// Underlines in another color than the text.
    pub underline_color: bool,
}

impl Capabilities {
    /// These colors, and neither kind of fancy underline.
    pub fn new(colors: ColorDepth) -> Self {
        Self {
            colors,
            styled_underlines: false,
            underline_color: false,
        }
    }
}

/// A color a terminal understands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TermColor {
    /// The terminal's own.
    #[default]
    Default,
    /// One of the sixteen its theme sets.
    Ansi(u8),
    /// An entry of the 256-color palette, 16 or higher.
    Indexed(u8),
    /// Red, green and blue.
    Rgb(u8, u8, u8),
}

/// A [`Style`](crate::Style) in a terminal's terms.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct TermStyle {
    /// Text color.
    pub fg: TermColor,
    /// Background color.
    pub bg: TermColor,
    /// Underline color. The default is the text's.
    pub underline_color: TermColor,
    /// Bold and so on.
    pub attrs: Attrs,
    /// Underline shape.
    pub underline: Underline,
}

/// A [`Surface`] turned into exactly what one terminal will show.
///
/// It has no tokens, and two cells in it are equal exactly when the terminal
/// is told the same thing for both. That's what makes comparing it with the
/// one before enough to know what to redraw.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Projection {
    width: u16,
    height: u16,
    cells: Vec<TermCell>,
}

/// One position of a [`Projection`].
#[derive(Clone, PartialEq, Eq)]
pub struct TermCell {
    text: Text,
    width: u8,
    style: TermStyle,
}

impl TermCell {
    /// The text to show. Empty for the second column of a wide cell.
    pub fn text(&self) -> &str {
        self.text.as_str()
    }

    /// The columns it takes: 1 or 2, or 0 for the second column of a wide
    /// cell.
    pub fn width(&self) -> u8 {
        self.width
    }

    /// Its colors and attributes.
    pub fn style(&self) -> TermStyle {
        self.style
    }
}

impl fmt::Debug for TermCell {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:?} (width {}, {:?})",
            self.text(),
            self.width,
            self.style
        )
    }
}

impl Projection {
    /// Works out how a terminal with `capabilities` shows `surface`.
    ///
    /// Colors become the nearest the terminal has, and a token that isn't in
    /// the palette becomes the terminal's own color. Alpha is ignored: by now
    /// there is nothing left to blend with.
    pub fn new(surface: &Surface, palette: &Palette, capabilities: &Capabilities) -> Self {
        let mut projector = Projector {
            palette,
            capabilities,
            seen: HashMap::new(),
        };
        let mut cells: Vec<TermCell> = vec![];
        for row in surface.rows() {
            let mut wide = None;
            for cell in row {
                cells.push(match wide.take() {
                    // Both halves of a wide cell are shown in its style.
                    Some(style) if cell.is_continuation() => TermCell {
                        text: Text::new(""),
                        width: 0,
                        style,
                    },
                    _ => projector.cell(cell),
                });
                wide = (cell.width() == 2).then(|| cells[cells.len() - 1].style);
            }
        }
        Self {
            width: surface.width(),
            height: surface.height(),
            cells,
        }
    }

    /// Columns.
    pub fn width(&self) -> u16 {
        self.width
    }

    /// Rows.
    pub fn height(&self) -> u16 {
        self.height
    }

    /// The rows, top to bottom.
    pub fn rows(&self) -> impl Iterator<Item = &[TermCell]> {
        // A chunk size of 0 panics, and with no columns there are no cells.
        self.cells.chunks(usize::from(self.width).max(1))
    }
}

struct Projector<'a> {
    palette: &'a Palette,
    capabilities: &'a Capabilities,
    /// Screens have few colors, and finding the nearest one isn't cheap.
    seen: HashMap<Oklch, TermColor>,
}

impl Projector<'_> {
    fn cell(&mut self, cell: &Cell) -> TermCell {
        let text = match cell.text() {
            "" => Text::new(" "), // Unpainted.
            // A terminal acts on control characters, so they never reach it.
            text if text.contains(char::is_control) => {
                Text::new(if cell.width() == 2 { "  " } else { " " })
            }
            _ => cell.text.clone(),
        };
        let style = cell.style();
        let Capabilities {
            styled_underlines,
            underline_color,
            ..
        } = *self.capabilities;
        let underline = match style.underline {
            Underline::None => Underline::None,
            kind if styled_underlines => kind,
            _ => Underline::Single,
        };
        let style = TermStyle {
            fg: self.color(style.fg),
            bg: self.color(style.bg),
            underline_color: if underline_color && underline != Underline::None {
                self.color(style.underline_color)
            } else {
                TermColor::Default
            },
            attrs: style.attrs,
            underline,
        };
        TermCell {
            text,
            width: cell.width(),
            style,
        }
    }

    fn color(&mut self, color: Color) -> TermColor {
        let Some(color) = self.palette.resolve(color) else {
            return TermColor::Default;
        };
        let depth = self.capabilities.colors;
        *self.seen.entry(color).or_insert_with(|| match depth {
            ColorDepth::Mono => TermColor::Default,
            ColorDepth::Ansi16(colors) => {
                TermColor::Ansi(convert::to_16(color, &colors.unwrap_or(convert::XTERM_16)))
            }
            ColorDepth::Indexed256 => TermColor::Indexed(convert::to_256(color)),
            ColorDepth::TrueColor => {
                let [r, g, b] = convert::to_srgb(color);
                TermColor::Rgb(r, g, b)
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::Style;

    #[test]
    fn control_characters_become_blanks() {
        let mut surface = Surface::new(3, 1);
        surface.put(0, 0, Cell::new("\x1b[2J", 1, Style::default()));
        surface.put(0, 1, Cell::new("\u{9b}2J", 2, Style::default()));
        surface.put(0, 2, Cell::continuation(Style::default()));
        let shown = Projection::new(
            &surface,
            &Palette::new(),
            &Capabilities::new(ColorDepth::Mono),
        );
        let text: Vec<_> = shown.rows().flatten().map(TermCell::text).collect();
        assert_eq!(text, [" ", "  ", ""]);
    }
}
