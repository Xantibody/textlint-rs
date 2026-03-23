use kernel::{NodeHandlers, RuleContext, RuleMeta, TextlintRule};
use txtnode::NodeType;

pub struct NoTodoRule;

impl TextlintRule for NoTodoRule {
    fn meta(&self) -> RuleMeta {
        RuleMeta {
            id: "no-todo".to_string(),
            description: "Disallow TODO and FIXME comments".to_string(),
            fixable: false,
        }
    }

    fn create<'a>(
        &self,
        ctx: &'a RuleContext<'a>,
        _options: Option<&serde_json::Value>,
    ) -> NodeHandlers<'a> {
        NodeHandlers::new().on(NodeType::Str, move |node| {
            if let txtnode::TxtNode::Str { value, .. } = node {
                for keyword in &["TODO", "FIXME"] {
                    if let Some(idx) = value.find(keyword) {
                        let node_start = node.data().range[0];
                        let match_start = node_start + idx;
                        let match_end = match_start + keyword.len();
                        ctx.report_at([match_start, match_end], format!("Found {keyword}"), None);
                    }
                }
            }
        })
    }
}
