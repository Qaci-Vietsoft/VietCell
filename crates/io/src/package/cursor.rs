//! Observe byte positions without filesystem access or unsafe code.
use std::{
    cell::Cell,
    io::{self, Cursor, Read, Seek, SeekFrom},
    rc::Rc,
};
pub(crate) struct TrackedCursor<'a> {
    inner: Cursor<&'a [u8]>,
    position: Rc<Cell<u64>>,
}
impl<'a> TrackedCursor<'a> {
    pub fn new(bytes: &'a [u8], position: Rc<Cell<u64>>) -> Self {
        Self {
            inner: Cursor::new(bytes),
            position,
        }
    }
}
impl Read for TrackedCursor<'_> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let result = self.inner.read(buffer);
        self.position.set(self.inner.position());
        result
    }
}
impl Seek for TrackedCursor<'_> {
    fn seek(&mut self, from: SeekFrom) -> io::Result<u64> {
        let result = self.inner.seek(from);
        self.position.set(self.inner.position());
        result
    }
}
