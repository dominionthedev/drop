# drop

[![CI](https://github.com/dominionthedev/drop/actions/workflows/ci.yml/badge.svg)](https://github.com/dominionthedev/drop/actions/workflows/ci.yml)

**drop** is a terminal screen toolkit for Go and [Rust](./rust) — abstractions for
constructing, composing, manipulating, and rendering a virtual screen onto
a terminal.

drop does not talk to the terminal directly. That's [`leak`](https://github.com/dominionthedev/leak)'s job — raw mode, escape sequences, event parsing, I/O. drop models what gets *presented*: a Screen made of Surfaces, Grids, and Cells, composed and projected onto whatever `leak.Terminal` actually supports.

```text
             Application
                  │
                  ▼
                 drop
                  │
               Screen
                  │
        composition / rendering
                  │
                  ▼
             leak.Terminal
                  │
                  ▼
          Terminal emulator
```

## What drop is not

- Not a terminal protocol / escape-sequence library (that's `leak`)
- Not a widget library — no opinion on what a Button or Table is
- Not a TUI framework — it doesn't own your event loop or app lifecycle
- Not a styling library — Style is a per-cell attribute, not the point

See [SPEC.md](./SPEC.md) for the full requirements (R1–R19): Cell
representation and wide-character handling, surface composition and
layering, layout, screen-to-terminal projection, incremental rendering,
cursor, resize, and mouse position resolution.

## Status

**Early implementation.** SPEC.md is the design surface. The core model is
implemented and tested: `Cell` with grapheme-cluster segmentation, `Surface`
with the wide-cell write invariant, `Screen` layer composition and resize,
and `Diff`, plus the Style data model: OKLCH colors, palette tokens,
attributes, and unpainted cells. Not implemented in Go yet: composition with
transparency and tint, projection and rendering to a terminal (including
color conversion), cursor, mouse position resolution, and layout.

The [Rust version](./rust) is further along: it also has composition with
opacity and tint, projection, and the renderer. Both run the same
[test cases](./testdata) for what they share.

Track progress in [CHANGELOG.md](./CHANGELOG.md).

## Contributing

See [CONTRIBUTING.md](./CONTRIBUTING.md) — right now that mostly means
raising issues against SPEC.md, not sending code.

## License

MIT - See [LICENSE](./LICENSE)
