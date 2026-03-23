use txtnode::{traverse, NodeType, TxtNode, Visitor, VisitorOption};

use crate::message::TextlintMessage;
use crate::message_process::{filter_messages, sort_messages};
use crate::rule::{NodeHandler, RuleContext, TextlintRule};
use crate::severity::SeverityLevel;
use crate::source_code::TextlintSourceCode;
use crate::source_location::SourceLocation;

struct LintVisitor<'a> {
    handlers: Vec<(NodeType, NodeHandler<'a>)>,
}

impl<'a> Visitor for LintVisitor<'a> {
    fn enter(&mut self, node: &TxtNode, _parent: Option<&TxtNode>) -> VisitorOption {
        let node_type = node.node_type();
        for (nt, handler) in &mut self.handlers {
            if *nt == node_type {
                handler(node);
            }
        }
        VisitorOption::Continue
    }

    fn leave(&mut self, _node: &TxtNode, _parent: Option<&TxtNode>) -> VisitorOption {
        VisitorOption::Continue
    }
}

pub fn lint(
    source_code: &TextlintSourceCode,
    rules: &[(
        Box<dyn TextlintRule>,
        SeverityLevel,
        Option<serde_json::Value>,
    )],
) -> Vec<TextlintMessage> {
    let source_location = SourceLocation::new(&source_code.text);

    let mut all_messages = Vec::new();

    // contexts must be declared before all_handlers so it outlives the handlers
    let contexts: Vec<RuleContext> = rules
        .iter()
        .map(|(rule, severity, _)| {
            RuleContext::new(
                rule.meta().id.clone(),
                *severity,
                source_code,
                &source_location,
            )
        })
        .collect();

    let mut all_handlers: Vec<(NodeType, NodeHandler)> = Vec::new();
    for (i, (rule, _, options)) in rules.iter().enumerate() {
        let node_handlers = rule.create(&contexts[i], options.as_ref());
        all_handlers.extend(node_handlers.into_inner());
    }

    // Single traversal with all handlers
    let mut visitor = LintVisitor {
        handlers: all_handlers,
    };
    traverse(&source_code.ast, &mut visitor);

    // Collect messages from all contexts
    for ctx in &contexts {
        all_messages.extend(ctx.take_messages());
    }

    all_messages = filter_messages(all_messages);
    sort_messages(&mut all_messages);
    all_messages
}
