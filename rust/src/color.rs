use std::collections::HashMap;

/// A color with alpha, in OKLCH.
///
/// OKLCH is the space drop blends, fades and matches colors in, because
/// equal steps there look equal.
///
/// Components are fixed-point integers, so colors compare exactly. The steps
/// are far smaller than anyone can see.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Oklch {
    pub(crate) l: u16,
    pub(crate) c: u16,
    pub(crate) h: u16,
    pub(crate) a: u8,
}

const MAX_CHROMA: f64 = 0.5;

impl Oklch {
    /// An opaque color: lightness 0 to 1, chroma 0 to 0.5, hue in degrees.
    ///
    /// Lightness and chroma are clamped and hue wraps. NaN counts as 0. A
    /// color without chroma has no hue, so its hue is stored as 0.
    pub fn new(lightness: f64, chroma: f64, hue: f64) -> Self {
        let c = quantize(chroma / MAX_CHROMA, 65535.0) as u16;
        let turns = (hue / 360.0).rem_euclid(1.0);
        Self {
            l: quantize(lightness, 65535.0) as u16,
            c,
            // A hue just under 360 rounds up to 65536, which is 0 again. NaN
            // and infinity end up as 0 too.
            h: if c == 0 {
                0
            } else {
                (turns * 65536.0).round() as u32 as u16
            },
            a: 255,
        }
    }

    /// The color a screen shows for 8-bit sRGB values.
    pub fn from_srgb(r: u8, g: u8, b: u8) -> Self {
        crate::convert::from_srgb(r, g, b)
    }

    /// The same color with an alpha from 0 to 1.
    pub fn with_alpha(self, alpha: f64) -> Self {
        Self {
            a: quantize(alpha, 255.0) as u8,
            ..self
        }
    }

    /// Lightness, 0 to 1.
    pub fn lightness(self) -> f64 {
        f64::from(self.l) / 65535.0
    }

    /// Chroma, 0 to 0.5.
    pub fn chroma(self) -> f64 {
        f64::from(self.c) / 65535.0 * MAX_CHROMA
    }

    /// Hue in degrees, 0 up to 360.
    pub fn hue(self) -> f64 {
        f64::from(self.h) * 360.0 / 65536.0
    }

    /// Alpha, 0 to 1.
    pub fn alpha(self) -> f64 {
        f64::from(self.a) / 255.0
    }

    /// `self` at `alpha` of 255 (which stands in for its own) over `below`.
    ///
    /// Integers only, so every platform and both versions of drop get the
    /// same result.
    pub(crate) fn over(self, below: Self, alpha: u8) -> Self {
        let top = u64::from(alpha) * 255;
        let rest = u64::from(below.a) * u64::from(255 - alpha);
        let sum = top + rest;
        if sum == 0 {
            return Self { a: 0, ..below };
        }
        let mix =
            |t: u16, b: u16| ((u64::from(t) * top + u64::from(b) * rest + sum / 2) / sum) as u16;
        let c = mix(self.c, below.c);
        // A gray has no hue of its own, so the other color's holds. Otherwise
        // the hue moves along the shorter way round, forward when they tie.
        let h = if c == 0 {
            0
        } else if self.c == 0 {
            below.h
        } else if below.c == 0 {
            self.h
        } else {
            let forward = u64::from(self.h.wrapping_sub(below.h));
            if forward <= 32768 {
                below
                    .h
                    .wrapping_add(((forward * top + sum / 2) / sum) as u16)
            } else {
                let back = 65536 - forward;
                below.h.wrapping_sub(((back * top + sum / 2) / sum) as u16)
            }
        };
        Self {
            l: mix(self.l, below.l),
            c,
            h,
            a: ((sum + 127) / 255) as u8,
        }
    }
}

/// Maps 0..=1 onto 0..=steps. NaN stays NaN, which casts to 0.
pub(crate) fn quantize(v: f64, steps: f64) -> f64 {
    (v.clamp(0.0, 1.0) * steps).round()
}

/// Names an entry in a [`Palette`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Token(pub u16);

/// The color of something in a cell.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Color {
    /// No opinion: a layer below shows through, and if there is none it's
    /// the terminal's own color.
    #[default]
    Unset,
    /// This color.
    Literal(Oklch),
    /// Whatever the palette has for this token when the screen is drawn.
    Token(Token),
}

impl From<Oklch> for Color {
    fn from(c: Oklch) -> Self {
        Self::Literal(c)
    }
}

impl From<Token> for Color {
    fn from(t: Token) -> Self {
        Self::Token(t)
    }
}

/// The colors tokens stand for.
///
/// Cells keep the token, so changing the palette restyles everything that
/// uses it without touching a cell. An entry is always a color and never
/// another token.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Palette(HashMap<Token, Oklch>);

impl Palette {
    /// An empty palette.
    pub fn new() -> Self {
        Self::default()
    }

    /// Makes `token` stand for `color`.
    pub fn set(&mut self, token: Token, color: Oklch) {
        self.0.insert(token, color);
    }

    /// The color `token` stands for.
    pub fn get(&self, token: Token) -> Option<Oklch> {
        self.0.get(&token).copied()
    }

    /// The actual color, or `None` if it's unset or a token with no entry.
    pub fn resolve(&self, color: Color) -> Option<Oklch> {
        match color {
            Color::Unset => None,
            Color::Literal(c) => Some(c),
            Color::Token(t) => self.get(t),
        }
    }
}

impl FromIterator<(Token, Oklch)> for Palette {
    fn from_iter<I: IntoIterator<Item = (Token, Oklch)>>(entries: I) -> Self {
        Self(entries.into_iter().collect())
    }
}
