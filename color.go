package drop

import "math"

// ColorKind says which of the three things a Color is (SPEC.md R5).
type ColorKind uint8

const (
	// ColorUnset is the zero value: no opinion. During composition it lets
	// the cell below show through; at projection it means the terminal's
	// default color.
	ColorUnset ColorKind = iota
	// ColorLiteral is a color in OKLCH plus alpha.
	ColorLiteral
	// ColorToken names an entry in a Palette, resolved at projection.
	ColorToken
)

// Token names a Palette entry. Cells hold the token rather than the color
// it resolves to, so replacing the palette restyles everything that
// references it without touching a cell.
type Token uint16

// Color is exactly one of: unset, a literal OKLCH color, or a palette
// token. The zero Color is unset.
//
// Literals are stored as fixed-point integers, never floats, so Color (and
// therefore Cell) compares exactly with ==. A float round-trip through
// blending would otherwise show Diff changes that aren't there (SPEC.md
// R5, R12). Step sizes are far below what the eye can tell apart:
//
//	lightness  0..1       in 65535 steps
//	chroma     0..0.5     in 65535 steps (sRGB and P3 top out near 0.4)
//	hue        0..360     in 65536 steps, so 360 wraps to exactly 0
//	alpha      0..1       in 255 steps
//
// Fields not used by a kind are always zero, so equal colors are
// identical bit for bit.
type Color struct {
	kind    ColorKind
	l, c, h uint16
	a       uint8
	token   Token
}

const (
	maxChroma   = 0.5
	fixedSteps  = 65535
	hueSteps    = 65536
	alphaSteps  = 255
	degreesFull = 360.0
)

// OKLCH returns an opaque literal color. Out-of-range input is clamped
// (lightness to 0..1, chroma to 0..0.5, alpha to 0..1) and hue is wrapped
// into 0..360; NaN counts as 0.
func OKLCH(l, c, h float64) Color {
	return OKLCHA(l, c, h, 1)
}

// OKLCHA is OKLCH with an explicit alpha.
func OKLCHA(l, c, h, a float64) Color {
	qc := quantize(c, maxChroma, fixedSteps)
	// With no chroma the hue is meaningless, so it is canonicalized to 0:
	// two grays that differ only in an irrelevant hue should be equal.
	var qh uint16
	if qc != 0 {
		qh = quantizeHue(h)
	}
	return Color{
		kind: ColorLiteral,
		l:    uint16(quantize(l, 1, fixedSteps)),
		c:    uint16(qc),
		h:    qh,
		a:    uint8(quantize(a, 1, alphaSteps)),
	}
}

// TokenColor returns a color that refers to palette entry t.
func TokenColor(t Token) Color {
	return Color{kind: ColorToken, token: t}
}

// Kind reports whether c is unset, a literal, or a token.
func (c Color) Kind() ColorKind { return c.kind }

// OKLCH returns a literal's components as they are actually stored, that
// is, after quantization. ok is false unless c is a literal.
func (c Color) OKLCH() (l, ch, h, a float64, ok bool) {
	if c.kind != ColorLiteral {
		return 0, 0, 0, 0, false
	}
	return float64(c.l) / fixedSteps,
		float64(c.c) / fixedSteps * maxChroma,
		float64(c.h) * degreesFull / hueSteps,
		float64(c.a) / alphaSteps,
		true
}

// Token returns the palette token c refers to. ok is false unless c is a
// token.
func (c Color) Token() (t Token, ok bool) {
	if c.kind != ColorToken {
		return 0, false
	}
	return c.token, true
}

// quantize clamps v into [0, max] and maps it onto 0..steps.
func quantize(v, max float64, steps uint32) uint32 {
	if math.IsNaN(v) || v < 0 {
		v = 0
	}
	if v > max {
		v = max
	}
	return uint32(math.Round(v / max * float64(steps)))
}

// quantizeHue wraps h into 0..360 and maps it onto 0..65535.
func quantizeHue(h float64) uint16 {
	if math.IsNaN(h) || math.IsInf(h, 0) {
		return 0
	}
	h = math.Mod(h, degreesFull)
	if h < 0 {
		h += degreesFull
	}
	return uint16(uint32(math.Round(h/degreesFull*hueSteps)) % hueSteps)
}
