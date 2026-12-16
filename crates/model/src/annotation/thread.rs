//! Threaded comment support: a cell may have a thread of replies.

/// One entry in a comment thread.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommentEntry {
    pub author: String,
    /// ISO 8601 timestamp string, e.g. `"2024-03-15T10:30:00"`.
    pub timestamp: String,
    pub text: String,
    pub resolved: bool,
}

impl CommentEntry {
    pub fn new(
        author: impl Into<String>,
        timestamp: impl Into<String>,
        text: impl Into<String>,
    ) -> Self {
        Self {
            author: author.into(),
            timestamp: timestamp.into(),
            text: text.into(),
            resolved: false,
        }
    }
}

/// A thread of comments attached to one cell.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CommentThread {
    pub entries: Vec<CommentEntry>,
}

impl CommentThread {
    /// Whether the whole thread is considered resolved (all entries resolved).
    pub fn is_resolved(&self) -> bool {
        !self.entries.is_empty() && self.entries.iter().all(|e| e.resolved)
    }

    /// Add a new reply.
    pub fn add(&mut self, entry: CommentEntry) {
        self.entries.push(entry);
    }

    /// Mark all entries resolved.
    pub fn resolve_all(&mut self) {
        for entry in &mut self.entries {
            entry.resolved = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entries_are_in_insertion_order() {
        let mut thread = CommentThread::default();
        thread.add(CommentEntry::new("Alice", "2024-01-01", "First"));
        thread.add(CommentEntry::new("Bob", "2024-01-02", "Second"));
        assert_eq!(thread.entries.len(), 2);
        assert_eq!(
            thread.entries.first().map(|e| e.author.as_str()),
            Some("Alice")
        );
        assert_eq!(
            thread.entries.get(1).map(|e| e.author.as_str()),
            Some("Bob")
        );
    }

    #[test]
    fn unresolved_thread_is_not_resolved() {
        let mut thread = CommentThread::default();
        thread.add(CommentEntry::new("Alice", "", "text"));
        assert!(!thread.is_resolved());
    }

    #[test]
    fn all_resolved_means_resolved() {
        let mut thread = CommentThread::default();
        thread.add(CommentEntry::new("Alice", "", "text"));
        thread.resolve_all();
        assert!(thread.is_resolved());
    }

    #[test]
    fn empty_thread_is_not_resolved() {
        assert!(!CommentThread::default().is_resolved());
    }
}
