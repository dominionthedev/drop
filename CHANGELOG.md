# Changelog

All notable changes to this project are documented here, in
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) format.
Versioning follows [Semantic Versioning](https://semver.org/) once the
first tagged release ships.

## [Unreleased]

### Added
- Initial specification (`SPEC.md`): the Screen / Surface / Grid / Cell /
  Layout / Cursor model, its boundary with `leak`, and requirements R1–R19
  covering cell representation (including wide-character handling),
  composition, layering, layout, projection, rendering, incremental
  rendering, cursor, resize, and mouse position resolution.
- `Cell`, `CellsForString` and `StringWidth`: grapheme-cluster cells, with
  wide characters laid out as a primary cell plus a continuation (R5).
- `Surface`: a rectangular cell grid whose writes enforce the
  clear-before-overwrite invariant for wide cells (R5).
- `Screen`: named layers with position, z order and visibility, composed
  by `Resolve` with clipping at the edges, plus `Resize` (R6, R7, R8, R14).
- `Diff`: the cell-level difference between two surfaces, with a full
  redraw when their sizes differ (R12).
- Style specified in `SPEC.md` (R5, R8, R10, R12, R15): OKLCH colors and
  palette tokens, unpainted cells, layer opacity and tint, resolution at
  projection.
- `Color` (unset, a fixed-point OKLCH literal, or a palette token),
  `Style`, `Attr`, `UnderlineKind`, `Palette`, and the unpainted cell
  (R5). Cell equality now covers styling, so `Diff` sees a style-only
  change. Composition with opacity and tint, projection, and gamut
  mapping are not implemented yet in Go.
- A Rust version, in `rust/` (package `drop-rs`, library `drop`). Besides
  the above it has composition with opacity and tint (R8), projection to
  truecolor, 256 and 16 colors with gamut mapping (R10), and the renderer
  (R11).
- `testdata/`: the cases both versions have to pass.
- `SPEC.md`: drop models a terminal's screen from either side, a layer may
  hold a drawing or a picture, and how exactly colors blend (R8).

### Fixed
- `StringWidth` disagreed with `CellsForString` on clusters Unicode
  makes wider than two columns (U+2E3A, U+2E3B).
- `Surface.WriteString` at a negative column wrote nothing at all; it now
  clips at the left edge as it does at the right.

[Unreleased]: https://github.com/dominionthedev/drop/commits/main
