use source_code_fixer::FixCommand;
use txtnode::{NodeType, TxtNode};

use crate::severity::SeverityLevel;
use crate::source_code::TextlintSourceCode;
use crate::source_location::SourceLocation;
use crate::TextlintMessage;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RuleMeta {
    pub id: String,
    pub description: String,
    pub fixable: bool,
}

pub struct RuleContext<'a> {
    pub rule_id: String,
    pub severity: SeverityLevel,
    pub source_code: &'a TextlintSourceCode,
    pub source_location: &'a SourceLocation,
    messages: std::cell::RefCell<Vec<TextlintMessage>>,
}

impl<'a> RuleContext<'a> {
    pub fn new(
        rule_id: String,
        severity: SeverityLevel,
        source_code: &'a TextlintSourceCode,
        source_location: &'a SourceLocation,
    ) -> Self {
        Self {
            rule_id,
            severity,
            source_code,
            source_location,
            messages: std::cell::RefCell::new(Vec::new()),
        }
    }

    pub fn report(&self, node: &TxtNode, message: String, fix: Option<FixCommand>) {
        let data = node.data();
        let loc = data.loc;
        self.messages.borrow_mut().push(TextlintMessage {
            rule_id: self.rule_id.clone(),
            message,
            index: data.range[0],
            line: loc.start.line,
            column: loc.start.column + 1, // output is 1-based column
            range: data.range,
            loc,
            severity: self.severity,
            fix,
        });
    }

    pub fn report_at(&self, range: [usize; 2], message: String, fix: Option<FixCommand>) {
        let loc = self.source_location.range_to_location(range);
        self.messages.borrow_mut().push(TextlintMessage {
            rule_id: self.rule_id.clone(),
            message,
            index: range[0],
            line: loc.start.line,
            column: loc.start.column + 1,
            range,
            loc,
            severity: self.severity,
            fix,
        });
    }

    pub fn get_source(&self, range: Option<[usize; 2]>) -> &str {
        self.source_code.get_source(range)
    }

    pub fn take_messages(&self) -> Vec<TextlintMessage> {
        self.messages.borrow_mut().drain(..).collect()
    }
}

pub type NodeHandler<'a> = Box<dyn FnMut(&TxtNode) + 'a>;

pub struct NodeHandlers<'a> {
    handlers: Vec<(NodeType, NodeHandler<'a>)>,
}

impl<'a> NodeHandlers<'a> {
    pub fn new() -> Self {
        Self {
            handlers: Vec::new(),
        }
    }

    pub fn on<F>(mut self, node_type: NodeType, handler: F) -> Self
    where
        F: FnMut(&TxtNode) + 'a,
    {
        self.handlers.push((node_type, Box::new(handler)));
        self
    }

    pub fn into_inner(self) -> Vec<(NodeType, NodeHandler<'a>)> {
        self.handlers
    }
}

impl<'a> Default for NodeHandlers<'a> {
    fn default() -> Self {
        Self::new()
    }
}

pub trait TextlintRule: Send + Sync {
    fn meta(&self) -> RuleMeta;
    fn create<'a>(
        &self,
        ctx: &'a RuleContext<'a>,
        options: Option<&serde_json::Value>,
    ) -> NodeHandlers<'a>;
}
