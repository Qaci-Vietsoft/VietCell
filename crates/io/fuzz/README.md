# Package mutation smoke target

`cargo test -p vietcell-io --test fuzz_package -- --nocapture` runs on stable Rust on Windows
and in the ordinary workspace CI gate. It validates thirteen control cases, then runs 256 bounded,
deterministic mutations by default. This is mutation smoke fuzzing, not a coverage-guided
libFuzzer campaign or proof of complete format conformance.

The corpus includes original Strict/Transitional workbooks, truncated ZIP data, a cyclic root
relationship, a workbook part labelled with the wrong XML root, a 64 KiB name attribute,
enormous declared dimensions, an enormous actual cell rectangle, deep XML, recursive entities,
shared-text fan-out, shared-formula fan-out and XML truncated inside Vietnamese text.
Expansion cases are refused by the text budget
before the dense import reader runs.
The declared-dimension case must retain fewer than 100 actual cells. Hostile corpus provenance,
licensing, expected outcomes and SHA-256 values are recorded in `corpus/manifest.json`; no external
workbook was copied. The two normal control files have their own round-trip manifest under tests.

On PowerShell, run a larger reproducible campaign with:

```powershell
$env:VIETCELL_PACKAGE_FUZZ_CASES = '10000'
$env:VIETCELL_PACKAGE_FUZZ_SEED = '20261212'
cargo test -p vietcell-io --test fuzz_package -- --nocapture
```

Replay uses the same seed, budget and source revision. A failure identifies its mutation index
and control filename. Every mutated buffer stays below 128 KiB. Increasing the case budget
does not increase per-case input size. The extended campaign is an additional local check;
normal CI always runs the default budget unless explicitly configured otherwise.

The pinned GridCraft command-sequence fuzz test was reviewed for reproducible-budget design;
this package mutator and its corpus are local code, with no copied generator implementation.
