package drop

import (
	"math"
	"testing"
)

// Color and Cell must stay usable as map keys: Diff compares cells with
// ==, which only works while every field is comparable. If a pointer,
// slice, map or func ever sneaks into Color, this stops compiling.
var _ = map[Color]struct{}{}

func TestZeroColorIsUnset(t *testing.T) {
	var c Color
	if c.Kind() != ColorUnset {
		t.Fatalf("zero Color kind = %v, want ColorUnset", c.Kind())
	}
}

func TestLiteralBlackIsNotUnset(t *testing.T) {
	// Black is all-zero components, the easiest thing to confuse with
	// "no color". The kind field is what tells them apart.
	black := OKLCH(0, 0, 0)
	if black == (Color{}) {
		t.Fatal("literal black compares equal to the unset color")
	}
	if black.Kind() != ColorLiteral {
		t.Fatalf("kind = %v, want ColorLiteral", black.Kind())
	}
}

func TestOKLCHStoredValuesRoundTrip(t *testing.T) {
	// Reading a literal back and constructing from what was read must give
	// the identical Color: quantization is stable, not drifting by a step
	// each time a color is rebuilt (as blending will do constantly).
	for _, l := range []float64{0, 0.1, 0.5, 0.733, 1} {
		for _, c := range []float64{0, 0.02, 0.137, 0.4, 0.5} {
			for _, h := range []float64{0, 1, 90.5, 180, 271.3, 359.9} {
				for _, a := range []float64{0, 0.3, 1} {
					first := OKLCHA(l, c, h, a)
					rl, rc, rh, ra, ok := first.OKLCH()
					if !ok {
						t.Fatalf("OKLCH() ok=false for a literal")
					}
					second := OKLCHA(rl, rc, rh, ra)
					if first != second {
						t.Fatalf("round trip drifted for (%v,%v,%v,%v): %#v != %#v", l, c, h, a, first, second)
					}
				}
			}
		}
	}
}

func TestOKLCHStaysWithinHalfAStep(t *testing.T) {
	l, c, h, a := 0.6180339, 0.1234567, 123.456, 0.4242
	rl, rc, rh, ra, _ := OKLCHA(l, c, h, a).OKLCH()
	checks := []struct {
		name      string
		got, want float64
		tol       float64
	}{
		{"lightness", rl, l, 1e-5},
		{"chroma", rc, c, 1e-5},
		{"hue", rh, h, 0.003},
		{"alpha", ra, a, 0.002},
	}
	for _, ck := range checks {
		if math.Abs(ck.got-ck.want) > ck.tol {
			t.Errorf("%s = %v, want %v ± %v", ck.name, ck.got, ck.want, ck.tol)
		}
	}
}

func TestOKLCHClampsOutOfRange(t *testing.T) {
	l, c, _, a, _ := OKLCHA(-3, -1, 10, -2).OKLCH()
	if l != 0 || c != 0 || a != 0 {
		t.Fatalf("low clamp got l=%v c=%v a=%v, want all 0", l, c, a)
	}
	l, c, _, a, _ = OKLCHA(7, 9, 10, 5).OKLCH()
	if l != 1 || c != maxChroma || a != 1 {
		t.Fatalf("high clamp got l=%v c=%v a=%v, want 1, %v, 1", l, c, a, maxChroma)
	}
}

func TestHueWraps(t *testing.T) {
	cases := []struct{ a, b float64 }{
		{360, 0},
		{720, 0},
		{-90, 270},
		{450, 90},
		{-360, 0},
	}
	for _, tc := range cases {
		if OKLCH(0.5, 0.2, tc.a) != OKLCH(0.5, 0.2, tc.b) {
			t.Errorf("hue %v should equal hue %v", tc.a, tc.b)
		}
	}
	if OKLCH(0.5, 0.2, 10) == OKLCH(0.5, 0.2, 200) {
		t.Error("different hues with chroma compared equal")
	}
}

// A gray has no hue. Two grays that differ only in the hue the caller
// happened to pass render identically, so they must compare equal,
// otherwise Diff would repaint cells that haven't visibly changed.
func TestHueIgnoredWhenAchromatic(t *testing.T) {
	if OKLCH(0.5, 0, 10) != OKLCH(0.5, 0, 200) {
		t.Fatal("achromatic colors with different hues compared unequal")
	}
}

func TestNonFiniteInputDoesNotPanicOrEscapeRange(t *testing.T) {
	nan, inf := math.NaN(), math.Inf(1)
	c := OKLCHA(nan, nan, nan, nan)
	l, ch, h, a, _ := c.OKLCH()
	if l != 0 || ch != 0 || h != 0 || a != 0 {
		t.Fatalf("NaN input stored as (%v,%v,%v,%v), want zeros", l, ch, h, a)
	}
	l, ch, _, a, _ = OKLCHA(inf, inf, inf, inf).OKLCH()
	if l != 1 || ch != maxChroma || a != 1 {
		t.Fatalf("+Inf input stored as l=%v c=%v a=%v, want clamped to max", l, ch, a)
	}
	l, _, _, _, _ = OKLCHA(math.Inf(-1), 0.1, 0, 1).OKLCH()
	if l != 0 {
		t.Fatalf("-Inf lightness stored as %v, want 0", l)
	}
}

func TestTokenColor(t *testing.T) {
	tok := TokenColor(7)
	if tok.Kind() != ColorToken {
		t.Fatalf("kind = %v, want ColorToken", tok.Kind())
	}
	got, ok := tok.Token()
	if !ok || got != 7 {
		t.Fatalf("Token() = (%v, %v), want (7, true)", got, ok)
	}
	if TokenColor(0) == (Color{}) {
		t.Fatal("token 0 compares equal to the unset color")
	}
	if TokenColor(7) == TokenColor(8) {
		t.Fatal("different tokens compared equal")
	}
}

func TestAccessorsRejectOtherKinds(t *testing.T) {
	if _, _, _, _, ok := (Color{}).OKLCH(); ok {
		t.Error("OKLCH() ok=true for an unset color")
	}
	if _, _, _, _, ok := TokenColor(1).OKLCH(); ok {
		t.Error("OKLCH() ok=true for a token")
	}
	if _, ok := (Color{}).Token(); ok {
		t.Error("Token() ok=true for an unset color")
	}
	if _, ok := OKLCH(0.5, 0.1, 10).Token(); ok {
		t.Error("Token() ok=true for a literal")
	}
}
