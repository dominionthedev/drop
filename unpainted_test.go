package drop

import "testing"

func TestUnpaintedCellShape(t *testing.T) {
	u := unpaintedCell()
	if u.Content != "" || u.Width != 1 || u.Style != (Style{}) {
		t.Fatalf("unpaintedCell() = %#v, want empty Content, Width 1, zero Style", u)
	}
	if !u.isUnpainted() {
		t.Fatal("unpaintedCell() not reported as unpainted")
	}
}

// Three different things must never be mistaken for each other: an
// unpainted cell (no opinion), a blank cell (a painted space), and a
// continuation (the second column of a wide cell). Only Width and Content
// tell them apart, so every combination is pinned.
func TestUnpaintedIsDistinctFromBlankAndContinuation(t *testing.T) {
	cases := []struct {
		name string
		cell Cell
		want bool
	}{
		{"unpainted", Cell{Width: 1}, true},
		{"blank space", blankCell(Style{}), false},
		{"blank with background", blankCell(Style{Bg: OKLCH(0.3, 0.1, 20)}), false},
		{"continuation", Cell{Width: 0}, false},
		{"zero Cell is a continuation", Cell{}, false},
		{"ordinary glyph", Cell{Content: "a", Width: 1}, false},
		{"wide primary", Cell{Content: "字", Width: 2}, false},
	}
	for _, c := range cases {
		if got := c.cell.isUnpainted(); got != c.want {
			t.Errorf("%s: isUnpainted() = %v, want %v", c.name, got, c.want)
		}
	}
}

// Unpainted must only come from deliberately asking for it, never as a
// side effect of segmenting text.
func TestSegmentedTextNeverProducesUnpaintedCells(t *testing.T) {
	inputs := []string{
		"abc", " ", "  ", "字a", "e\u0301", "\U0001F1FA\U0001F1F8",
		"\U0001F468\u200D\U0001F469\u200D\U0001F467\u200D\U0001F466",
		"\u200b", "\u0301", "a\u200db", "hello, 世界",
	}
	for _, in := range inputs {
		for i, c := range CellsForString(in, Style{}) {
			if c.isUnpainted() {
				t.Errorf("%q: cell %d is unpainted: %#v", in, i, c)
			}
		}
	}
}

// Two unpainted cells must be equal no matter what style was attached on
// the way in, or Diff would report a change nobody can see.
func TestSetCellNormalizesUnpaintedStyle(t *testing.T) {
	s := NewSurface(2, 1)
	styled := Cell{Width: 1, Style: Style{Attrs: AttrBold, Bg: OKLCH(0.5, 0.1, 10)}}

	if !s.setCell(0, 0, styled) {
		t.Fatal("setCell rejected an unpainted cell")
	}
	if !s.setCell(0, 1, unpaintedCell()) {
		t.Fatal("setCell rejected an unpainted cell")
	}
	if s.At(0, 0) != s.At(0, 1) {
		t.Fatalf("unpainted cells compare unequal: %#v vs %#v", s.At(0, 0), s.At(0, 1))
	}
	if s.At(0, 0).Style != (Style{}) {
		t.Fatalf("unpainted cell kept a style: %#v", s.At(0, 0).Style)
	}
}

func TestDiffTellsUnpaintedFromBlank(t *testing.T) {
	old := NewSurface(1, 1) // a blank, painted space
	updated := NewSurface(1, 1)
	updated.setCell(0, 0, unpaintedCell())

	changed := Diff(old, updated)
	if len(changed) != 1 || !changed[0].Cell.isUnpainted() {
		t.Fatalf("got %#v, want one change to an unpainted cell", changed)
	}
}

// Writing onto half of a wide pair applies the ordinary write invariant
// (R5): the pair is cleared, so the surviving half is a painted blank, not
// unpainted. The rule that unpainted cells leave what is below untouched
// belongs to composition (R8), not to direct writes.
func TestUnpaintedWriteOverWideHalfClearsThePair(t *testing.T) {
	s := NewSurface(3, 1)
	s.WriteString(0, 0, "字", Style{})
	s.setCell(0, 1, unpaintedCell())

	left := s.At(0, 0)
	if left.Content != " " || left.Width != 1 {
		t.Fatalf("(0,0) = %#v, want the surviving half cleared to a painted blank", left)
	}
	if !s.At(0, 1).isUnpainted() {
		t.Fatalf("(0,1) = %#v, want unpainted", s.At(0, 1))
	}
}
