#![cfg(test)]
//! Portable deterministic mutation smoke fuzzer. Budgets and seed are replayable on stable Rust.
mod support;
#[test]
fn bounded_package_mutations_open_with_warnings_or_refuse_without_panicking() {
    let cases = support::cases();
    for case in &cases {
        support::check(*case);
    }
    assert!(cases.iter().any(|c| c.expected == support::Expected::Opens));
    assert!(cases.iter().any(|c| c.expected == support::Expected::Error));
    let budget = std::env::var("VIETCELL_PACKAGE_FUZZ_CASES")
        .ok()
        .map(|v| v.parse::<usize>().unwrap())
        .unwrap_or(256);
    assert!((1..=1_000_000).contains(&budget));
    let seed = std::env::var("VIETCELL_PACKAGE_FUZZ_SEED")
        .ok()
        .map(|v| v.parse::<u64>().unwrap())
        .unwrap_or(20261212);
    let mut state = seed.max(1);
    let mut random = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let mut opened = 0usize;
    let mut refused = 0usize;
    for step in 0..budget {
        let case = cases.get(random() as usize % cases.len()).unwrap();
        let mut bytes = case.bytes.to_vec();
        match step % 5 {
            0 => {}
            1 => {
                let n = random() as usize % (bytes.len() + 1);
                bytes.truncate(n);
            }
            2 => {
                let at = random() as usize % bytes.len();
                if let Some(byte) = bytes.get_mut(at) {
                    *byte ^= (random() as u8).max(1);
                }
            }
            3 => {
                let at = random() as usize % bytes.len();
                let end = (at + 32).min(bytes.len());
                for byte in bytes.get_mut(at..end).unwrap() {
                    *byte = random() as u8;
                }
            }
            _ => {
                bytes.extend_from_slice(&random().to_le_bytes());
            }
        }
        assert!(bytes.len() < 128 * 1024);
        let result = std::panic::catch_unwind(|| vietcell_io::read_package(&bytes));
        assert!(
            result.is_ok(),
            "replay seed={seed}, case={step}, input={}",
            case.name
        );
        match result.unwrap() {
            Ok(read) => {
                opened += 1;
                assert!(
                    !read.warnings.is_empty(),
                    "mutated package opened without a coverage notice"
                );
            }
            Err(_) => refused += 1,
        }
    }
    eprintln!(
        "package mutation smoke: seed={seed}, cases={budget}, opened={opened}, refused={refused}"
    );
}
