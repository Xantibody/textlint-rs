use serde::{Deserialize, Serialize};

const BOM: &str = "\u{FEFF}";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FixCommand {
    /// Byte offset range [start, end)
    pub range: [usize; 2],
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixerResult {
    pub fixed: bool,
    pub output: String,
    /// Indices of fixes that were applied
    pub applying_indices: Vec<usize>,
    /// Indices of fixes that were skipped due to overlap
    pub remaining_indices: Vec<usize>,
}

pub fn apply_fixes(text: &str, has_bom: bool, fixes: &[(usize, FixCommand)]) -> FixerResult {
    if fixes.is_empty() {
        return FixerResult {
            fixed: false,
            output: text.to_string(),
            applying_indices: vec![],
            remaining_indices: vec![],
        };
    }

    // Sort by range end descending, then by range start descending
    let mut sorted: Vec<(usize, &FixCommand)> = fixes.iter().map(|(i, f)| (*i, f)).collect();
    sorted.sort_by(|a, b| {
        b.1.range[1]
            .cmp(&a.1.range[1])
            .then_with(|| b.1.range[0].cmp(&a.1.range[0]))
    });

    let mut output = text.to_string();
    let mut applying_indices = Vec::new();
    let mut remaining_indices = Vec::new();
    let mut last_start = usize::MAX;

    for (idx, fix) in &sorted {
        // Skip overlapping fixes
        if fix.range[1] > last_start {
            remaining_indices.push(*idx);
            continue;
        }
        if fix.range[0] > output.len() || fix.range[1] > output.len() {
            remaining_indices.push(*idx);
            continue;
        }

        output.replace_range(fix.range[0]..fix.range[1], &fix.text);
        applying_indices.push(*idx);
        last_start = fix.range[0];
    }

    if has_bom && !output.starts_with(BOM) {
        output.insert_str(0, BOM);
    }

    FixerResult {
        fixed: !applying_indices.is_empty(),
        output,
        applying_indices,
        remaining_indices,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_no_fixes() {
        let result = apply_fixes("hello world", false, &[]);
        assert!(!result.fixed);
        assert_eq!(result.output, "hello world");
        assert!(result.applying_indices.is_empty());
        assert!(result.remaining_indices.is_empty());
    }

    #[test]
    fn test_single_fix() {
        let fixes = vec![(
            0,
            FixCommand {
                range: [0, 5],
                text: "Hi".to_string(),
            },
        )];
        let result = apply_fixes("hello world", false, &fixes);
        assert!(result.fixed);
        assert_eq!(result.output, "Hi world");
        assert_eq!(result.applying_indices, vec![0]);
    }

    #[test]
    fn test_multiple_non_overlapping_fixes() {
        let fixes = vec![
            (
                0,
                FixCommand {
                    range: [0, 5],
                    text: "Hi".to_string(),
                },
            ),
            (
                1,
                FixCommand {
                    range: [6, 11],
                    text: "earth".to_string(),
                },
            ),
        ];
        let result = apply_fixes("hello world", false, &fixes);
        assert!(result.fixed);
        assert_eq!(result.output, "Hi earth");
        assert_eq!(result.applying_indices.len(), 2);
        assert!(result.remaining_indices.is_empty());
    }

    #[test]
    fn test_overlapping_fixes_skip_later() {
        let fixes = vec![
            (
                0,
                FixCommand {
                    range: [0, 8],
                    text: "Hey".to_string(),
                },
            ),
            (
                1,
                FixCommand {
                    range: [3, 7],
                    text: "XX".to_string(),
                },
            ),
        ];
        let result = apply_fixes("hello world", false, &fixes);
        assert!(result.fixed);
        assert_eq!(result.output, "Heyrld");
        assert_eq!(result.applying_indices, vec![0]);
        assert_eq!(result.remaining_indices, vec![1]);
    }

    #[test]
    fn test_bom_preserved() {
        let text = "\u{FEFF}hello";
        let fixes = vec![(
            0,
            FixCommand {
                range: [3, 8], // BOM is 3 bytes in UTF-8
                text: "world".to_string(),
            },
        )];
        let result = apply_fixes(text, true, &fixes);
        assert!(result.fixed);
        assert!(result.output.starts_with(BOM));
        assert_eq!(result.output, "\u{FEFF}world");
    }
}
