use txtnode::TxtNode;

pub struct TextlintSourceCode {
    pub text: String,
    pub ast: TxtNode,
    pub file_path: Option<String>,
    pub ext: String,
    pub has_bom: bool,
}

impl TextlintSourceCode {
    pub fn new(text: String, ast: TxtNode, file_path: Option<String>, ext: String) -> Self {
        let has_bom = text.starts_with('\u{FEFF}');
        Self {
            text,
            ast,
            file_path,
            ext,
            has_bom,
        }
    }

    pub fn get_source(&self, range: Option<[usize; 2]>) -> &str {
        match range {
            Some([start, end]) => &self.text[start..end],
            None => &self.text,
        }
    }
}
