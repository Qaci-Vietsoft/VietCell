use vietcell_core::addr::CellAddr;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UsedRange {
    pub top: u32,
    pub left: u32,
    pub bottom: u32,
    pub right: u32,
}
impl UsedRange {
    pub(crate) fn include(&mut self, address: CellAddr) {
        self.top = self.top.min(address.row());
        self.bottom = self.bottom.max(address.row());
        self.left = self.left.min(address.column());
        self.right = self.right.max(address.column());
    }
    pub fn contains(&self, address: CellAddr) -> bool {
        (self.top..=self.bottom).contains(&address.row())
            && (self.left..=self.right).contains(&address.column())
    }
}
