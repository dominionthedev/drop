package drop

// Palette maps tokens to literal colors (SPEC.md R5).
//
// A Palette is an input to composition and projection, never state held
// by a Surface or Screen. Cells hold the token rather than the color it
// resolves to, so replacing the palette restyles everything that
// references it without touching a cell.
//
// The zero Palette is empty and ready to use.
type Palette struct {
	entries map[Token]Color
}

// NewPalette returns an empty Palette.
func NewPalette() *Palette {
	return &Palette{entries: make(map[Token]Color)}
}

// Set binds t to c and reports whether it did. Only literal colors are
// accepted: an entry must resolve to a literal, never to another token or
// to unset, so resolution cannot loop and always terminates in a value.
func (p *Palette) Set(t Token, c Color) bool {
	if c.Kind() != ColorLiteral {
		return false
	}
	if p.entries == nil {
		p.entries = make(map[Token]Color)
	}
	p.entries[t] = c
	return true
}

// Resolve returns c with a token replaced by the literal it names.
// Literals and unset colors pass through unchanged. ok is false only for
// a token with no entry, in which case the returned Color is the zero
// (unset) Color rather than the unresolved token, so the result of
// Resolve is never a token.
//
// What an unresolved token should render as is the caller's decision, so
// this reports it rather than picking a fallback.
func (p *Palette) Resolve(c Color) (resolved Color, ok bool) {
	t, isToken := c.Token()
	if !isToken {
		return c, true
	}
	if p == nil {
		return Color{}, false
	}
	lit, found := p.entries[t]
	if !found {
		return Color{}, false
	}
	return lit, true
}
