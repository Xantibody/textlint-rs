use source_code_fixer::FixCommand;
use txtnode::TxtNode;

pub struct FixCommandGenerator;

impl FixCommandGenerator {
    pub fn insert_text_before(node: &TxtNode, text: &str) -> FixCommand {
        let range = node.data().range;
        FixCommand {
            range: [range[0], range[0]],
            text: text.to_string(),
        }
    }

    pub fn insert_text_after(node: &TxtNode, text: &str) -> FixCommand {
        let range = node.data().range;
        FixCommand {
            range: [range[1], range[1]],
            text: text.to_string(),
        }
    }

    pub fn replace_text(node: &TxtNode, text: &str) -> FixCommand {
        let range = node.data().range;
        FixCommand {
            range,
            text: text.to_string(),
        }
    }

    pub fn remove(node: &TxtNode) -> FixCommand {
        let range = node.data().range;
        FixCommand {
            range,
            text: String::new(),
        }
    }

    pub fn insert_text_before_range(range: [usize; 2], text: &str) -> FixCommand {
        FixCommand {
            range: [range[0], range[0]],
            text: text.to_string(),
        }
    }

    pub fn insert_text_after_range(range: [usize; 2], text: &str) -> FixCommand {
        FixCommand {
            range: [range[1], range[1]],
            text: text.to_string(),
        }
    }

    pub fn replace_text_range(range: [usize; 2], text: &str) -> FixCommand {
        FixCommand {
            range,
            text: text.to_string(),
        }
    }

    pub fn remove_range(range: [usize; 2]) -> FixCommand {
        FixCommand {
            range,
            text: String::new(),
        }
    }
}
