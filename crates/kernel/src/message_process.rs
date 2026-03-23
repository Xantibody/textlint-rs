use crate::message::TextlintMessage;
use crate::severity::SeverityLevel;

pub fn sort_messages(messages: &mut [TextlintMessage]) {
    messages.sort_by(|a, b| {
        a.index
            .cmp(&b.index)
            .then_with(|| a.rule_id.cmp(&b.rule_id))
    });
}

pub fn filter_messages(messages: Vec<TextlintMessage>) -> Vec<TextlintMessage> {
    messages
        .into_iter()
        .filter(|m| m.severity != SeverityLevel::None)
        .collect()
}
