use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum NodeType {
    Document,
    Paragraph,
    BlockQuote,
    ListItem,
    List,
    Header,
    CodeBlock,
    HorizontalRule,
    Comment,
    Html,
    Str,
    Break,
    Emphasis,
    Strong,
    Delete,
    Link,
    LinkReference,
    Image,
    ImageReference,
    Definition,
    Code,
    Table,
    TableRow,
    TableCell,
}
