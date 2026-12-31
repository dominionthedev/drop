use std::ops::{BitOr, BitOrAssign};

use crate::color::Color;

/// A set of text attributes, combined with `|`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Attrs(u8);

impl Attrs {
    /// No attributes.
    pub const NONE: Self = Self(0);
    /// Bold.
    pub const BOLD: Self = Self(1);
    /// Dim.
    pub const DIM: Self = Self(1 << 1);
    /// Italic.
    pub const ITALIC: Self = Self(1 << 2);
    /// Strikethrough.
    pub const STRIKETHROUGH: Self = Self(1 << 3);
    /// Foreground and background swapped.
    pub const REVERSE: Self = Self(1 << 4);

    /// Whether every attribute in `other` is in this set.
    pub fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}

impl BitOr for Attrs {
    type Output = Self;
    fn bitor(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}

impl BitOrAssign for Attrs {
    fn bitor_assign(&mut self, other: Self) {
        self.0 |= other.0;
    }
}

/// The shape of an underline.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(missing_docs)]
pub enum Underline {
    #[default]
    None,
    Single,
    Double,
    Curly,
    Dotted,
    Dashed,
}

/// Identifies a hyperlink. Reserved: links aren't specified yet, and this has
/// no effect. 0 is no link.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct LinkId(pub u32);

/// Colors and attributes. The default is the terminal's own colors and no
/// attributes.
///
/// ```
/// use drop::{Attrs, Oklch, Style};
///
/// let warning = Style {
///     fg: Oklch::new(0.8, 0.16, 80.0).into(),
///     attrs: Attrs::BOLD | Attrs::ITALIC,
///     ..Style::default()
/// };
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Style {
    /// Text color.
    pub fg: Color,
    /// Background color.
    pub bg: Color,
    /// Underline color. Unset means the text's.
    pub underline_color: Color,
    /// Bold and so on.
    pub attrs: Attrs,
    /// Underline shape.
    pub underline: Underline,
    /// Reserved, with no effect yet.
    pub link: LinkId,
}
