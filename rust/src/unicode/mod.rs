//! Splits text into grapheme clusters and measures them.
//!
//! This follows uniseg, which the Go version uses, step for step. The usual
//! crates follow newer Unicode versions and other width rules, and the two
//! versions of drop must never disagree on a width.

mod table;

use Prop::*;

#[derive(Clone, Copy, PartialEq, Eq)]
#[allow(clippy::upper_case_acronyms)] // UAX #29's own names.
enum Prop {
    Any,
    Prepend,
    CR,
    LF,
    Control,
    Extend,
    RegionalIndicator,
    SpacingMark,
    L,
    V,
    T,
    LV,
    LVT,
    Zwj,
    ExtendedPictographic,
}

/// What the characters so far allow next.
#[derive(Clone, Copy, PartialEq, Eq)]
#[allow(clippy::upper_case_acronyms)] // UAX #29's own names.
enum State {
    Any,
    CR,
    ControlLF,
    L,
    LVV,
    LVTT,
    Prepend,
    Pictographic,
    PictographicZwj,
    RegionalOdd,
    RegionalEven,
}

const TEXT_PRESENTATION: char = '\u{fe0e}';
const EMOJI_PRESENTATION: char = '\u{fe0f}';

fn lookup(c: char) -> (Prop, u8) {
    if matches!(c, ' '..='~') {
        return (Any, 1);
    }
    let c = c as u32;
    let i = table::TABLE.partition_point(|&(_, end, ..)| end < c);
    match table::TABLE.get(i) {
        Some(&(start, _, prop, width)) if start <= c => (prop, width),
        _ => (Any, 1),
    }
}

/// The state after a character, and whether a cluster starts at it (UAX #29).
fn step(state: State, prop: Prop) -> (State, bool) {
    use State as S;
    match (state, prop) {
        (S::CR, LF) => return (S::ControlLF, false),
        (S::L, L) => return (S::L, false),
        (S::L, V | LV) => return (S::LVV, false),
        (S::L, LVT) => return (S::LVTT, false),
        (S::LVV, V) => return (S::LVV, false),
        (S::LVV, T) => return (S::LVTT, false),
        (S::LVTT, T) => return (S::LVTT, false),
        (S::Pictographic, Extend) => return (S::Pictographic, false),
        (S::Pictographic, Zwj) => return (S::PictographicZwj, false),
        (S::PictographicZwj, ExtendedPictographic) => return (S::Pictographic, false),
        (S::RegionalOdd, RegionalIndicator) => return (S::RegionalEven, false),
        _ => {}
    }
    let next = match prop {
        CR => S::CR,
        LF | Control => S::ControlLF,
        L => S::L,
        V | LV => S::LVV,
        T | LVT => S::LVTT,
        Prepend => S::Prepend,
        ExtendedPictographic => S::Pictographic,
        RegionalIndicator => S::RegionalOdd,
        Any | Extend | Zwj | SpacingMark => S::Any,
    };
    let starts = match state {
        S::CR | S::ControlLF => true,
        S::Prepend => matches!(prop, CR | LF | Control),
        _ => !matches!(prop, Extend | Zwj | SpacingMark),
    };
    (next, starts)
}

/// The grapheme clusters of `text`, each with its width in columns: 0, 1 or 2.
pub(crate) fn clusters(text: &str) -> impl Iterator<Item = (&str, u8)> {
    let mut rest = text;
    std::iter::from_fn(move || {
        let mut chars = rest.char_indices();
        let (_, first) = chars.next()?;
        let (first_prop, mut width) = lookup(first);
        let (mut state, _) = step(State::Any, first_prop);
        let mut end = rest.len();
        for (i, c) in chars {
            let (prop, w) = lookup(c);
            let (next, starts) = step(state, prop);
            if starts {
                end = i;
                break;
            }
            state = next;
            width = match (first_prop, c) {
                (ExtendedPictographic, TEXT_PRESENTATION) => 1,
                (ExtendedPictographic, EMOJI_PRESENTATION) => 2,
                (ExtendedPictographic | RegionalIndicator | L, _) => width,
                _ => width.saturating_add(w),
            };
        }
        let cluster;
        (cluster, rest) = rest.split_at(end);
        // Cells come in two widths, so U+2E3A and U+2E3B can't have the three
        // and four columns Unicode gives them.
        Some((cluster, width.min(2)))
    })
}
