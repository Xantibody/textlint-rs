mod source_map;
mod syntax_map;

use kernel::{PluginError, TextlintPlugin};
use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use txtnode::{Location, NodeData, Position, TxtNode};

use source_map::SourceMap;
use syntax_map::tag_to_node_type;

pub struct MarkdownPlugin;

impl TextlintPlugin for MarkdownPlugin {
    fn supported_extensions(&self) -> &[&str] {
        &[".md", ".markdown"]
    }

    fn parse(&self, text: &str, _file_path: Option<&str>) -> Result<TxtNode, PluginError> {
        Ok(parse_markdown(text))
    }
}

struct StackEntry {
    node_type: txtnode::NodeType,
    children: Vec<TxtNode>,
    start_offset: usize,
    // Extra data for specific node types
    heading_depth: Option<u8>,
    link_url: Option<String>,
    link_title: Option<String>,
    image_url: Option<String>,
    image_title: Option<String>,
    code_lang: Option<String>,
}

impl StackEntry {
    fn new(node_type: txtnode::NodeType, start_offset: usize) -> Self {
        Self {
            node_type,
            children: Vec::new(),
            start_offset,
            heading_depth: None,
            link_url: None,
            link_title: None,
            image_url: None,
            image_title: None,
            code_lang: None,
        }
    }
}

fn parse_markdown(text: &str) -> TxtNode {
    let source_map = SourceMap::new(text);
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_STRIKETHROUGH);

    let parser = Parser::new_ext(text, options);
    let mut stack: Vec<StackEntry> = vec![StackEntry::new(txtnode::NodeType::Document, 0)];

    for (event, range) in parser.into_offset_iter() {
        match event {
            Event::Start(tag) => {
                if let Some(nt) = tag_to_node_type(&tag) {
                    let mut entry = StackEntry::new(nt, range.start);
                    match &tag {
                        Tag::Heading { level, .. } => {
                            entry.heading_depth = Some(heading_level_to_u8(level));
                        }
                        Tag::Link {
                            dest_url, title, ..
                        } => {
                            entry.link_url = Some(dest_url.to_string());
                            entry.link_title = if title.is_empty() {
                                None
                            } else {
                                Some(title.to_string())
                            };
                        }
                        Tag::Image {
                            dest_url, title, ..
                        } => {
                            entry.image_url = Some(dest_url.to_string());
                            entry.image_title = if title.is_empty() {
                                None
                            } else {
                                Some(title.to_string())
                            };
                        }
                        Tag::CodeBlock(kind) => {
                            entry.code_lang = match kind {
                                pulldown_cmark::CodeBlockKind::Fenced(lang) => {
                                    if lang.is_empty() {
                                        None
                                    } else {
                                        Some(lang.to_string())
                                    }
                                }
                                pulldown_cmark::CodeBlockKind::Indented => None,
                            };
                        }
                        _ => {}
                    }
                    stack.push(entry);
                }
            }
            Event::End(tag_end) => {
                let expected = tag_end_to_node_type(&tag_end);
                if let Some(expected_type) = expected {
                    if let Some(entry) = stack.pop() {
                        if entry.node_type == expected_type {
                            let node = build_node(&entry, range.end, text, &source_map);
                            if let Some(parent) = stack.last_mut() {
                                parent.children.push(node);
                            }
                        }
                    }
                }
            }
            Event::Text(cow) => {
                let node = TxtNode::Str {
                    data: node_data(text, range.start, range.end, &source_map),
                    value: cow.to_string(),
                };
                if let Some(parent) = stack.last_mut() {
                    parent.children.push(node);
                }
            }
            Event::Code(cow) => {
                let node = TxtNode::Code {
                    data: node_data(text, range.start, range.end, &source_map),
                    value: cow.to_string(),
                };
                if let Some(parent) = stack.last_mut() {
                    parent.children.push(node);
                }
            }
            Event::SoftBreak | Event::HardBreak => {
                let node = TxtNode::Break {
                    data: node_data(text, range.start, range.end, &source_map),
                };
                if let Some(parent) = stack.last_mut() {
                    parent.children.push(node);
                }
            }
            Event::Rule => {
                let node = TxtNode::HorizontalRule {
                    data: node_data(text, range.start, range.end, &source_map),
                };
                if let Some(parent) = stack.last_mut() {
                    parent.children.push(node);
                }
            }
            Event::Html(cow) => {
                let node = TxtNode::Html {
                    data: node_data(text, range.start, range.end, &source_map),
                    value: cow.to_string(),
                };
                if let Some(parent) = stack.last_mut() {
                    parent.children.push(node);
                }
            }
            _ => {}
        }
    }

    // The remaining item on the stack should be the Document
    let doc = stack
        .pop()
        .unwrap_or_else(|| StackEntry::new(txtnode::NodeType::Document, 0));
    build_document(doc, text, &source_map)
}

fn build_document(entry: StackEntry, text: &str, source_map: &SourceMap) -> TxtNode {
    let end = text.len();
    TxtNode::Document {
        data: NodeData {
            loc: Location {
                start: Position { line: 1, column: 0 },
                end: source_map.offset_to_position(end),
            },
            range: [0, end],
            raw: text.to_string(),
        },
        children: entry.children,
    }
}

fn build_node(
    entry: &StackEntry,
    end_offset: usize,
    text: &str,
    source_map: &SourceMap,
) -> TxtNode {
    let data = node_data(text, entry.start_offset, end_offset, source_map);
    match entry.node_type {
        txtnode::NodeType::Paragraph => TxtNode::Paragraph {
            data,
            children: entry.children.clone(),
        },
        txtnode::NodeType::Header => TxtNode::Header {
            data,
            children: entry.children.clone(),
            depth: entry.heading_depth.unwrap_or(1),
        },
        txtnode::NodeType::BlockQuote => TxtNode::BlockQuote {
            data,
            children: entry.children.clone(),
        },
        txtnode::NodeType::List => TxtNode::List {
            data,
            children: entry.children.clone(),
        },
        txtnode::NodeType::ListItem => TxtNode::ListItem {
            data,
            children: entry.children.clone(),
        },
        txtnode::NodeType::Emphasis => TxtNode::Emphasis {
            data,
            children: entry.children.clone(),
        },
        txtnode::NodeType::Strong => TxtNode::Strong {
            data,
            children: entry.children.clone(),
        },
        txtnode::NodeType::Delete => TxtNode::Delete {
            data,
            children: entry.children.clone(),
        },
        txtnode::NodeType::Link => TxtNode::Link {
            data,
            children: entry.children.clone(),
            url: entry.link_url.clone().unwrap_or_default(),
            title: entry.link_title.clone(),
        },
        txtnode::NodeType::Image => TxtNode::Image {
            data,
            url: entry.image_url.clone().unwrap_or_default(),
            title: entry.image_title.clone(),
            alt: entry.children.first().and_then(|c| {
                if let TxtNode::Str { value, .. } = c {
                    Some(value.clone())
                } else {
                    None
                }
            }),
        },
        txtnode::NodeType::CodeBlock => {
            let value = entry
                .children
                .iter()
                .filter_map(|c| {
                    if let TxtNode::Str { value, .. } = c {
                        Some(value.as_str())
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>()
                .join("");
            TxtNode::CodeBlock {
                data,
                value,
                lang: entry.code_lang.clone(),
            }
        }
        txtnode::NodeType::Html => {
            let value = entry
                .children
                .iter()
                .filter_map(|c| {
                    if let TxtNode::Str { value, .. } = c {
                        Some(value.as_str())
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>()
                .join("");
            TxtNode::Html { data, value }
        }
        txtnode::NodeType::Table => TxtNode::Table {
            data,
            children: entry.children.clone(),
        },
        txtnode::NodeType::TableRow => TxtNode::TableRow {
            data,
            children: entry.children.clone(),
        },
        txtnode::NodeType::TableCell => TxtNode::TableCell {
            data,
            children: entry.children.clone(),
        },
        _ => TxtNode::Str {
            data,
            value: String::new(),
        },
    }
}

fn node_data(text: &str, start: usize, end: usize, source_map: &SourceMap) -> NodeData {
    let safe_end = end.min(text.len());
    let safe_start = start.min(safe_end);
    NodeData {
        loc: Location {
            start: source_map.offset_to_position(safe_start),
            end: source_map.offset_to_position(safe_end),
        },
        range: [safe_start, safe_end],
        raw: text[safe_start..safe_end].to_string(),
    }
}

fn heading_level_to_u8(level: &HeadingLevel) -> u8 {
    match level {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}

fn tag_end_to_node_type(tag_end: &TagEnd) -> Option<txtnode::NodeType> {
    match tag_end {
        TagEnd::Paragraph => Some(txtnode::NodeType::Paragraph),
        TagEnd::Heading(_) => Some(txtnode::NodeType::Header),
        TagEnd::BlockQuote(_) => Some(txtnode::NodeType::BlockQuote),
        TagEnd::CodeBlock => Some(txtnode::NodeType::CodeBlock),
        TagEnd::HtmlBlock => Some(txtnode::NodeType::Html),
        TagEnd::List(_) => Some(txtnode::NodeType::List),
        TagEnd::Item => Some(txtnode::NodeType::ListItem),
        TagEnd::Emphasis => Some(txtnode::NodeType::Emphasis),
        TagEnd::Strong => Some(txtnode::NodeType::Strong),
        TagEnd::Strikethrough => Some(txtnode::NodeType::Delete),
        TagEnd::Link => Some(txtnode::NodeType::Link),
        TagEnd::Image => Some(txtnode::NodeType::Image),
        TagEnd::Table => Some(txtnode::NodeType::Table),
        TagEnd::TableHead | TagEnd::TableRow => Some(txtnode::NodeType::TableRow),
        TagEnd::TableCell => Some(txtnode::NodeType::TableCell),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use txtnode::NodeType;

    #[test]
    fn test_heading() {
        let ast = parse_markdown("# Hello");
        let children = ast.children().unwrap();
        assert_eq!(children.len(), 1);
        assert_eq!(children[0].node_type(), NodeType::Header);
        if let TxtNode::Header {
            depth, children, ..
        } = &children[0]
        {
            assert_eq!(*depth, 1);
            assert_eq!(children.len(), 1);
            assert_eq!(children[0].node_type(), NodeType::Str);
        } else {
            panic!("expected Header");
        }
    }

    #[test]
    fn test_paragraph_with_emphasis() {
        let ast = parse_markdown("Hello *world*");
        let children = ast.children().unwrap();
        assert_eq!(children.len(), 1);
        assert_eq!(children[0].node_type(), NodeType::Paragraph);
        let para_children = children[0].children().unwrap();
        assert_eq!(para_children[0].node_type(), NodeType::Str);
        assert_eq!(para_children[1].node_type(), NodeType::Emphasis);
        let em_children = para_children[1].children().unwrap();
        assert_eq!(em_children[0].node_type(), NodeType::Str);
    }

    #[test]
    fn test_code_block_with_lang() {
        let ast = parse_markdown("```rust\nfn main() {}\n```");
        let children = ast.children().unwrap();
        assert_eq!(children.len(), 1);
        assert_eq!(children[0].node_type(), NodeType::CodeBlock);
        if let TxtNode::CodeBlock { lang, value, .. } = &children[0] {
            assert_eq!(lang.as_deref(), Some("rust"));
            assert_eq!(value, "fn main() {}\n");
        } else {
            panic!("expected CodeBlock");
        }
    }

    #[test]
    fn test_table() {
        let md = "| a | b |\n| - | - |\n| 1 | 2 |";
        let ast = parse_markdown(md);
        let children = ast.children().unwrap();
        assert_eq!(children.len(), 1);
        assert_eq!(children[0].node_type(), NodeType::Table);
        let rows = children[0].children().unwrap();
        assert_eq!(rows.len(), 2); // header row + data row
        assert_eq!(rows[0].node_type(), NodeType::TableRow);
    }

    #[test]
    fn test_link() {
        let ast = parse_markdown("[text](https://example.com)");
        let children = ast.children().unwrap();
        let para = &children[0];
        let link = &para.children().unwrap()[0];
        assert_eq!(link.node_type(), NodeType::Link);
        if let TxtNode::Link { url, children, .. } = link {
            assert_eq!(url, "https://example.com");
            assert_eq!(children[0].node_type(), NodeType::Str);
        } else {
            panic!("expected Link");
        }
    }

    #[test]
    fn test_image() {
        let ast = parse_markdown("![alt text](image.png)");
        let children = ast.children().unwrap();
        let para = &children[0];
        let img = &para.children().unwrap()[0];
        assert_eq!(img.node_type(), NodeType::Image);
        if let TxtNode::Image { url, alt, .. } = img {
            assert_eq!(url, "image.png");
            assert_eq!(alt.as_deref(), Some("alt text"));
        } else {
            panic!("expected Image");
        }
    }

    #[test]
    fn test_position_accuracy() {
        let ast = parse_markdown("# Hello\n\nWorld");
        let children = ast.children().unwrap();
        // Header
        let header = &children[0];
        assert_eq!(header.data().loc.start.line, 1);
        assert_eq!(header.data().loc.start.column, 0);
        // Paragraph "World"
        let para = &children[1];
        assert_eq!(para.data().loc.start.line, 3);
        assert_eq!(para.data().loc.start.column, 0);
    }
}
