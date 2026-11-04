package drop

// Attr is a set of text attributes, combined with |. The set is small and
// closed on purpose (SPEC.md R5); attributes beyond what SGR expresses
// may be added by later revisions of the spec.
type Attr uint8

const (
	AttrBold Attr = 1 << iota
	AttrDim
	AttrItalic
	AttrStrikethrough
	AttrReverse
)

// Has reports whether every attribute in flag is set in a.
func (a Attr) Has(flag Attr) bool { return a&flag == flag }

// UnderlineKind is the shape of an underline. The zero value is none.
type UnderlineKind uint8

const (
	UnderlineNone UnderlineKind = iota
	UnderlineSingle
	UnderlineDouble
	UnderlineCurly
	UnderlineDotted
	UnderlineDashed
)

// LinkID identifies a hyperlink. It is reserved so adding hyperlink
// support later doesn't change Cell's shape; zero means no link, and
// nothing else about hyperlinks is specified yet (SPEC.md R5).
type LinkID uint32

// Style is the color and attributes carried by every Cell.
//
// Style is a plain value: two equal Styles always render identically, and
// it contains no pointers, slices, maps or floats, so Cell can be compared
// with == (Diff depends on that, SPEC.md R12). The zero Style means the
// terminal's default for everything, with no attributes.
type Style struct {
	Fg, Bg         Color
	UnderlineColor Color
	Attrs          Attr
	Underline      UnderlineKind
	Link           LinkID
}
