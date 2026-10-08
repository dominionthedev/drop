package drop

// DiffCell identifies one position where a new Surface differs from an
// old one, and the Cell that should be drawn there.
type DiffCell struct {
	Row, Col int
	Cell     Cell
}

// Diff reports every position where updated differs from old — SPEC.md
// R12: "the difference between a previously presented screen and a new
// screen." It's kept as a plain function over two Surfaces rather than
// something Surface or Screen tracks internally, so it stays a
// rendering concern layered on top of those abstractions instead of
// contaminating either one, per R12's own framing.
//
// If old and updated are different sizes (a resize happened between the
// two snapshots), there's no coherent cell-by-cell correspondence to
// diff against, so every cell of updated is reported as changed — a
// full redraw, which is the standard response to a resize rather than a
// partial diff that could leave stale content at positions old never
// had an opinion about.
func Diff(old, updated *Surface) []DiffCell {
	if old == nil || updated == nil || old.Width() != updated.Width() || old.Height() != updated.Height() {
		return fullRedraw(updated)
	}

	var changed []DiffCell
	for row := 0; row < updated.Height(); row++ {
		for col := 0; col < updated.Width(); col++ {
			oldCell := old.At(row, col)
			newCell := updated.At(row, col)
			if oldCell != newCell {
				changed = append(changed, DiffCell{Row: row, Col: col, Cell: newCell})
			}
		}
	}
	return changed
}

// fullRedraw reports every cell of s as changed — used when there's no
// valid old snapshot to diff against (nil, or a dimension mismatch).
func fullRedraw(s *Surface) []DiffCell {
	if s == nil {
		return nil
	}
	out := make([]DiffCell, 0, s.Width()*s.Height())
	for row := 0; row < s.Height(); row++ {
		for col := 0; col < s.Width(); col++ {
			out = append(out, DiffCell{Row: row, Col: col, Cell: s.At(row, col)})
		}
	}
	return out
}
