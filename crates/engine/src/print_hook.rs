//! Native spoolers are application adapters. The engine owns only requests and commands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Printer {
    pub name: String,
    pub is_default: bool,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Duplex {
    #[default]
    PrinterDefault,
    Off,
    LongEdge,
    ShortEdge,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrintJob {
    pub printer: Option<String>,
    pub copies: u32,
    pub duplex: Duplex,
    pub monochrome: bool,
    pub title: String,
}
pub trait PrintService: std::fmt::Debug + Send + Sync {
    fn printers(&self) -> Result<Vec<Printer>, String>;
    /// Returns only after the operating-system spooler has accepted or refused the job.
    /// Its receipt is not evidence that paper has physically emerged from the printer.
    fn submit(&self, pdf: &[u8], job: &PrintJob) -> Result<String, String>;
}
