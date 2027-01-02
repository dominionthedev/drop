//! Draws random screens on a small terminal emulator and checks that
//! updating it always ends in the same picture as drawing it from scratch.

use std::io::{self, Write};

use drop::*;

#[derive(Clone, Debug, PartialEq)]
struct Spot {
    text: String,
    sgr: Vec<String>,
}

/// Understands just what the renderer sends, and panics on anything else.
struct Terminal {
    width: usize,
    grid: Vec<Vec<Spot>>,
    row: usize,
    col: usize,
    sgr: Vec<String>,
    autowrap: bool,
    writes: usize,
    fail: bool,
}

impl Terminal {
    fn new(width: usize, height: usize) -> Self {
        // Whatever was there before.
        let junk = Spot {
            text: "#".into(),
            sgr: vec!["1".into()],
        };
        Self {
            width,
            grid: vec![vec![junk; width]; height],
            row: 0,
            col: 0,
            sgr: vec!["7".into()],
            autowrap: true,
            writes: 0,
            fail: false,
        }
    }

    fn control(&mut self, params: &str, end: char) {
        match (params, end) {
            ("?2026", 'h' | 'l') => {}
            ("?7", _) => self.autowrap = end == 'h',
            ("2", 'J') => {
                assert!(self.sgr.is_empty(), "erased with attributes set");
                self.grid.iter_mut().flatten().for_each(|s| *s = blank());
            }
            (at, 'H') => {
                let (row, col) = at.split_once(';').unwrap();
                self.row = row.parse::<usize>().unwrap() - 1;
                self.col = col.parse::<usize>().unwrap() - 1;
            }
            ("0", 'm') => self.sgr.clear(),
            (sgr, 'm') => {
                // What it sets, so that a new color replaces the old one.
                let kind = |s: &str| match s.split([';', ':']).next().unwrap().parse().unwrap() {
                    30..=38 | 90..=97 => 38,
                    40..=48 | 100..=107 => 48,
                    n => n,
                };
                self.sgr.retain(|s| kind(s) != kind(sgr));
                self.sgr.push(sgr.into());
                self.sgr.sort();
            }
            other => panic!("unexpected sequence {other:?}"),
        }
    }

    fn print(&mut self, text: &str, width: usize) {
        assert!(!self.autowrap);
        // Like a real terminal, half a wide character can't stay.
        for col in self.col..self.col + width {
            if self.grid[self.row][col].text.is_empty() {
                self.grid[self.row][col - 1].text = " ".into();
            }
            if self.grid[self.row]
                .get(col + 1)
                .is_some_and(|s| s.text.is_empty())
            {
                self.grid[self.row][col + 1].text = " ".into();
            }
        }
        for i in 0..width {
            let text = if i == 0 { text.into() } else { String::new() };
            self.grid[self.row][self.col + i] = Spot {
                text,
                sgr: self.sgr.clone(),
            };
        }
        self.col = (self.col + width).min(self.width - 1);
    }
}

fn blank() -> Spot {
    Spot {
        text: " ".into(),
        sgr: vec![],
    }
}

impl Write for Terminal {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let mut rest = std::str::from_utf8(bytes).unwrap();
        self.writes += 1;
        if self.fail {
            rest = ""; // Nothing got through.
        }
        while !rest.is_empty() {
            if let Some(sequence) = rest.strip_prefix("\x1b[") {
                let end = sequence.find(|c: char| c.is_ascii_alphabetic()).unwrap();
                self.control(&sequence[..end], sequence[end..].chars().next().unwrap());
                rest = &sequence[end + 1..];
            } else {
                let run = &rest[..rest.find('\x1b').unwrap_or(rest.len())];
                for cell in cells(run, Style::default()).filter(|c| c.width() > 0) {
                    self.print(cell.text(), cell.width().into());
                }
                rest = &rest[run.len()..];
            }
        }
        if self.fail {
            Err(io::Error::other("gone"))
        } else {
            Ok(bytes.len())
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// A small xorshift generator, so failures repeat.
struct Random(u64);

impl Random {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }

    fn pick<T: Copy>(&mut self, from: &[T]) -> T {
        from[self.below(from.len() as u64) as usize]
    }

    fn color(&mut self) -> Color {
        match self.below(4) {
            0 => Token(self.below(3) as u16).into(),
            1 => Oklch::from_srgb(self.below(256) as u8, 90, 200).into(),
            _ => Color::Unset,
        }
    }

    fn style(&mut self) -> Style {
        let attrs = [
            Attrs::NONE,
            Attrs::BOLD,
            Attrs::DIM,
            Attrs::ITALIC,
            Attrs::REVERSE,
        ];
        Style {
            fg: self.color(),
            bg: self.color(),
            underline_color: self.color(),
            attrs: self.pick(&attrs) | self.pick(&attrs),
            underline: self.pick(&[Underline::None, Underline::Single, Underline::Curly]),
            ..Style::default()
        }
    }

    fn scribble(&mut self, surface: &mut Surface) {
        for _ in 0..self.below(5) {
            let text = self.pick(&[
                "a",
                "字",
                "hello",
                "a字b宇",
                "👨‍👩‍👧",
                "e\u{301}",
                "  ",
                "\u{1b}[2J",
            ]);
            let (row, col) = (self.below(6) as i32 - 1, self.below(14) as i32 - 2);
            let style = self.style();
            surface.write(row, col, text, style);
        }
    }
}

#[test]
fn updating_matches_drawing_from_scratch() {
    let mut random = Random(0x9e3779b97f4a7c15);
    let palette: Palette = [
        (Token(0), Oklch::new(0.6, 0.2, 30.0)),
        (Token(1), Oklch::new(0.3, 0.1, 200.0)),
    ]
    .into_iter()
    .collect();
    for _ in 0..300 {
        let size = (1 + random.below(10) as u16, 1 + random.below(4) as u16);
        let capabilities = Capabilities {
            colors: random.pick(&[
                ColorDepth::Mono,
                ColorDepth::Ansi16(None),
                ColorDepth::Indexed256,
                ColorDepth::TrueColor,
            ]),
            styled_underlines: random.below(2) == 0,
            underline_color: random.below(2) == 0,
        };
        let mut terminal = Terminal::new(size.0.into(), size.1.into());
        let mut renderer = Renderer::new();
        let mut screen = Screen::new(size.0, size.1);
        screen.add_layer("under", Layer::new(Surface::new(10, 4)));
        screen.add_layer("over", Layer::new(Surface::unpainted(10, 4)).z(1));
        for _ in 0..20 {
            let name = random.pick(&["under", "over"]);
            let layer = screen.layer_mut(name).unwrap();
            random.scribble(&mut layer.surface);
            layer.col = random.below(5) as i32 - 2;
            layer.mode = random.pick(&[Mode::Cover, Mode::Tint]);
            layer.set_opacity(random.pick(&[1.0, 0.5, 0.0]));

            let composed = screen.resolve(&palette, &Defaults::default());
            let next = Projection::new(&composed, &palette, &capabilities);
            terminal.fail = random.below(10) == 0;
            let result = renderer.draw(&mut terminal, next.clone());
            if result.is_err() {
                // As if something else had been going on.
                terminal.fail = false;
                terminal.sgr = vec!["1".into()];
                terminal.grid[0][0].text = "#".into();
                renderer.draw(&mut terminal, next.clone()).unwrap();
            }
            terminal.fail = false;
            assert!(terminal.sgr.is_empty() && terminal.autowrap);

            let mut fresh = Terminal::new(size.0.into(), size.1.into());
            Renderer::new().draw(&mut fresh, next.clone()).unwrap();
            assert_eq!(fresh.writes, 1);
            assert_eq!(terminal.grid, fresh.grid);
            // And that picture has the text it should.
            let shown = fresh.grid.iter().flatten().map(|s| s.text.as_str());
            assert!(shown.eq(next.rows().flatten().map(TermCell::text)));
        }
    }
}

fn plain(text: &str, width: u16) -> Projection {
    let mut surface = Surface::new(width, 1);
    surface.write(0, 0, text, Style::default());
    Projection::new(
        &surface,
        &Palette::new(),
        &Capabilities::new(ColorDepth::Mono),
    )
}

#[test]
fn starts_over_when_it_must() {
    let erases = |renderer: &mut Renderer, next| {
        let mut out = vec![];
        renderer.draw(&mut out, next).unwrap();
        String::from_utf8(out).unwrap().contains("\x1b[2J")
    };
    let mut renderer = Renderer::new();
    assert!(erases(&mut renderer, plain("ab", 2)));
    assert!(!erases(&mut renderer, plain("ac", 2)));
    assert!(erases(&mut renderer, plain("ac", 3)), "the size changed");
    renderer.invalidate();
    assert!(erases(&mut renderer, plain("ac", 3)), "it was told to");
}

#[test]
fn a_palette_change_redraws_only_what_uses_it() {
    let mut surface = Surface::new(3, 1);
    surface.write(0, 0, "abc", Style::default());
    surface.write(
        0,
        1,
        "b",
        Style {
            fg: Token(0).into(),
            ..Style::default()
        },
    );
    let capabilities = Capabilities::new(ColorDepth::TrueColor);
    let shown = |r| {
        let palette = Palette::from_iter([(Token(0), Oklch::from_srgb(r, 0, 0))]);
        Projection::new(&surface, &palette, &capabilities)
    };
    let mut renderer = Renderer::new();
    renderer.set_synchronized(false);
    renderer.draw(&mut io::sink(), shown(255)).unwrap();
    let mut out = vec![];
    renderer.draw(&mut out, shown(200)).unwrap();
    let expected = "\x1b[?7l\x1b[1;2H\x1b[38;2;200;0;0mb\x1b[0m\x1b[?7h";
    assert_eq!(String::from_utf8(out).unwrap(), expected);
}

#[test]
fn empty_screens_are_fine() {
    for size in [(0, 0), (0, 3), (3, 0)] {
        let mut screen = Screen::new(size.0, size.1);
        screen.add_layer("a", Layer::new(Surface::new(size.1, size.0)));
        let out = screen.resolve(&Palette::new(), &Defaults::default());
        let next = Projection::new(&out, &Palette::new(), &Capabilities::new(ColorDepth::Mono));
        Renderer::new().draw(&mut io::sink(), next).unwrap();
    }
}
