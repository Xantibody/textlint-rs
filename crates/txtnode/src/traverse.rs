use crate::node::TxtNode;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VisitorOption {
    Continue,
    Break,
    Skip,
}

pub trait Visitor {
    fn enter(&mut self, node: &TxtNode, parent: Option<&TxtNode>) -> VisitorOption;
    fn leave(&mut self, node: &TxtNode, parent: Option<&TxtNode>) -> VisitorOption;
}

struct WorkItem<'a> {
    node: &'a TxtNode,
    parent: Option<&'a TxtNode>,
    is_leave: bool,
}

pub fn traverse<V: Visitor>(root: &TxtNode, visitor: &mut V) {
    let mut stack: Vec<WorkItem> = vec![WorkItem {
        node: root,
        parent: None,
        is_leave: false,
    }];

    while let Some(item) = stack.pop() {
        if item.is_leave {
            let result = visitor.leave(item.node, item.parent);
            if result == VisitorOption::Break {
                return;
            }
            continue;
        }

        let result = visitor.enter(item.node, item.parent);
        match result {
            VisitorOption::Break => return,
            VisitorOption::Skip => {
                // Push leave for this node but skip children
                stack.push(WorkItem {
                    node: item.node,
                    parent: item.parent,
                    is_leave: true,
                });
            }
            VisitorOption::Continue => {
                // Push leave for this node
                stack.push(WorkItem {
                    node: item.node,
                    parent: item.parent,
                    is_leave: true,
                });
                // Push children in reverse order so first child is processed first
                if let Some(children) = item.node.children() {
                    for child in children.iter().rev() {
                        stack.push(WorkItem {
                            node: child,
                            parent: Some(item.node),
                            is_leave: false,
                        });
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::node::NodeData;
    use crate::position::{Location, Position};

    fn pos(line: usize, col: usize) -> Position {
        Position { line, column: col }
    }

    fn loc(sl: usize, sc: usize, el: usize, ec: usize) -> Location {
        Location {
            start: pos(sl, sc),
            end: pos(el, ec),
        }
    }

    fn node_data(raw: &str, range: [usize; 2]) -> NodeData {
        NodeData {
            loc: loc(1, 0, 1, raw.len()),
            range,
            raw: raw.to_string(),
        }
    }

    fn sample_tree() -> TxtNode {
        TxtNode::Document {
            data: node_data("Hello World", [0, 11]),
            children: vec![TxtNode::Paragraph {
                data: node_data("Hello World", [0, 11]),
                children: vec![TxtNode::Str {
                    data: node_data("Hello World", [0, 11]),
                    value: "Hello World".to_string(),
                }],
            }],
        }
    }

    struct RecordingVisitor {
        events: Vec<(String, String)>,
    }

    impl RecordingVisitor {
        fn new() -> Self {
            Self { events: vec![] }
        }
    }

    impl Visitor for RecordingVisitor {
        fn enter(&mut self, node: &TxtNode, _parent: Option<&TxtNode>) -> VisitorOption {
            self.events
                .push(("enter".to_string(), format!("{:?}", node.node_type())));
            VisitorOption::Continue
        }

        fn leave(&mut self, node: &TxtNode, _parent: Option<&TxtNode>) -> VisitorOption {
            self.events
                .push(("leave".to_string(), format!("{:?}", node.node_type())));
            VisitorOption::Continue
        }
    }

    #[test]
    fn test_tree_construction_and_accessors() {
        let tree = sample_tree();
        assert_eq!(tree.node_type(), crate::NodeType::Document);
        let children = tree.children().unwrap();
        assert_eq!(children.len(), 1);
        assert_eq!(children[0].node_type(), crate::NodeType::Paragraph);
        let inner = children[0].children().unwrap();
        assert_eq!(inner.len(), 1);
        assert_eq!(inner[0].node_type(), crate::NodeType::Str);
        assert!(inner[0].children().is_none());
    }

    #[test]
    fn test_depth_first_traversal_order() {
        let tree = sample_tree();
        let mut visitor = RecordingVisitor::new();
        traverse(&tree, &mut visitor);

        let expected = vec![
            ("enter", "Document"),
            ("enter", "Paragraph"),
            ("enter", "Str"),
            ("leave", "Str"),
            ("leave", "Paragraph"),
            ("leave", "Document"),
        ];

        let actual: Vec<(&str, &str)> = visitor
            .events
            .iter()
            .map(|(a, b)| (a.as_str(), b.as_str()))
            .collect();
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_break_stops_traversal() {
        let tree = sample_tree();

        struct BreakOnParagraph {
            events: Vec<String>,
        }
        impl Visitor for BreakOnParagraph {
            fn enter(&mut self, node: &TxtNode, _parent: Option<&TxtNode>) -> VisitorOption {
                self.events.push(format!("enter {:?}", node.node_type()));
                if node.node_type() == crate::NodeType::Paragraph {
                    return VisitorOption::Break;
                }
                VisitorOption::Continue
            }
            fn leave(&mut self, node: &TxtNode, _parent: Option<&TxtNode>) -> VisitorOption {
                self.events.push(format!("leave {:?}", node.node_type()));
                VisitorOption::Continue
            }
        }

        let mut v = BreakOnParagraph { events: vec![] };
        traverse(&tree, &mut v);
        assert_eq!(v.events, vec!["enter Document", "enter Paragraph"]);
    }

    #[test]
    fn test_skip_skips_children() {
        let tree = sample_tree();

        struct SkipParagraph {
            events: Vec<String>,
        }
        impl Visitor for SkipParagraph {
            fn enter(&mut self, node: &TxtNode, _parent: Option<&TxtNode>) -> VisitorOption {
                self.events.push(format!("enter {:?}", node.node_type()));
                if node.node_type() == crate::NodeType::Paragraph {
                    return VisitorOption::Skip;
                }
                VisitorOption::Continue
            }
            fn leave(&mut self, node: &TxtNode, _parent: Option<&TxtNode>) -> VisitorOption {
                self.events.push(format!("leave {:?}", node.node_type()));
                VisitorOption::Continue
            }
        }

        let mut v = SkipParagraph { events: vec![] };
        traverse(&tree, &mut v);
        // Str should not appear, but Paragraph leave should
        assert_eq!(
            v.events,
            vec![
                "enter Document",
                "enter Paragraph",
                "leave Paragraph",
                "leave Document",
            ]
        );
    }

    #[test]
    fn test_json_roundtrip() {
        let tree = sample_tree();
        let json = serde_json::to_string(&tree).unwrap();
        let deserialized: TxtNode = serde_json::from_str(&json).unwrap();
        assert_eq!(tree, deserialized);
    }
}
