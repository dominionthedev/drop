# Shared test cases

drop exists in Go and in Rust. The two may differ in API, but never in
cells, widths or bytes, so both run these files. A change in behavior starts
here.

Go doesn't compose colors, project or render yet, so for now only Rust runs
`blend.json`, `color.json` and `render.json`.

Cells are written as their text, with `null` for the second column of a wide
one and `""` for an unpainted one.

- **cells.json**: `text` splits into `cells`.
- **layers.json**: a screen of `size` (width, height) with `layers` resolves
  to `rows`. A layer has a `size`, a `z` (0 if left out), a place `at` (row,
  column), and the texts to `write` (row, column, text).
- **blend.json**: `layers`, lowest first, each one cell in the top left of a
  one-cell screen, resolve to `cell`. A color is a palette token (a number)
  or `[lightness, chroma, hue, alpha]` as the integers they are stored as.
  `defaults` are the terminal's own colors, `opacity` is 0 to 255.
- **color.json**: `oklch`, again as integers, is shown as `rgb`, as entry
  `256` of the 256-color palette, and as entry `16` of xterm's sixteen.
- **render.json**: surfaces of `size` are drawn one after another, each made
  by writing its texts on a blank one, and `out` is what each draw sends. A
  text is row, column, text, and optionally a style: `fg`, `bg` and
  `underline_color` as sRGB, `attrs`, and `underline`. The terminal has true
  color and every underline unless `plain` is set, which takes the underlines
  away.
