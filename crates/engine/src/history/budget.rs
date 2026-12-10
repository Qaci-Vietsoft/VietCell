//! History retention defaults. A newest step survives either limit, even a zero limit.

pub const DEFAULT_HISTORY_STEPS: usize = 1_000;
pub const DEFAULT_HISTORY_BYTES: usize = 256 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HistoryBudget {
    pub steps: usize,
    pub bytes: usize,
}

impl Default for HistoryBudget {
    fn default() -> Self {
        Self {
            steps: DEFAULT_HISTORY_STEPS,
            bytes: DEFAULT_HISTORY_BYTES,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn documented_budgets_match_the_actual_constants() {
        let doc = include_str!("../../../../docs/history.md");
        assert!(doc.contains(&format!(
            "| `DEFAULT_HISTORY_STEPS` | {DEFAULT_HISTORY_STEPS} |"
        )));
        assert!(doc.contains(&format!(
            "| `DEFAULT_HISTORY_BYTES` | {DEFAULT_HISTORY_BYTES} |"
        )));
    }
}
