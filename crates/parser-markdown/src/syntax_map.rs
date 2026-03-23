use pulldown_cmark::Tag;
use txtnode::NodeType;

pub fn tag_to_node_type(tag: &Tag) -> Option<NodeType> {
    match tag {
        Tag::Paragraph => Some(NodeType::Paragraph),
        Tag::Heading { .. } => Some(NodeType::Header),
        Tag::BlockQuote(_) => Some(NodeType::BlockQuote),
        Tag::CodeBlock(_) => Some(NodeType::CodeBlock),
        Tag::HtmlBlock => Some(NodeType::Html),
        Tag::List(_) => Some(NodeType::List),
        Tag::Item => Some(NodeType::ListItem),
        Tag::Emphasis => Some(NodeType::Emphasis),
        Tag::Strong => Some(NodeType::Strong),
        Tag::Strikethrough => Some(NodeType::Delete),
        Tag::Link { .. } => Some(NodeType::Link),
        Tag::Image { .. } => Some(NodeType::Image),
        Tag::Table(_) => Some(NodeType::Table),
        Tag::TableHead | Tag::TableRow => Some(NodeType::TableRow),
        Tag::TableCell => Some(NodeType::TableCell),
        _ => None,
    }
}
