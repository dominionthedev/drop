# drop

**drop** builds a terminal's screen from layers of cells and draws only what
changed.

The package is `drop-rs` and the library is `drop`:

```bash
cargo add drop-rs
```

```rust
use drop::*;

fn main() -> std::io::Result<()> {
    const ACCENT: Token = Token(0);
    let palette = Palette::from_iter([(ACCENT, Oklch::new(0.75, 0.15, 230.0))]);

    let mut main = Surface::new(40, 5);
    main.write(1, 2, "Hello, 世界", Style { fg: ACCENT.into(), ..Style::default() });

    // A label only covers what is written on it.
    let mut label = Surface::unpainted(40, 5);
    label.write(3, 2, "a layer above", Style { attrs: Attrs::BOLD, ..Style::default() });

    let mut screen = Screen::new(40, 5);
    screen.add_layer("main", Layer::new(main));
    screen.add_layer("label", Layer::new(label).z(1));

    let composed = screen.resolve(&palette, &Defaults::default());
    let capabilities = Capabilities::new(ColorDepth::TrueColor);
    let mut renderer = Renderer::new();
    renderer.draw(&mut std::io::stdout(), Projection::new(&composed, &palette, &capabilities))
}
```

- **Text** is measured in columns, so wide characters and emoji stay whole.
- **Layers** have a place, depth, opacity and holes. A tint layer recolors
  what is below and keeps its text.
- **Colors** are OKLCH, or tokens looked up in a palette. Each becomes the
  nearest one the terminal has.
- **Drawing** sends each update in one write, and never sends a control
  character that was in the text.

drop has no widgets, event loop or input. [leak](https://github.com/dominionthedev/leak)
handles the terminal itself, and drop draws on it or on anything else that
can be written to.

There is also a [Go version](https://github.com/dominionthedev/drop) in the
same repository, which doesn't have opacity, tint, projection or rendering
yet. What both have runs the same test cases.

## License

MIT
