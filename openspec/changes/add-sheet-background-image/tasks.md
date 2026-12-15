# Tasks

## 1. Model and engine

- [x] 1.1 Add `background_image: Option<String>` to `Sheet` (`crates/model/src/sheet/mod.rs`),
      initialized to `None` in `Sheet::new`.
- [x] 1.2 Make `detect_image_format` `pub(crate)` in `crates/engine/src/cmd/visual_objects.rs`
      so `page.setBackground` can reuse the same PNG/JPEG/GIF sniffing `object.insertImage` uses.
- [x] 1.3 Add `page.setBackground` and `page.clearBackground` to
      `crates/engine/src/cmd/print.rs`, validating the file the same way `object.insertImage`
      does (readable, under 20 MB, recognised format).
- [x] 1.4 Add the five new `vi-VN` translations.
- [x] 1.5 Add `background_image_never_reaches_pagination_or_pdf_output` to
      `crates/engine/tests/printing.rs`: setting a background changes neither the computed
      `Pagination` nor the exported PDF's bytes, and clearing removes it. Verify:
      `cargo test -p vietcell-engine --test printing` (15/15 passing).

## 2. Interface

- [x] 2.1 Paint the background image tiled behind the grid in `crates/ui/src/grid.rs`, anchored
      to the sheet's own origin (so it scrolls with the content), reusing the existing
      per-texture cache pattern from object image rendering, bounded to at most 400 tiles per
      frame.
- [x] 2.2 Add a "Background" control (direct click opens the file picker; its dropdown offers
      Clear Background) to the Page Layout tab's "Page setup" group in
      `crates/ui/src/gridcraft/ribbon.rs`.
- [x] 2.3 Wire the file picker in `crates/ui/src/shell.rs`, reusing `Purpose::InsertImage`.
- [x] 2.4 Add the binding entries in `crates/ui/src/commands/bindings.rs`.
- [x] 2.5 Add `reaches_page_set_background` and `reaches_page_clear_background` to
      `crates/ui/tests/it/pagelayout.rs`. Verify:
      `cargo test -p vietcell-ui --test it pagelayout::` (4/4 passing).

## 3. Workspace-wide verification

- [x] 3.1 `cargo check --workspace` clean.
- [x] 3.2 `cargo xtask reachability` clean (226/243 reachable; both new commands bound and
      demonstrated).
- [x] 3.3 `cargo xtask lints` / `boundary` clean.
- [x] 3.4 `openspec validate add-sheet-background-image --strict` passes.

## Workflow follow-up

- Update `docs/feature-matrix.md` and `docs/process/wbs.csv` for CEL-05.1 once reviewed.
- Decide, in a future change, whether the background image should round-trip through XLSX save
  and open, and if so, where the bytes should live (an embedded part, versus the current
  path-reference-only storage).
- Archive the change after human review per `docs/quy-trinh/` and `docs/process/README.md`.
