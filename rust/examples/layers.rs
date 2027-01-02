//! Slides a dialog over some text, with the backdrop dimmed.

use std::{io, thread, time::Duration};

use drop::*;

const PANEL: Token = Token(0);
const TEXT: Token = Token(1);

fn main() -> io::Result<()> {
    let palette = Palette::from_iter([
        (PANEL, Oklch::new(0.35, 0.08, 265.0)),
        (TEXT, Oklch::new(0.95, 0.02, 265.0)),
    ]);
    // A real program would ask the terminal for these.
    let defaults = Defaults {
        fg: Some(Oklch::from_srgb(220, 220, 220)),
        bg: Some(Oklch::from_srgb(20, 20, 20)),
    };
    let capabilities = Capabilities::new(ColorDepth::TrueColor);

    let mut text = Surface::new(40, 10);
    for row in 0..10 {
        let color = Oklch::new(0.8, 0.12, f64::from(row) * 36.0);
        let style = Style {
            fg: color.into(),
            ..Style::default()
        };
        text.write(row, 0, "Some text, 文字 and 👩‍🚀 emoji to cover up", style);
    }

    let mut shade = Surface::new(40, 10);
    let black = Oklch::new(0.0, 0.0, 0.0).into();
    shade.clear(Style {
        fg: black,
        bg: black,
        ..Style::default()
    });

    let mut dialog = Surface::new(16, 3);
    dialog.clear(Style {
        bg: PANEL.into(),
        ..Style::default()
    });
    let bold = Style {
        fg: TEXT.into(),
        bg: PANEL.into(),
        attrs: Attrs::BOLD,
        ..Style::default()
    };
    dialog.write(1, 2, "你好, layers", bold);

    let mut screen = Screen::new(40, 10);
    screen.add_layer("text", Layer::new(text));
    screen.add_layer("shade", Layer::new(shade).z(1).mode(Mode::Tint));
    screen.add_layer("dialog", Layer::new(dialog).z(2));

    let mut out = io::stdout();
    let mut renderer = Renderer::new();
    for step in 0..=20 {
        let done = f64::from(step) / 20.0;
        screen.layer_mut("shade").unwrap().set_opacity(done * 0.6);
        let dialog = screen.layer_mut("dialog").unwrap();
        dialog.set_opacity(done);
        (dialog.row, dialog.col) = (3, step - 8);

        let composed = screen.resolve(&palette, &defaults);
        renderer.draw(
            &mut out,
            Projection::new(&composed, &palette, &capabilities),
        )?;
        thread::sleep(Duration::from_millis(30));
    }
    // Below the screen, where the shell can go on.
    println!("{}", leak::ansi::cursor_position(10, 1));
    Ok(())
}
