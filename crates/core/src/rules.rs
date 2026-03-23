pub mod no_todo;

use kernel::TextlintRule;

pub fn get_builtin_rule(name: &str) -> Option<Box<dyn TextlintRule>> {
    match name {
        "no-todo" => Some(Box::new(no_todo::NoTodoRule)),
        _ => None,
    }
}
