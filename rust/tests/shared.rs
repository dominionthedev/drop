//! Runs the cases in ../testdata, some of which the Go version runs too.
//! Their format is documented in ../testdata/README.md.

use std::collections::HashMap;

use drop::*;
use serde::Deserialize;

fn load<T: serde::de::DeserializeOwned>(file: &str) -> Vec<T> {
    let path = format!("{}/../testdata/{file}", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

type Described = Vec<Option<String>>;

fn describe<'a>(cells: impl IntoIterator<Item = &'a Cell>) -> Described {
    let text = |c: &Cell| (!c.is_continuation()).then(|| c.text().to_owned());
    cells.into_iter().map(text).collect()
}

#[test]
fn cells_and_widths() {
    #[derive(Deserialize)]
    struct Case {
        text: String,
        cells: Described,
    }
    for case in load::<Case>("cells.json") {
        let got: Vec<_> = cells(&case.text, Style::default()).collect();
        assert_eq!(describe(&got), case.cells, "{:?}", case.text);
        assert_eq!(text_width(&case.text), case.cells.len(), "{:?}", case.text);
    }
}

#[test]
fn layers() {
    #[derive(Deserialize)]
    struct Case {
        name: String,
        size: (u16, u16),
        layers: Vec<LayerCase>,
        rows: Vec<Described>,
    }
    #[derive(Deserialize)]
    struct LayerCase {
        size: (u16, u16),
        #[serde(default)]
        z: i32,
        at: (i32, i32),
        write: Vec<(i32, i32, String)>,
    }
    for case in load::<Case>("layers.json") {
        let mut screen = Screen::new(case.size.0, case.size.1);
        for (i, l) in case.layers.iter().enumerate() {
            let mut surface = Surface::new(l.size.0, l.size.1);
            for (row, col, text) in &l.write {
                surface.write(*row, *col, text, Style::default());
            }
            screen.add_layer(i.to_string(), Layer::new(surface).at(l.at.0, l.at.1).z(l.z));
        }
        let out = screen.resolve(&Palette::new(), &Defaults::default());
        let rows: Vec<_> = out.rows().map(describe).collect();
        assert_eq!(rows, case.rows, "{}", case.name);
    }
}

/// OKLCH in the integers it's stored as.
fn oklch([l, c, h, a]: [f64; 4]) -> Oklch {
    Oklch::new(l / 65535.0, c / 131070.0, h * 360.0 / 65536.0).with_alpha(a / 255.0)
}

#[derive(Clone, Copy, Default, Deserialize)]
#[serde(untagged)]
enum ColorCase {
    #[default]
    Unset,
    Token(u16),
    Literal([f64; 4]),
}

impl ColorCase {
    fn color(self) -> Color {
        match self {
            Self::Unset => Color::Unset,
            Self::Token(t) => Token(t).into(),
            Self::Literal(c) => oklch(c).into(),
        }
    }
}

#[test]
fn blending() {
    #[derive(Deserialize)]
    struct Case {
        name: String,
        #[serde(default)]
        palette: HashMap<u16, [f64; 4]>,
        #[serde(default)]
        defaults: HashMap<String, [f64; 4]>,
        layers: Vec<CellCase>,
        cell: CellCase,
    }
    #[derive(Deserialize)]
    struct CellCase {
        text: String,
        #[serde(default)]
        fg: ColorCase,
        #[serde(default)]
        bg: ColorCase,
        mode: Option<String>,
        opacity: Option<f64>,
    }
    for case in load::<Case>("blend.json") {
        let mut screen = Screen::new(1, 1);
        for (i, l) in case.layers.iter().enumerate() {
            let mut surface = Surface::unpainted(1, 1);
            let style = Style {
                fg: l.fg.color(),
                bg: l.bg.color(),
                ..Style::default()
            };
            surface.write(0, 0, &l.text, style);
            let mode = if l.mode.is_some() {
                Mode::Tint
            } else {
                Mode::Cover
            };
            let opacity = l.opacity.unwrap_or(255.0) / 255.0;
            screen.add_layer(
                i.to_string(),
                Layer::new(surface).mode(mode).opacity(opacity),
            );
        }
        let palette = case
            .palette
            .iter()
            .map(|(&t, &c)| (Token(t), oklch(c)))
            .collect();
        let default = |name| case.defaults.get(name).copied().map(oklch);
        let defaults = Defaults {
            fg: default("fg"),
            bg: default("bg"),
        };
        let out = screen.resolve(&palette, &defaults);
        let cell = out.get(0, 0).unwrap();
        assert_eq!(cell.text(), case.cell.text, "{}", case.name);
        assert_eq!(cell.style().fg, case.cell.fg.color(), "fg: {}", case.name);
        assert_eq!(cell.style().bg, case.cell.bg.color(), "bg: {}", case.name);
    }
}

#[test]
fn colors() {
    #[derive(Deserialize)]
    struct Case {
        name: String,
        oklch: [f64; 3],
        rgb: (u8, u8, u8),
        #[serde(rename = "256")]
        indexed: u8,
        #[serde(rename = "16")]
        ansi: u8,
    }
    for case in load::<Case>("color.json") {
        let [l, c, h] = case.oklch;
        let mut surface = Surface::new(1, 1);
        surface.clear(Style {
            bg: oklch([l, c, h, 255.0]).into(),
            ..Style::default()
        });
        let shown = |colors| {
            let shown = Projection::new(&surface, &Palette::new(), &Capabilities::new(colors));
            shown.rows().next().unwrap()[0].style().bg
        };
        let (r, g, b) = case.rgb;
        assert_eq!(
            shown(ColorDepth::TrueColor),
            TermColor::Rgb(r, g, b),
            "{}",
            case.name
        );
        assert_eq!(
            shown(ColorDepth::Indexed256),
            TermColor::Indexed(case.indexed),
            "{}",
            case.name
        );
        assert_eq!(
            shown(ColorDepth::Ansi16(None)),
            TermColor::Ansi(case.ansi),
            "{}",
            case.name
        );
        assert_eq!(shown(ColorDepth::Mono), TermColor::Default, "{}", case.name);
    }
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct StyleCase {
    fg: Option<(u8, u8, u8)>,
    bg: Option<(u8, u8, u8)>,
    underline_color: Option<(u8, u8, u8)>,
    attrs: Vec<String>,
    underline: String,
}

impl StyleCase {
    fn style(&self) -> Style {
        let color = |c: Option<(u8, u8, u8)>| {
            c.map_or(Color::Unset, |(r, g, b)| Oklch::from_srgb(r, g, b).into())
        };
        let attr = |name: &String| match name.as_str() {
            "bold" => Attrs::BOLD,
            "dim" => Attrs::DIM,
            "italic" => Attrs::ITALIC,
            "strikethrough" => Attrs::STRIKETHROUGH,
            "reverse" => Attrs::REVERSE,
            _ => panic!("{name}"),
        };
        Style {
            fg: color(self.fg),
            bg: color(self.bg),
            underline_color: color(self.underline_color),
            attrs: self.attrs.iter().map(attr).fold(Attrs::NONE, |a, b| a | b),
            underline: match self.underline.as_str() {
                "" => Underline::None,
                "single" => Underline::Single,
                "double" => Underline::Double,
                "curly" => Underline::Curly,
                "dotted" => Underline::Dotted,
                "dashed" => Underline::Dashed,
                name => panic!("{name}"),
            },
            ..Style::default()
        }
    }
}

#[test]
fn rendering() {
    #[derive(Deserialize)]
    struct Case {
        name: String,
        #[serde(default)]
        plain: bool,
        size: (u16, u16),
        draws: Vec<Draw>,
    }
    #[derive(Deserialize)]
    struct Draw {
        write: Vec<Write>,
        out: String,
    }
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Write {
        Plain(i32, i32, String),
        Styled(i32, i32, String, StyleCase),
    }
    for case in load::<Case>("render.json") {
        let capabilities = Capabilities {
            colors: ColorDepth::TrueColor,
            styled_underlines: !case.plain,
            underline_color: !case.plain,
        };
        let mut renderer = Renderer::new();
        for (i, draw) in case.draws.iter().enumerate() {
            let mut surface = Surface::new(case.size.0, case.size.1);
            for write in &draw.write {
                match write {
                    Write::Plain(row, col, text) => {
                        surface.write(*row, *col, text, Style::default());
                    }
                    Write::Styled(row, col, text, style) => {
                        surface.write(*row, *col, text, style.style());
                    }
                }
            }
            let mut out = vec![];
            let next = Projection::new(&surface, &Palette::new(), &capabilities);
            renderer.draw(&mut out, next).unwrap();
            assert_eq!(
                String::from_utf8(out).unwrap(),
                draw.out,
                "{}, draw {i}",
                case.name
            );
        }
    }
}
