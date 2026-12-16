# Tasks

## 1. analysis/what-if — Forecast Sheet

- [x] 1.1 Confirm `analysis.forecastSheet` already implements the linear trend, optional additive
      seasonality and confidence interval in `crates/engine/src/cmd/collab_extra.rs`, already
      covered by `crates/engine/tests/forecast_sheet_scenarios.rs`'s existing trend,
      too-short-history and season-length-zero scenarios. No code change needed for these parts.
- [x] 1.2 Add `scenario_out_of_range_inputs_are_rejected` to
      `crates/engine/tests/forecast_sheet_scenarios.rs`: assert `analysis.forecastSheet` fails,
      naming the offending input, for periods outside 1-1000, confidence outside the open
      interval (0, 1), and season length outside 0-366 (the validation already exists in
      `forecast_sheet`; this only adds the missing test). Verify:
      `cargo test -p vietcell-engine --test forecast_sheet_scenarios`.

## 2. io/print-layout — Sheet background image

- [x] 2.1 Confirm `page.setBackground` / `page.clearBackground` already implement the size limit,
      format check, and print/PDF exclusion (`crates/engine/src/cmd/print.rs`), already covered by
      `crates/engine/tests/printing.rs::background_image_never_reaches_pagination_or_pdf_output`.
      No code change needed. Verify: `cargo test -p vietcell-engine --test printing`.

## 3. analysis/pivot-tables — Recommended PivotTables

- [x] 3.1 Confirm `pivot.recommend` already implements the deterministic row/value heuristic and
      explains its choice (`crates/engine/src/cmd/pivot.rs::pivot_recommend`), already covered by
      `crates/engine/tests/pivot_scenarios.rs` (determinism and explanation scenarios). No code
      change needed. Verify: `cargo test -p vietcell-engine --test pivot_scenarios`.

## 4. model/visual-objects — Smart chips

- [x] 4.1 Add `scenario_insert_smart_chip_of_each_supported_kind` to
      `crates/engine/tests/visual_objects_scenarios.rs`: insert a chip for each of person, file,
      date, place, stock, currency with a non-empty label, and assert each succeeds and is stored
      as a visual object carrying that kind and label.
- [x] 4.2 Add `scenario_unsupported_chip_kind_is_rejected` to the same file: attempt
      `object.insertSmartChip` with a kind outside the supported set and assert the command fails
      naming the unsupported kind, with no chip added.
- [x] 4.3 Add `scenario_empty_chip_label_is_rejected` to the same file: attempt
      `object.insertSmartChip` with a supported kind and an empty/whitespace-only label and assert
      the command fails naming the empty label, with no chip added.
- [x] 4.4 Verify: `cargo test -p vietcell-engine --test visual_objects_scenarios`.

## 5. Workspace-wide verification

- [x] 5.1 `cargo check --workspace` clean.
- [x] 5.2 `cargo clippy --workspace --all-targets -- -D warnings` clean.
- [x] 5.3 `cargo fmt --all -- --check` clean.
- [x] 5.4 `openspec validate close-feature-matrix-quick-wins-2 --strict` passes.

## Workflow follow-up

- Update `docs/feature-matrix.md`'s TT column and `docs/process/wbs.csv`'s evidence for CEL-07.7
  (Forecast Sheet), CEL-05.1 (Background), CEL-03.1 (Recommended PivotTables) and CEL-04.2 (Smart
  chips) once this change is reviewed, noting that only Smart chips needed a genuinely new test —
  the other three only needed spec text, matching the pattern of the prior
  `close-feature-matrix-quick-wins` change.
- Archive the change after human review per `docs/quy-trinh/` and `docs/process/README.md`.
