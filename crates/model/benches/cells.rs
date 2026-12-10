use std::{hint::black_box, time::Instant};
use vietcell_core::{addr::CellAddr, value::Value};
use vietcell_model::cells::{Cell, SheetCells, UsedRange};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut sheet = SheetCells::default();
    let fill = Instant::now();
    for row in 1..=1000 {
        for col in 1..=1000 {
            sheet.set(
                CellAddr::new(row, col)?,
                Cell::value(Value::Number(f64::from(row * 1000 + col))),
            )?;
        }
    }
    println!(
        "reference_os={} logical_cores={} cells={} bands={} estimated_content_bytes={} populate_ms={}",
        std::env::consts::OS,
        std::thread::available_parallelism().map_or(1, |n| n.get()),
        sheet.len(),
        sheet.band_count(),
        sheet.estimated_bytes(),
        fill.elapsed().as_millis()
    );
    let start = Instant::now();
    for _ in 0..100_000 {
        black_box(sheet.snapshot());
    }
    println!(
        "snapshot_ns={} copied_cell_bytes=0",
        start.elapsed().as_nanos() / 100_000
    );
    let start = Instant::now();
    let mut copied = 0;
    for i in 0..20 {
        let mut fork = sheet.snapshot();
        let stats = fork.set(
            CellAddr::new(1, 1)?,
            Cell::value(Value::Number(-f64::from(i) - 1.0)),
        )?;
        copied += stats.copied_bands;
        if fork.shared_bands_with(&sheet) + 1 != sheet.band_count() {
            return Err("edit copied more than one band".into());
        }
        black_box(fork);
    }
    println!(
        "one_cell_edit_after_snapshot_us={} copied_bands_per_edit={}",
        start.elapsed().as_micros() / 20,
        copied / 20
    );
    let mut bulk = sheet.snapshot();
    let start = Instant::now();
    let entries = (1..=64).flat_map(|row| {
        (1..=100).filter_map(move |col| {
            CellAddr::new(row, col)
                .ok()
                .map(|a| (a, Cell::value(Value::Number(-1.0))))
        })
    });
    let stats = bulk.write_batch(entries)?;
    println!(
        "bulk_one_band_us={} written_cells=6400 copied_bands={}",
        start.elapsed().as_micros(),
        stats.copied_bands
    );
    let start = Instant::now();
    let viewport = UsedRange {
        top: 100,
        bottom: 140,
        left: 10,
        right: 50,
    };
    for _ in 0..100 {
        black_box(sheet.visible(viewport).count());
    }
    println!(
        "visible_window_us={} visible_cells={}",
        start.elapsed().as_micros() / 100,
        sheet.visible(viewport).count()
    );
    Ok(())
}
