//! A model-owned document behind a copy-on-write handle. Foundation owns no cell store.

use std::{any::Any, fmt::Debug, sync::Arc};

/// A content type supplies a conservative estimate of the data retained by its snapshot.
/// This is a history-retention estimate, not a measurement of process memory.
pub trait RetainedSize {
    fn retained_bytes(&self) -> usize;
}

/// The model plugs its document into this interface; test fixtures can do the same without
/// pretending a spreadsheet store, formula parser or file format already exists.
pub trait Content: Debug + Send + Sync {
    fn fork(&self) -> Arc<dyn Content>;
    fn retained_bytes(&self) -> usize;
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
    fn same_content(&self, other: &dyn Content) -> bool;
}

impl<T: Clone + PartialEq + Debug + RetainedSize + Send + Sync + 'static> Content for T {
    fn fork(&self) -> Arc<dyn Content> {
        Arc::new(self.clone())
    }
    fn retained_bytes(&self) -> usize {
        RetainedSize::retained_bytes(self)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
    fn same_content(&self, other: &dyn Content) -> bool {
        other.as_any().downcast_ref::<T>() == Some(self)
    }
}

pub(crate) fn make_mut(content: &mut Arc<dyn Content>) -> Option<&mut dyn Content> {
    // All snapshot handles are strong; no Weak handle is exposed. A shared handle is forked
    // before it becomes mutable, so rollback cannot observe a half-mutated snapshot.
    if Arc::strong_count(content) != 1 || Arc::weak_count(content) != 0 {
        *content = content.fork();
    }
    match Arc::get_mut(content) {
        Some(value) => Some(value),
        None => None,
    }
}
