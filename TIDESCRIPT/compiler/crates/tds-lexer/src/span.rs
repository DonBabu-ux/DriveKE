//! Source locations and spans.

/// A point in a source file.
///
/// `offset` is a byte offset (UTF-8), `line` and `col` are 1-based. `col`
/// counts **characters**, not bytes, so multi-byte characters do not shift the
/// caret in diagnostics.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Location {
    pub line: u32,
    pub col: u32,
    pub offset: u32,
}

impl Location {
    pub fn new(line: u32, col: u32, offset: u32) -> Self {
        Location { line, col, offset }
    }
}

/// A half-open source range `[start, end)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    pub start: Location,
    pub end: Location,
}

impl Span {
    pub fn new(start: Location, end: Location) -> Self {
        Span { start, end }
    }

    /// A span covering a single location.
    pub fn point(at: Location) -> Self {
        Span { start: at, end: at }
    }

    /// The span from the start of this one to the end of `other`.
    pub fn to(self, other: Span) -> Span {
        Span {
            start: self.start,
            end: other.end,
        }
    }

    /// The number of bytes covered (may be zero).
    pub fn byte_len(&self) -> u32 {
        self.end.offset.saturating_sub(self.start.offset)
    }
}
