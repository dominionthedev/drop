//! Build a terminal's screen from layers of cells, and draw only what
//! changed.
//!
//! 1. Text is written on [`Surface`]s.
//! 2. A [`Screen`] stacks them as [`Layer`]s and resolves them into one.
//! 3. A [`Projection`] is that surface in the colors one terminal has.
//! 4. A [`Renderer`] sends the terminal the difference.
//!
//! Only the last step does any I/O.
#![deny(unsafe_code)]
#![warn(missing_docs)]

mod cell;
mod color;
mod convert;
mod project;
mod render;
mod screen;
mod style;
mod surface;
mod unicode;

pub use cell::{Cell, cells, text_width};
pub use color::{Color, Oklch, Palette, Token};
pub use project::{Capabilities, ColorDepth, Projection, TermCell, TermColor, TermStyle};
pub use render::Renderer;
pub use screen::{Defaults, Layer, Mode, Screen};
pub use style::{Attrs, LinkId, Style, Underline};
pub use surface::Surface;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;
