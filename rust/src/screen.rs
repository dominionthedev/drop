use crate::{
    cell::Cell,
    color::{Color, Oklch, Palette, quantize},
    style::Style,
    surface::Surface,
};

/// How a layer combines with what is below it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Mode {
    /// Painted cells replace the text below. A color they leave unset is
    /// taken from below, so a label on a panel keeps the panel's background.
    #[default]
    Cover,
    /// Only the colors count, blended over those below. The text below stays,
    /// which is what dimming a backdrop needs.
    Tint,
}

/// A [`Surface`] and how it's placed on a [`Screen`].
///
/// ```
/// use drop::{Layer, Mode, Surface};
///
/// let backdrop = Layer::new(Surface::new(80, 24)).z(1).mode(Mode::Tint).opacity(0.5);
/// ```
#[derive(Clone, Debug)]
pub struct Layer {
    /// What it shows.
    pub surface: Surface,
    /// The row its top left cell is on. May be off the screen.
    pub row: i32,
    /// The column its top left cell is on. May be off the screen.
    pub col: i32,
    /// Higher is on top. Equal ones stack in the order they were added.
    pub z: i32,
    /// Whether it's drawn at all.
    pub visible: bool,
    /// How it combines with what is below.
    pub mode: Mode,
    opacity: u8,
}

impl Layer {
    /// An opaque, visible layer at the top left, at depth 0.
    pub fn new(surface: Surface) -> Self {
        Self {
            surface,
            row: 0,
            col: 0,
            z: 0,
            visible: true,
            mode: Mode::Cover,
            opacity: 255,
        }
    }

    /// Places its top left cell at `row`, `col`.
    pub fn at(self, row: i32, col: i32) -> Self {
        Self { row, col, ..self }
    }

    /// Sets its depth.
    pub fn z(self, z: i32) -> Self {
        Self { z, ..self }
    }

    /// Sets how it combines with what is below.
    pub fn mode(self, mode: Mode) -> Self {
        Self { mode, ..self }
    }

    /// Sets its opacity.
    pub fn opacity(mut self, opacity: f64) -> Self {
        self.set_opacity(opacity);
        self
    }

    /// Sets its opacity, from 0 (not drawn) to 1.
    ///
    /// A cell holds one character, so a see-through layer's text still
    /// replaces the text below. Only its colors fade.
    pub fn set_opacity(&mut self, opacity: f64) {
        self.opacity = quantize(opacity, 255.0) as u8;
    }
}

/// The terminal's own colors, which unset colors blend as.
///
/// Ask the terminal for them. When one isn't known, a color blended with it
/// is used at full strength.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Defaults {
    /// Text color.
    pub fg: Option<Oklch>,
    /// Background color.
    pub bg: Option<Oklch>,
}

/// Layers, composed into what the terminal should show.
///
/// A screen does no I/O, so one can be built, inspected and compared with no
/// terminal around.
#[derive(Clone, Debug)]
pub struct Screen {
    width: u16,
    height: u16,
    layers: Vec<(String, Layer)>,
}

impl Screen {
    /// A screen with no layers.
    pub fn new(width: u16, height: u16) -> Self {
        Self {
            width,
            height,
            layers: vec![],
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

    /// Changes the size, for when the terminal's did. Layers stay as they
    /// are.
    pub fn resize(&mut self, width: u16, height: u16) {
        self.width = width;
        self.height = height;
    }

    /// Adds a layer, replacing any with the same name.
    pub fn add_layer(&mut self, name: impl Into<String>, layer: Layer) {
        let name = name.into();
        match self.layer_mut(&name) {
            Some(old) => *old = layer,
            None => self.layers.push((name, layer)),
        }
    }

    /// The layer with this name.
    pub fn layer(&self, name: &str) -> Option<&Layer> {
        self.layers
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, layer)| layer)
    }

    /// The layer with this name, to change it.
    pub fn layer_mut(&mut self, name: &str) -> Option<&mut Layer> {
        self.layers
            .iter_mut()
            .find(|(n, _)| n == name)
            .map(|(_, layer)| layer)
    }

    /// Takes the layer with this name off the screen.
    pub fn remove_layer(&mut self, name: &str) -> Option<Layer> {
        let i = self.layers.iter().position(|(n, _)| n == name)?;
        Some(self.layers.remove(i).1)
    }

    /// Composes the visible layers into one surface with no holes.
    ///
    /// Only blended colors are looked up in the palette. The rest keep their
    /// tokens.
    pub fn resolve(&self, palette: &Palette, defaults: &Defaults) -> Surface {
        let mut out = Surface::new(self.width, self.height);
        let mut layers: Vec<_> = self
            .layers
            .iter()
            .map(|(_, l)| l)
            .filter(|l| l.visible && l.opacity > 0)
            .collect();
        layers.sort_by_key(|l| l.z);
        for layer in layers {
            compose(
                &mut out,
                layer,
                &Blend {
                    palette,
                    defaults,
                    opacity: layer.opacity,
                },
            );
        }
        out
    }
}

fn compose(out: &mut Surface, layer: &Layer, blend: &Blend) {
    for (row, cells) in (i64::from(layer.row)..).zip(layer.surface.rows()) {
        for (col, cell) in (i64::from(layer.col)..).zip(cells) {
            if cell.is_unpainted() {
                continue;
            }
            if layer.mode == Mode::Tint {
                if let Some(below) = out.style_mut(row, col) {
                    blend.tint(cell.style, below);
                }
                continue;
            }
            // A wide cell places both its halves.
            if cell.is_continuation() {
                continue;
            }
            let Some(below) = out.at(row, col) else {
                continue;
            };
            let style = blend.cover(cell.style, below.style);
            if out.put(row, col, cell.clone().with_style(style)) && cell.width() == 2 {
                out.put(row, col + 1, Cell::continuation(style));
            }
        }
    }
}

struct Blend<'a> {
    palette: &'a Palette,
    defaults: &'a Defaults,
    opacity: u8,
}

impl Blend<'_> {
    fn cover(&self, top: Style, below: Style) -> Style {
        let or = |color, below| if color == Color::Unset { below } else { color };
        let bg = self
            .mix(top.bg, below.bg, self.defaults.bg)
            .unwrap_or(below.bg);
        // Text fades in from the background it sits on, not from the color of
        // the text it replaces.
        let on_bg = |color| self.mix(color, bg, self.defaults.bg).unwrap_or_default();
        let mut fg = or(top.fg, below.fg);
        // The terminal's own text color fades too, if it's known.
        if fg == Color::Unset && self.opacity < 255 {
            fg = self.defaults.fg.map_or(fg, Color::from);
        }
        let underline_color = on_bg(or(top.underline_color, below.underline_color));
        Style {
            fg: on_bg(fg),
            bg,
            underline_color,
            ..top
        }
    }

    fn tint(&self, top: Style, below: &mut Style) {
        let Defaults { fg, bg } = *self.defaults;
        below.fg = self.mix(top.fg, below.fg, fg).unwrap_or(below.fg);
        below.bg = self.mix(top.bg, below.bg, bg).unwrap_or(below.bg);
        // An unset underline color follows the text's, tint included.
        if let color @ (Color::Literal(_) | Color::Token(_)) = below.underline_color {
            below.underline_color = self.mix(top.underline_color, color, fg).unwrap_or(color);
        }
    }

    /// `top` over `below`, which looks like `default` where it's unset.
    /// `None` if `top` contributes nothing.
    fn mix(&self, top: Color, below: Color, default: Option<Oklch>) -> Option<Color> {
        let color = self.palette.resolve(top);
        let alpha = color.map_or(255, |c| u32::from(c.a)) * u32::from(self.opacity);
        let alpha = ((alpha + 127) / 255) as u8;
        if top == Color::Unset {
            return None;
        }
        if alpha == 255 {
            return Some(top); // Not blended, so a token stays one.
        }
        let color = color?;
        match self.palette.resolve(below).or(default) {
            Some(below) => Some(color.over(below, alpha).into()),
            None if alpha == 0 => None,
            None => Some(Oklch { a: 255, ..color }.into()),
        }
    }
}
