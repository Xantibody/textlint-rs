use serde::{Deserialize, Serialize};

use crate::node_type::NodeType;
use crate::position::{Location, Range};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NodeData {
    pub loc: Location,
    pub range: Range,
    pub raw: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum TxtNode {
    Document {
        #[serde(flatten)]
        data: NodeData,
        children: Vec<TxtNode>,
    },
    Paragraph {
        #[serde(flatten)]
        data: NodeData,
        children: Vec<TxtNode>,
    },
    BlockQuote {
        #[serde(flatten)]
        data: NodeData,
        children: Vec<TxtNode>,
    },
    ListItem {
        #[serde(flatten)]
        data: NodeData,
        children: Vec<TxtNode>,
    },
    List {
        #[serde(flatten)]
        data: NodeData,
        children: Vec<TxtNode>,
    },
    Header {
        #[serde(flatten)]
        data: NodeData,
        children: Vec<TxtNode>,
        depth: u8,
    },
    CodeBlock {
        #[serde(flatten)]
        data: NodeData,
        value: String,
        lang: Option<String>,
    },
    HorizontalRule {
        #[serde(flatten)]
        data: NodeData,
    },
    Comment {
        #[serde(flatten)]
        data: NodeData,
        value: String,
    },
    Html {
        #[serde(flatten)]
        data: NodeData,
        value: String,
    },
    Str {
        #[serde(flatten)]
        data: NodeData,
        value: String,
    },
    Break {
        #[serde(flatten)]
        data: NodeData,
    },
    Emphasis {
        #[serde(flatten)]
        data: NodeData,
        children: Vec<TxtNode>,
    },
    Strong {
        #[serde(flatten)]
        data: NodeData,
        children: Vec<TxtNode>,
    },
    Delete {
        #[serde(flatten)]
        data: NodeData,
        children: Vec<TxtNode>,
    },
    Link {
        #[serde(flatten)]
        data: NodeData,
        children: Vec<TxtNode>,
        url: String,
        title: Option<String>,
    },
    LinkReference {
        #[serde(flatten)]
        data: NodeData,
        children: Vec<TxtNode>,
        identifier: String,
        label: Option<String>,
        reference_type: String,
    },
    Image {
        #[serde(flatten)]
        data: NodeData,
        url: String,
        title: Option<String>,
        alt: Option<String>,
    },
    ImageReference {
        #[serde(flatten)]
        data: NodeData,
        identifier: String,
        label: Option<String>,
        alt: Option<String>,
        reference_type: String,
    },
    Definition {
        #[serde(flatten)]
        data: NodeData,
        identifier: String,
        url: String,
        title: Option<String>,
    },
    Code {
        #[serde(flatten)]
        data: NodeData,
        value: String,
    },
    Table {
        #[serde(flatten)]
        data: NodeData,
        children: Vec<TxtNode>,
    },
    TableRow {
        #[serde(flatten)]
        data: NodeData,
        children: Vec<TxtNode>,
    },
    TableCell {
        #[serde(flatten)]
        data: NodeData,
        children: Vec<TxtNode>,
    },
}

impl TxtNode {
    pub fn node_type(&self) -> NodeType {
        match self {
            TxtNode::Document { .. } => NodeType::Document,
            TxtNode::Paragraph { .. } => NodeType::Paragraph,
            TxtNode::BlockQuote { .. } => NodeType::BlockQuote,
            TxtNode::ListItem { .. } => NodeType::ListItem,
            TxtNode::List { .. } => NodeType::List,
            TxtNode::Header { .. } => NodeType::Header,
            TxtNode::CodeBlock { .. } => NodeType::CodeBlock,
            TxtNode::HorizontalRule { .. } => NodeType::HorizontalRule,
            TxtNode::Comment { .. } => NodeType::Comment,
            TxtNode::Html { .. } => NodeType::Html,
            TxtNode::Str { .. } => NodeType::Str,
            TxtNode::Break { .. } => NodeType::Break,
            TxtNode::Emphasis { .. } => NodeType::Emphasis,
            TxtNode::Strong { .. } => NodeType::Strong,
            TxtNode::Delete { .. } => NodeType::Delete,
            TxtNode::Link { .. } => NodeType::Link,
            TxtNode::LinkReference { .. } => NodeType::LinkReference,
            TxtNode::Image { .. } => NodeType::Image,
            TxtNode::ImageReference { .. } => NodeType::ImageReference,
            TxtNode::Definition { .. } => NodeType::Definition,
            TxtNode::Code { .. } => NodeType::Code,
            TxtNode::Table { .. } => NodeType::Table,
            TxtNode::TableRow { .. } => NodeType::TableRow,
            TxtNode::TableCell { .. } => NodeType::TableCell,
        }
    }

    pub fn data(&self) -> &NodeData {
        match self {
            TxtNode::Document { data, .. }
            | TxtNode::Paragraph { data, .. }
            | TxtNode::BlockQuote { data, .. }
            | TxtNode::ListItem { data, .. }
            | TxtNode::List { data, .. }
            | TxtNode::Header { data, .. }
            | TxtNode::CodeBlock { data, .. }
            | TxtNode::HorizontalRule { data, .. }
            | TxtNode::Comment { data, .. }
            | TxtNode::Html { data, .. }
            | TxtNode::Str { data, .. }
            | TxtNode::Break { data, .. }
            | TxtNode::Emphasis { data, .. }
            | TxtNode::Strong { data, .. }
            | TxtNode::Delete { data, .. }
            | TxtNode::Link { data, .. }
            | TxtNode::LinkReference { data, .. }
            | TxtNode::Image { data, .. }
            | TxtNode::ImageReference { data, .. }
            | TxtNode::Definition { data, .. }
            | TxtNode::Code { data, .. }
            | TxtNode::Table { data, .. }
            | TxtNode::TableRow { data, .. }
            | TxtNode::TableCell { data, .. } => data,
        }
    }

    pub fn children(&self) -> Option<&[TxtNode]> {
        match self {
            TxtNode::Document { children, .. }
            | TxtNode::Paragraph { children, .. }
            | TxtNode::BlockQuote { children, .. }
            | TxtNode::ListItem { children, .. }
            | TxtNode::List { children, .. }
            | TxtNode::Header { children, .. }
            | TxtNode::Emphasis { children, .. }
            | TxtNode::Strong { children, .. }
            | TxtNode::Delete { children, .. }
            | TxtNode::Link { children, .. }
            | TxtNode::LinkReference { children, .. }
            | TxtNode::Table { children, .. }
            | TxtNode::TableRow { children, .. }
            | TxtNode::TableCell { children, .. } => Some(children),
            _ => None,
        }
    }
}
