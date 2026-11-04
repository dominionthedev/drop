package drop

import "testing"

// Style and Cell must stay comparable: Diff compares cells with ==, and
// that only works while every field is. If a pointer, slice or map ever
// gets added to Style, this stops compiling.
var (
	_ = map[Style]struct{}{}
	_ = map[Cell]struct{}{}
)

func TestAttrValuesAreDistinctSingleBits(t *testing.T) {
	// Pinned on purpose: a const block using iota is easy to get subtly
	// wrong (leak's Modifier block once started at 2 instead of 1).
	want := map[string]Attr{
		"AttrBold":          1,
		"AttrDim":           2,
		"AttrItalic":        4,
		"AttrStrikethrough": 8,
		"AttrReverse":       16,
	}
	got := map[string]Attr{
		"AttrBold":          AttrBold,
		"AttrDim":           AttrDim,
		"AttrItalic":        AttrItalic,
		"AttrStrikethrough": AttrStrikethrough,
		"AttrReverse":       AttrReverse,
	}
	for name, w := range want {
		if got[name] != w {
			t.Errorf("%s = %d, want %d", name, got[name], w)
		}
	}
}

func TestAttrHas(t *testing.T) {
	a := AttrBold | AttrItalic
	if !a.Has(AttrBold) || !a.Has(AttrItalic) {
		t.Error("set attributes not reported by Has")
	}
	if a.Has(AttrDim) {
		t.Error("unset attribute reported by Has")
	}
	if !a.Has(AttrBold | AttrItalic) {
		t.Error("Has should be true when every flag in the argument is set")
	}
	if a.Has(AttrBold | AttrDim) {
		t.Error("Has should be false when any flag in the argument is missing")
	}
}

func TestZeroStyleMeansTerminalDefaults(t *testing.T) {
	var s Style
	if s.Fg.Kind() != ColorUnset || s.Bg.Kind() != ColorUnset || s.UnderlineColor.Kind() != ColorUnset {
		t.Error("zero Style has a color set")
	}
	if s.Attrs != 0 || s.Underline != UnderlineNone || s.Link != 0 {
		t.Errorf("zero Style has attributes: %#v", s)
	}
}

func TestStyleEquality(t *testing.T) {
	red := OKLCH(0.6, 0.2, 25)
	a := Style{Fg: red, Attrs: AttrBold}
	b := Style{Fg: red, Attrs: AttrBold}
	if a != b {
		t.Fatal("identical styles compared unequal")
	}
	differing := []Style{
		{Fg: red},
		{Fg: red, Attrs: AttrBold, Bg: red},
		{Fg: red, Attrs: AttrBold | AttrDim},
		{Fg: red, Attrs: AttrBold, Underline: UnderlineCurly},
		{Fg: red, Attrs: AttrBold, UnderlineColor: red},
		{Fg: red, Attrs: AttrBold, Link: 1},
		{Fg: TokenColor(1), Attrs: AttrBold},
	}
	for i, d := range differing {
		if a == d {
			t.Errorf("case %d: styles that differ compared equal: %#v", i, d)
		}
	}
}

func TestWriteStringCarriesStyleOnEveryCell(t *testing.T) {
	// The continuation half of a wide cell must carry the style too, or a
	// background color would cover only half of a wide character.
	st := Style{Bg: OKLCH(0.3, 0.1, 250), Attrs: AttrBold}
	s := NewSurface(3, 1)
	s.WriteString(0, 0, "字a", st)
	for col := 0; col < 3; col++ {
		if got := s.At(0, col).Style; got != st {
			t.Errorf("cell %d style = %#v, want %#v", col, got, st)
		}
	}
}

func TestDiffSeesAStyleOnlyChange(t *testing.T) {
	old := NewSurface(2, 1)
	old.WriteString(0, 0, "ab", Style{})
	updated := NewSurface(2, 1)
	updated.WriteString(0, 0, "ab", Style{})
	updated.WriteString(0, 1, "b", Style{Attrs: AttrBold})

	changed := Diff(old, updated)
	if len(changed) != 1 || changed[0].Col != 1 {
		t.Fatalf("got %#v, want exactly one change at column 1", changed)
	}
}

// When one half of a wide pair is overwritten, the other half is blanked.
// It keeps whatever style it already had; it does not pick up the style of
// the write that displaced it. This is a deliberate choice, pinned here so
// it can't change by accident: the leftover half stays visually contiguous
// with the region it was part of.
func TestClearedHalfKeepsItsOwnStyle(t *testing.T) {
	old := Style{Bg: OKLCH(0.4, 0.15, 25)}
	s := NewSurface(3, 1)
	s.WriteString(0, 0, "字", old)
	s.WriteString(0, 0, "x", Style{Attrs: AttrBold})

	if got := s.At(0, 0); got.Content != "x" || got.Style.Attrs != AttrBold {
		t.Fatalf("(0,0) = %#v, want 'x' in the new style", got)
	}
	left := s.At(0, 1)
	if left.Content != " " || left.Style != old {
		t.Fatalf("(0,1) = %#v, want a blank cell still carrying the old style", left)
	}
}
