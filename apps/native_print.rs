//! Shared binary-layer adapter over the pinned craft-print spooler used by GridCraft.
//! UI/framework features are disabled. No native API type enters the engine.
use vietcell_engine::{
    Session,
    print_hook::{Duplex, PrintJob, PrintService, Printer},
};
#[derive(Debug)]
struct NativePrint;
impl PrintService for NativePrint {
    fn printers(&self) -> Result<Vec<Printer>, String> {
        Ok(craft_print::printers()
            .into_iter()
            .map(|p| Printer {
                name: p.name,
                is_default: p.default,
            })
            .collect())
    }
    fn submit(&self, pdf: &[u8], job: &PrintJob) -> Result<String, String> {
        let options = craft_print::Job {
            printer: job.printer.clone(),
            copies: job.copies,
            title: job.title.clone(),
            grayscale: job.monochrome,
            grey_pages: job.monochrome,
            duplex: match job.duplex {
                Duplex::PrinterDefault => None,
                Duplex::Off => Some(craft_print::Duplex::Off),
                Duplex::LongEdge => Some(craft_print::Duplex::LongEdge),
                Duplex::ShortEdge => Some(craft_print::Duplex::ShortEdge),
            },
            ..Default::default()
        };
        craft_print::submit(pdf, &options).map_err(|e| e.to_string())
    }
}
pub fn install(session: Session) -> Session {
    session.with_print_service(std::sync::Arc::new(NativePrint))
}
