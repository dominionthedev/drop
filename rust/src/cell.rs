use std::fmt;

use crate::{style::Style, unicode};

/// Text of up to 22 bytes, which is nearly every cell, is kept inline.
#[derive(Clone, PartialEq, Eq, Hash)]
pub(crate) enum Text {
    // Unused bytes are zero, so equal text is equal.
    Inline(u8, [u8; Self::INLINE]),
    Heap(Box<str>),
}

impl Text {
    const INLINE: usize = 22;

    pub(crate) fn new(s: &str) -> Self {
        let mut bytes = [0; Self::INLINE];
        match bytes.get_mut(..s.len()) {
            Some(room) => {
                room.copy_from_slice(s.as_bytes());
                Self::Inline(s.len() as u8, bytes)
            }
            None => Self::Heap(s.into()),
        }
    }

    pub(crate) fn as_str(&self) -> &str {
        match self {
            Self::Inline(len, bytes) => {
                std::str::from_utf8(&bytes[..usize::from(*len)]).expect("copied from a str")
            }
            Self::Heap(s) => s,
        }
    }
}

/// What occupies one position in a [`Surface`](crate::Surface).
///
/// Positions are columns, not characters. A cell holds a whole grapheme
/// cluster (what a person sees as one character), and a wide one takes two
/// cells: the first holds the text and has width 2, and the second is a
/// *continuation* with width 0 and no text.
///
/// A cell with width 1 and no text is *unpainted*: a hole that shows the
/// layer below. That's not the same as a space, which is painted.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Cell {
    pub(crate) text: Text,
    width: u8,
    pub(crate) style: Style,
}

impl Cell {
    pub(crate) fn new(text: &str, width: u8, style: Style) -> Self {
        Self {
            text: Text::new(text),
            width,
            style,
        }
    }

    pub(crate) fn blank(style: Style) -> Self {
        Self::new(" ", 1, style)
    }

    pub(crate) fn unpainted() -> Self {
        Self::new("", 1, Style::default())
    }

    pub(crate) fn continuation(style: Style) -> Self {
        Self::new("", 0, style)
    }

    pub(crate) fn with_style(self, style: Style) -> Self {
        Self { style, ..self }
    }

    /// The whole grapheme cluster. Empty for a continuation and for an
    /// unpainted cell.
    pub fn text(&self) -> &str {
        self.text.as_str()
    }

    /// The columns it takes: 1 or 2, or 0 for a continuation.
    pub fn width(&self) -> u8 {
        self.width
    }

    /// Its colors and attributes.
    pub fn style(&self) -> Style {
        self.style
    }

    /// Whether this is the second column of a wide cell.
    pub fn is_continuation(&self) -> bool {
        self.width == 0
    }

    /// Whether this is a hole that shows the layer below.
    pub fn is_unpainted(&self) -> bool {
        self.width == 1 && self.text().is_empty()
    }
}

impl fmt::Debug for Cell {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Cell")
            .field("text", &self.text())
            .field("width", &self.width)
            .field("style", &self.style)
            .finish()
    }
}

/// Splits `text` into cells, one per column.
///
/// Whatever takes no column by itself, such as a control character, is left
/// out.
pub fn cells(text: &str, style: Style) -> impl Iterator<Item = Cell> {
    unicode::clusters(text)
        .filter(|&(_, width)| width > 0)
        .flat_map(move |(cluster, width)| {
            let continuation = (width == 2).then(|| Cell::continuation(style));
            std::iter::once(Cell::new(cluster, width, style)).chain(continuation)
        })
}

/// The columns `text` takes.
pub fn text_width(text: &str) -> usize {
    unicode::clusters(text)
        .map(|(_, width)| usize::from(width))
        .sum()
}
