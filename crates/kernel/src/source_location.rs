use txtnode::{Location, Position};

pub struct SourceLocation {
    line_start_offsets: Vec<usize>,
}

impl SourceLocation {
    pub fn new(text: &str) -> Self {
        let mut offsets = vec![0];
        for (i, b) in text.bytes().enumerate() {
            if b == b'\n' {
                offsets.push(i + 1);
            }
        }
        Self {
            line_start_offsets: offsets,
        }
    }

    /// Convert a 0-based byte index to a Position (line: 1-based, column: 0-based)
    pub fn index_to_position(&self, index: usize) -> Position {
        let line = self
            .line_start_offsets
            .partition_point(|&offset| offset <= index);
        let line_start = self.line_start_offsets[line - 1];
        Position {
            line,
            column: index - line_start,
        }
    }

    /// Convert a Position (line: 1-based, column: 0-based) to a 0-based byte index
    pub fn position_to_index(&self, pos: &Position) -> usize {
        if pos.line == 0 || pos.line > self.line_start_offsets.len() {
            return 0;
        }
        self.line_start_offsets[pos.line - 1] + pos.column
    }

    pub fn range_to_location(&self, range: [usize; 2]) -> Location {
        Location {
            start: self.index_to_position(range[0]),
            end: self.index_to_position(range[1]),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_single_line() {
        let loc = SourceLocation::new("hello");
        assert_eq!(loc.index_to_position(0), Position { line: 1, column: 0 });
        assert_eq!(loc.index_to_position(3), Position { line: 1, column: 3 });
    }

    #[test]
    fn test_multi_line() {
        let loc = SourceLocation::new("hello\nworld\n");
        assert_eq!(loc.index_to_position(0), Position { line: 1, column: 0 });
        assert_eq!(loc.index_to_position(5), Position { line: 1, column: 5 });
        assert_eq!(loc.index_to_position(6), Position { line: 2, column: 0 });
        assert_eq!(loc.index_to_position(9), Position { line: 2, column: 3 });
    }

    #[test]
    fn test_position_to_index() {
        let loc = SourceLocation::new("hello\nworld");
        assert_eq!(loc.position_to_index(&Position { line: 1, column: 0 }), 0);
        assert_eq!(loc.position_to_index(&Position { line: 2, column: 3 }), 9);
    }

    #[test]
    fn test_range_to_location() {
        let loc = SourceLocation::new("hello\nworld");
        let result = loc.range_to_location([6, 11]);
        assert_eq!(result.start, Position { line: 2, column: 0 });
        assert_eq!(result.end, Position { line: 2, column: 5 });
    }
}
