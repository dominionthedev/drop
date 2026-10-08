package drop

import "testing"

func TestDiffIdenticalSurfacesIsEmpty(t *testing.T) {
	a := NewSurface(3, 2)
	a.WriteString(0, 0, "abc", Style{})
	b := NewSurface(3, 2)
	b.WriteString(0, 0, "abc", Style{})

	changed := Diff(a, b)
	if len(changed) != 0 {
		t.Fatalf("got %d changes, want 0: %#v", len(changed), changed)
	}
}

func TestDiffSingleCellChange(t *testing.T) {
	old := NewSurface(3, 1)
	old.WriteString(0, 0, "abc", Style{})
	updated := NewSurface(3, 1)
	updated.WriteString(0, 0, "aXc", Style{})

	changed := Diff(old, updated)
	if len(changed) != 1 {
		t.Fatalf("got %d changes, want 1: %#v", len(changed), changed)
	}
	if changed[0].Row != 0 || changed[0].Col != 1 || changed[0].Cell.Content != "X" {
		t.Fatalf("got %#v, want {Row:0 Col:1 Cell.Content:\"X\"}", changed[0])
	}
}

func TestDiffReportsInRowMajorOrder(t *testing.T) {
	old := NewSurface(2, 2)
	updated := NewSurface(2, 2)
	// Change every cell, in a layout where naive map iteration or any
	// non-deterministic order would be easy to get away with by
	// accident — row-major order must be explicit and tested.
	updated.WriteString(0, 0, "ab", Style{})
	updated.WriteString(1, 0, "cd", Style{})

	changed := Diff(old, updated)
	if len(changed) != 4 {
		t.Fatalf("got %d changes, want 4", len(changed))
	}
	want := []struct{ row, col int }{{0, 0}, {0, 1}, {1, 0}, {1, 1}}
	for i, w := range want {
		if changed[i].Row != w.row || changed[i].Col != w.col {
			t.Fatalf("change %d = (row:%d, col:%d), want (row:%d, col:%d)",
				i, changed[i].Row, changed[i].Col, w.row, w.col)
		}
	}
}

func TestDiffNilOldIsFullRedraw(t *testing.T) {
	updated := NewSurface(2, 1)
	updated.WriteString(0, 0, "ab", Style{})

	changed := Diff(nil, updated)
	if len(changed) != 2 {
		t.Fatalf("got %d changes, want 2 (full redraw)", len(changed))
	}
}

func TestDiffNilUpdatedIsNil(t *testing.T) {
	old := NewSurface(2, 1)
	if changed := Diff(old, nil); changed != nil {
		t.Fatalf("got %#v, want nil", changed)
	}
}

func TestDiffDimensionMismatchIsFullRedraw(t *testing.T) {
	old := NewSurface(2, 1)
	old.WriteString(0, 0, "ab", Style{})
	updated := NewSurface(3, 1)
	updated.WriteString(0, 0, "ab ", Style{}) // same visible content, different size

	changed := Diff(old, updated)
	if len(changed) != 3 {
		t.Fatalf("got %d changes, want 3 (full redraw on resize, not a partial diff)", len(changed))
	}
}

func TestDiffWideCellChangeReportsBothColumns(t *testing.T) {
	old := NewSurface(3, 1)
	old.WriteString(0, 0, "a字", Style{}) // 'a' at 0, wide primary at 1, continuation at 2
	updated := NewSurface(3, 1)
	updated.WriteString(0, 0, "abc", Style{}) // all width-1 now

	changed := Diff(old, updated)
	// columns 1 and 2 both differ: old had {wide primary} and
	// {continuation}, updated has two plain width-1 cells.
	cols := map[int]bool{}
	for _, c := range changed {
		cols[c.Col] = true
	}
	if !cols[1] || !cols[2] {
		t.Fatalf("expected both columns 1 and 2 reported changed, got %#v", changed)
	}
}

func TestDiffUnchangedWideCellNotReported(t *testing.T) {
	old := NewSurface(3, 1)
	old.WriteString(0, 0, "字a", Style{})
	updated := NewSurface(3, 1)
	updated.WriteString(0, 0, "字a", Style{})

	changed := Diff(old, updated)
	if len(changed) != 0 {
		t.Fatalf("got %d changes, want 0 for an unchanged wide cell: %#v", len(changed), changed)
	}
}
