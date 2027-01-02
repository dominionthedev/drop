//! OKLCH to and from what terminals display.
//! The matrices are from <https://bottosson.github.io/posts/oklab/>.

use std::sync::OnceLock;

use crate::color::Oklch;

/// How far outside 0..=1 a channel may be and still count as displayable.
/// Rounding alone puts pure red and white slightly outside.
const SLACK: f64 = 1e-4;

/// A color in OKLab, where distance is how different two colors look.
type Lab = [f64; 3];

fn lab(c: Oklch) -> Lab {
    let (sin, cos) = c.hue().to_radians().sin_cos();
    [c.lightness(), c.chroma() * cos, c.chroma() * sin]
}

fn distance(x: Lab, y: Lab) -> f64 {
    x.iter().zip(y).map(|(x, y)| (x - y) * (x - y)).sum()
}

fn linear_srgb([l, a, b]: Lab) -> [f64; 3] {
    let cube = |x: f64| x * x * x;
    let l_ = cube(l + 0.3963377774 * a + 0.2158037573 * b);
    let m_ = cube(l - 0.1055613458 * a - 0.0638541728 * b);
    let s_ = cube(l - 0.0894841775 * a - 1.2914855480 * b);
    [
        4.0767416621 * l_ - 3.3077115913 * m_ + 0.2309699292 * s_,
        -1.2684380046 * l_ + 2.6097574011 * m_ - 0.3413193965 * s_,
        -0.0041960863 * l_ - 0.7034186147 * m_ + 1.7076147010 * s_,
    ]
}

fn srgb_to_lab(rgb: [u8; 3]) -> Lab {
    let [r, g, b] = rgb.map(|v| {
        let v = f64::from(v) / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    });
    let l = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b).cbrt();
    let m = (0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b).cbrt();
    let s = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b).cbrt();
    [
        0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s,
        1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s,
        0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s,
    ]
}

pub(crate) fn from_srgb(r: u8, g: u8, b: u8) -> Oklch {
    let [l, x, y] = srgb_to_lab([r, g, b]);
    // The matrices are rounded, which gives grays a trace of chroma.
    let c = if r == g && g == b { 0.0 } else { x.hypot(y) };
    Oklch::new(l, c, y.atan2(x).to_degrees())
}

/// The nearest displayable color with the same lightness and hue. Clipping
/// each channel instead would shift the hue.
fn into_gamut(color: Oklch) -> Oklch {
    let fits = |c: u16| {
        linear_srgb(lab(Oklch { c, ..color }))
            .iter()
            .all(|v| (-SLACK..=1.0 + SLACK).contains(v))
    };
    if fits(color.c) {
        return color;
    }
    let (mut low, mut high) = (0, color.c);
    while high - low > 1 {
        let mid = low + (high - low) / 2;
        if fits(mid) { low = mid } else { high = mid }
    }
    Oklch { c: low, ..color }
}

pub(crate) fn to_srgb(color: Oklch) -> [u8; 3] {
    linear_srgb(lab(into_gamut(color))).map(|v| {
        let v = v.clamp(0.0, 1.0);
        let v = if v <= 0.0031308 {
            v * 12.92
        } else {
            1.055 * v.powf(1.0 / 2.4) - 0.055
        };
        (v * 255.0).round() as u8
    })
}

/// The entry of `colors` that looks most like `color`, the first on a tie.
fn nearest(color: Oklch, colors: impl Iterator<Item = Lab>) -> usize {
    let target = lab(into_gamut(color));
    let mut best = (0, f64::INFINITY);
    for (i, c) in colors.enumerate() {
        let d = distance(target, c);
        if d < best.1 {
            best = (i, d);
        }
    }
    best.0
}

/// The nearest of colors 16 to 255. The first sixteen are the user's to
/// change, so they're never picked.
pub(crate) fn to_256(color: Oklch) -> u8 {
    static FIXED: OnceLock<Vec<Lab>> = OnceLock::new();
    let fixed = FIXED.get_or_init(|| {
        let level = |v: u8| if v == 0 { 0 } else { 55 + 40 * v };
        let cube = (0..216).map(|i| [level(i / 36), level(i / 6 % 6), level(i % 6)]);
        let grays = (0..24).map(|i| [8 + 10 * i; 3]);
        cube.chain(grays).map(srgb_to_lab).collect()
    });
    16 + nearest(color, fixed.iter().copied()) as u8
}

/// The nearest of the terminal's sixteen colors.
pub(crate) fn to_16(color: Oklch, colors: &[[u8; 3]; 16]) -> u8 {
    nearest(color, colors.iter().map(|&c| srgb_to_lab(c))) as u8
}

/// xterm's defaults, for when the terminal's own aren't known.
pub(crate) const XTERM_16: [[u8; 3]; 16] = [
    [0, 0, 0],
    [205, 0, 0],
    [0, 205, 0],
    [205, 205, 0],
    [0, 0, 238],
    [205, 0, 205],
    [0, 205, 205],
    [229, 229, 229],
    [127, 127, 127],
    [255, 0, 0],
    [0, 255, 0],
    [255, 255, 0],
    [92, 92, 255],
    [255, 0, 255],
    [0, 255, 255],
    [255, 255, 255],
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn srgb_survives_the_round_trip() {
        for r in (0..=255).step_by(5) {
            for g in (0..=255).step_by(3) {
                for b in (0..=255).step_by(5) {
                    assert_eq!(to_srgb(from_srgb(r, g, b)), [r, g, b]);
                }
            }
        }
    }

    #[test]
    fn mapping_into_gamut_keeps_lightness_and_hue() {
        for h in (0..360).step_by(7) {
            for l in 1..20 {
                let color = Oklch::new(f64::from(l) / 20.0, 0.5, f64::from(h));
                let mapped = into_gamut(color);
                assert_eq!((mapped.l, mapped.h), (color.l, color.h));
                assert!(mapped.c < color.c);
                // One step more chroma no longer fits.
                assert_ne!(
                    into_gamut(Oklch {
                        c: mapped.c + 1,
                        ..color
                    })
                    .c,
                    mapped.c + 1
                );
            }
        }
    }
}
