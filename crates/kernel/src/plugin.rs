use thiserror::Error;
use txtnode::TxtNode;

#[derive(Debug, Error)]
pub enum PluginError {
    #[error("parse error: {0}")]
    ParseError(String),
}

pub trait TextlintPlugin: Send + Sync {
    fn supported_extensions(&self) -> &[&str];
    fn parse(&self, text: &str, file_path: Option<&str>) -> Result<TxtNode, PluginError>;
}
