# Proposal

## Why

`docs/feature-matrix.md` lists Page Layout's Background as the one missing item in an otherwise
complete row (CEL-05.1: Themes, Margins, Orientation, Size, Print Area, Breaks, Background,
Print Titles, Scale to Fit, Gridlines). No sheet-level background concept existed at all.

App: VietCell. CEL-05.1 (WBS 2.6 Page Layout — Background). PIC: HuyNV99. Nhánh đề nghị:
`add-sheet-background-image`.

## What Changes

- `Sheet` gains `background_image: Option<String>`, a path to a local image file — the same
  lightweight reference-by-path storage `object.insertImage` already uses, not embedded bytes.
- New commands `page.setBackground` (validates the file is a real PNG/JPEG/GIF under 20 MB,
  reusing `object.insertImage`'s own format sniffing) and `page.clearBackground`.
- The grid now tiles the image behind the cells, anchored to the sheet's own A1 origin so the
  tiling scrolls with the content rather than staying fixed on screen, matching Excel's own
  Background behaviour.
- Deliberately **not** part of `PrintSettings` and never read by `printing.rs` or PDF export:
  Excel's own Background is screen-only and never printed, and the implementation here never
  wires it into any print path, so it can't leak into a printed page or exported PDF.

Not **BREAKING**: a new optional field and two new commands.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `model/styles-and-formatting`: adds a requirement for a sheet-level, screen-only background
  image, alongside the sheet's existing tab colour as the nearest precedent for a simple
  per-sheet visual attribute.

## Out of scope

- XLSX round-trip of the background image — it is session-state for now, the same boundary
  `object.insertImage`'s own path-reference storage already has; persisting it through save/open
  is a separate, later change if wanted.
- Any image transform (stretch, center, scale-to-fit) beyond plain tiling at the image's native
  size, which is what Excel's own Background does.

## Impact

- `crates/model/src/sheet/mod.rs`: new field on `Sheet`.
- `crates/engine/src/cmd/print.rs`: `page.setBackground`, `page.clearBackground`.
- `crates/engine/src/cmd/visual_objects.rs`: `detect_image_format` made `pub(crate)` for reuse.
- `crates/ui/src/grid.rs`: background tiling paint, reusing the existing image-texture cache
  pattern.
- `crates/ui/src/gridcraft/ribbon.rs`, `crates/ui/src/commands/bindings.rs`,
  `crates/ui/src/shell.rs`: Page Layout tab control and file-picker wiring.
- `crates/i18n/locales/vi-VN.toml`: five new translation entries.
- `crates/ui/tests/it/pagelayout.rs`: two new reachability tests.
- `docs/feature-matrix.md` / `docs/process/wbs.csv`: update CEL-05.1's status after review.
