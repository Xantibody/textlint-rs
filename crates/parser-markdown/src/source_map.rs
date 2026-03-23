use txtnode::Position;

pub struct SourceMap {
    line_start_offsets: Vec<usize>,
}

impl SourceMap {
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

    /// Convert byte offset to Position (line: 1-based, column: 0-based)
    pub fn offset_to_position(&self, offset: usize) -> Position {
        let line = self.line_start_offsets.partition_point(|&o| o <= offset);
        let line_start = self.line_start_offsets[line - 1];
        Position {
            line,
            column: offset - line_start,
        }
    }
}
