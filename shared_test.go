package drop

import (
	"encoding/json"
	"os"
	"reflect"
	"testing"
)

// These run the cases in testdata, which the Rust version runs too. Their
// format is documented in testdata/README.md.

func loadCases(t *testing.T, file string, into any) {
	t.Helper()
	data, err := os.ReadFile("testdata/" + file)
	if err != nil {
		t.Fatal(err)
	}
	if err := json.Unmarshal(data, into); err != nil {
		t.Fatal(err)
	}
}

// describe writes cells the way testdata does: nil for a continuation.
func describe(cells []Cell) []any {
	out := []any{}
	for _, c := range cells {
		if c.isContinuation() {
			out = append(out, nil)
		} else {
			out = append(out, c.Content)
		}
	}
	return out
}

func TestSharedCells(t *testing.T) {
	var cases []struct {
		Text  string
		Cells []any
	}
	loadCases(t, "cells.json", &cases)
	for _, c := range cases {
		if got := describe(CellsForString(c.Text, Style{})); !reflect.DeepEqual(got, c.Cells) {
			t.Errorf("%q: got %q, want %q", c.Text, got, c.Cells)
		}
		if got := StringWidth(c.Text); got != len(c.Cells) {
			t.Errorf("%q: StringWidth is %d, want %d", c.Text, got, len(c.Cells))
		}
	}
}

func TestSharedLayers(t *testing.T) {
	var cases []struct {
		Name   string
		Size   [2]int
		Layers []struct {
			Size  [2]int
			Z     int
			At    [2]int
			Write [][3]any
		}
		Rows [][]any
	}
	loadCases(t, "layers.json", &cases)
	for _, c := range cases {
		screen := NewScreen(c.Size[0], c.Size[1])
		for i, l := range c.Layers {
			s := NewSurface(l.Size[0], l.Size[1])
			for _, w := range l.Write {
				s.WriteString(int(w[0].(float64)), int(w[1].(float64)), w[2].(string), Style{})
			}
			screen.AddLayer(string(rune('a'+i)), s, l.At[1], l.At[0], l.Z)
		}
		out := screen.Resolve()
		for row, want := range c.Rows {
			got := describe(out.cells[row*out.width : (row+1)*out.width])
			if !reflect.DeepEqual(got, want) {
				t.Errorf("%s: row %d is %q, want %q", c.Name, row, got, want)
			}
		}
	}
}
