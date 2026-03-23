use kernel::{PluginError, TextlintPlugin};
use txtnode::{Location, NodeData, Position, TxtNode};

pub struct TextPlugin;

impl TextlintPlugin for TextPlugin {
    fn supported_extensions(&self) -> &[&str] {
        &[".txt", ".text"]
    }

    fn parse(&self, text: &str, _file_path: Option<&str>) -> Result<TxtNode, PluginError> {
        Ok(parse_text(text))
    }
}

fn parse_text(text: &str) -> TxtNode {
    if text.is_empty() {
        return TxtNode::Document {
            data: NodeData {
                loc: Location {
                    start: Position { line: 1, column: 0 },
                    end: Position { line: 1, column: 0 },
                },
                range: [0, 0],
                raw: String::new(),
            },
            children: vec![],
        };
    }

    let mut children = Vec::new();
    let mut line_num = 1;
    let mut offset = 0;

    let lines: Vec<&str> = split_lines(text);

    for (i, line) in lines.iter().enumerate() {
        if line.is_empty() && i < lines.len() - 1 {
            // Empty line => Break node for the newline
            let nl_len = newline_len(text, offset);
            children.push(TxtNode::Break {
                data: NodeData {
                    loc: Location {
                        start: Position {
                            line: line_num,
                            column: 0,
                        },
                        end: Position {
                            line: line_num,
                            column: nl_len,
                        },
                    },
                    range: [offset, offset + nl_len],
                    raw: text[offset..offset + nl_len].to_string(),
                },
            });
            offset += nl_len;
            line_num += 1;
            continue;
        }

        let line_start = offset;
        let line_end = offset + line.len();

        // Paragraph containing a Str
        let str_node = TxtNode::Str {
            data: NodeData {
                loc: Location {
                    start: Position {
                        line: line_num,
                        column: 0,
                    },
                    end: Position {
                        line: line_num,
                        column: line.len(),
                    },
                },
                range: [line_start, line_end],
                raw: line.to_string(),
            },
            value: line.to_string(),
        };

        children.push(TxtNode::Paragraph {
            data: NodeData {
                loc: Location {
                    start: Position {
                        line: line_num,
                        column: 0,
                    },
                    end: Position {
                        line: line_num,
                        column: line.len(),
                    },
                },
                range: [line_start, line_end],
                raw: line.to_string(),
            },
            children: vec![str_node],
        });

        offset = line_end;

        // Add Break between lines (not after the last line)
        if i < lines.len() - 1 {
            let nl_len = newline_len(text, offset);
            if nl_len > 0 {
                children.push(TxtNode::Break {
                    data: NodeData {
                        loc: Location {
                            start: Position {
                                line: line_num,
                                column: line.len(),
                            },
                            end: Position {
                                line: line_num + 1,
                                column: 0,
                            },
                        },
                        range: [offset, offset + nl_len],
                        raw: text[offset..offset + nl_len].to_string(),
                    },
                });
                offset += nl_len;
            }
            line_num += 1;
        }
    }

    let doc_end_line = line_num;
    let doc_end_col = if let Some(last) = children.last() {
        last.data().loc.end.column
    } else {
        0
    };

    TxtNode::Document {
        data: NodeData {
            loc: Location {
                start: Position { line: 1, column: 0 },
                end: Position {
                    line: doc_end_line,
                    column: doc_end_col,
                },
            },
            range: [0, text.len()],
            raw: text.to_string(),
        },
        children,
    }
}

fn split_lines(text: &str) -> Vec<&str> {
    let mut lines = Vec::new();
    let mut start = 0;
    let bytes = text.as_bytes();
    let len = bytes.len();

    while start <= len {
        let end = find_line_end(bytes, start);
        lines.push(&text[start..end]);
        if end >= len {
            break;
        }
        // Skip newline character(s)
        if end < len && bytes[end] == b'\r' && end + 1 < len && bytes[end + 1] == b'\n' {
            start = end + 2;
        } else {
            start = end + 1;
        }
    }
    lines
}

fn find_line_end(bytes: &[u8], start: usize) -> usize {
    let mut i = start;
    while i < bytes.len() {
        if bytes[i] == b'\n' || bytes[i] == b'\r' {
            return i;
        }
        i += 1;
    }
    i
}

fn newline_len(text: &str, offset: usize) -> usize {
    let bytes = text.as_bytes();
    if offset < bytes.len() && bytes[offset] == b'\r' {
        if offset + 1 < bytes.len() && bytes[offset + 1] == b'\n' {
            2
        } else {
            1
        }
    } else if offset < bytes.len() && bytes[offset] == b'\n' {
        1
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use txtnode::NodeType;

    #[test]
    fn test_empty_text() {
        let ast = parse_text("");
        assert_eq!(ast.node_type(), NodeType::Document);
        assert!(ast.children().unwrap().is_empty());
    }

    #[test]
    fn test_single_line() {
        let ast = parse_text("Hello");
        let children = ast.children().unwrap();
        assert_eq!(children.len(), 1);
        assert_eq!(children[0].node_type(), NodeType::Paragraph);
        let inner = children[0].children().unwrap();
        assert_eq!(inner.len(), 1);
        assert_eq!(inner[0].node_type(), NodeType::Str);
        if let TxtNode::Str { value, .. } = &inner[0] {
            assert_eq!(value, "Hello");
        }
    }

    #[test]
    fn test_multiple_lines() {
        let ast = parse_text("Hello\nWorld");
        let children = ast.children().unwrap();
        // Paragraph, Break, Paragraph
        assert_eq!(children.len(), 3);
        assert_eq!(children[0].node_type(), NodeType::Paragraph);
        assert_eq!(children[1].node_type(), NodeType::Break);
        assert_eq!(children[2].node_type(), NodeType::Paragraph);
    }

    #[test]
    fn test_crlf() {
        let ast = parse_text("Hello\r\nWorld");
        let children = ast.children().unwrap();
        assert_eq!(children.len(), 3);
        assert_eq!(children[1].node_type(), NodeType::Break);
        let break_data = children[1].data();
        assert_eq!(break_data.raw, "\r\n");
        assert_eq!(break_data.range, [5, 7]);
    }
}
