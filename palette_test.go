package drop

import "testing"

func TestPaletteResolvesTokenToLiteral(t *testing.T) {
	p := NewPalette()
	red := OKLCH(0.6, 0.2, 25)
	if !p.Set(1, red) {
		t.Fatal("Set rejected a literal")
	}
	got, ok := p.Resolve(TokenColor(1))
	if !ok || got != red {
		t.Fatalf("Resolve = (%#v, %v), want (%#v, true)", got, ok, red)
	}
}

// An entry must resolve to a literal. If a token could point at another
// token, resolution could loop; if it could point at "unset", a token
// would silently mean "terminal default" depending on the palette.
func TestSetRejectsNonLiterals(t *testing.T) {
	p := NewPalette()
	for name, c := range map[string]Color{
		"token": TokenColor(2),
		"unset": {},
	} {
		if p.Set(1, c) {
			t.Errorf("Set accepted a %s color", name)
		}
	}
	if _, ok := p.Resolve(TokenColor(1)); ok {
		t.Error("a rejected Set still created an entry")
	}
}

func TestResolvePassesNonTokensThrough(t *testing.T) {
	p := NewPalette()
	lit := OKLCH(0.5, 0.1, 100)
	for name, c := range map[string]Color{"literal": lit, "unset": {}} {
		got, ok := p.Resolve(c)
		if !ok || got != c {
			t.Errorf("%s: Resolve = (%#v, %v), want it unchanged", name, got, ok)
		}
	}
}

func TestResolveUnknownTokenIsNotReturnedAsAToken(t *testing.T) {
	p := NewPalette()
	got, ok := p.Resolve(TokenColor(9))
	if ok {
		t.Fatal("unknown token reported as resolved")
	}
	if got.Kind() == ColorToken {
		t.Fatal("Resolve returned a token; its result must never be one")
	}
}

func TestResolveNeverReturnsAToken(t *testing.T) {
	p := NewPalette()
	p.Set(1, OKLCH(0.5, 0.1, 10))
	p.Set(2, TokenColor(1)) // rejected
	for _, c := range []Color{TokenColor(1), TokenColor(2), TokenColor(3), {}, OKLCH(0.2, 0.1, 5)} {
		got, _ := p.Resolve(c)
		if got.Kind() == ColorToken {
			t.Errorf("Resolve(%#v) returned a token", c)
		}
	}
}

func TestZeroAndNilPaletteAreUsable(t *testing.T) {
	var zero Palette
	if !zero.Set(1, OKLCH(0.5, 0.1, 10)) {
		t.Fatal("zero Palette rejected a literal")
	}
	if _, ok := zero.Resolve(TokenColor(1)); !ok {
		t.Fatal("zero Palette lost its entry")
	}

	var nilPalette *Palette
	if _, ok := nilPalette.Resolve(TokenColor(1)); ok {
		t.Fatal("nil Palette resolved a token")
	}
	lit := OKLCH(0.5, 0.1, 10)
	if got, ok := nilPalette.Resolve(lit); !ok || got != lit {
		t.Fatal("nil Palette should still pass literals through")
	}
}

// The reason tokens exist: swapping the palette changes what every cell
// looks like while the cells themselves stay exactly as they were.
func TestSwappingPaletteRestylesWithoutTouchingCells(t *testing.T) {
	const accent Token = 1
	s := NewSurface(3, 1)
	s.WriteString(0, 0, "abc", Style{Fg: TokenColor(accent)})

	before := make([]Cell, 3)
	for i := range before {
		before[i] = s.At(0, i)
	}

	dark, light := NewPalette(), NewPalette()
	dark.Set(accent, OKLCH(0.8, 0.12, 200))
	light.Set(accent, OKLCH(0.4, 0.12, 200))

	fromDark, _ := dark.Resolve(s.At(0, 0).Style.Fg)
	fromLight, _ := light.Resolve(s.At(0, 0).Style.Fg)
	if fromDark == fromLight {
		t.Fatal("two different palettes resolved the same token identically")
	}
	for i := range before {
		if s.At(0, i) != before[i] {
			t.Fatalf("cell %d changed while only the palette was swapped", i)
		}
	}
}
