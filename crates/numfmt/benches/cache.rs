//! Ten thousand cells sharing one format code parse it once.
//!
//! Prints the cached and uncached timings side by side, and fails (a non-zero exit, the same
//! way `crates/model/benches/cells.rs` does) if the cache ever parses the shared code more than
//! once or if sharing it turns out not to be faster than parsing it every time -- a cache that
//! regressed to that would be worse than no cache, carrying its bookkeeping cost for nothing.

use std::hint::black_box;
use std::time::Instant;
use vietcell_numfmt::{Cache, Format};

const CELLS: usize = 10_000;
const CODE: &str = "#,##0.00\" ₫\"";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut cache = Cache::new();
    let start = Instant::now();
    for _ in 0..CELLS {
        // A fresh `String` each time, not the same borrow reused, so the measurement cannot be
        // cheating on pointer identity rather than on the cache.
        let code = CODE.to_owned();
        black_box(cache.get(&code)?);
    }
    let cached_us = start.elapsed().as_micros();

    if cache.parses() != 1 {
        return Err(format!(
            "{CELLS} cells sharing one code parsed it {} times, not once",
            cache.parses()
        )
        .into());
    }

    let start = Instant::now();
    for _ in 0..CELLS {
        black_box(Format::parse(CODE)?);
    }
    let uncached_us = start.elapsed().as_micros();

    println!(
        "reference_os={} cells={CELLS} cached_total_us={cached_us} uncached_total_us={uncached_us} \
         speedup={:.1}x",
        std::env::consts::OS,
        uncached_us as f64 / cached_us.max(1) as f64,
    );

    if cached_us >= uncached_us {
        return Err(format!(
            "caching {CELLS} shared lookups took {cached_us}us, no faster than parsing every \
             one of them at {uncached_us}us",
        )
        .into());
    }

    Ok(())
}
