# Tasks

## 1. Format crate boundary and detection

- [ ] 1.1 Create `crates/io` (`vietcell-io`, layer 2) exposing byte-slice read and write entry
  points with no path or filesystem dependency; verify the layer check reports no filesystem or
  path-API dependency and that a browser-target build of the crate succeeds.
- [ ] 1.2 Implement the `Warning { location, kind, detail_key }` type and its translated rendering
  in `crates/io/src/warn.rs`; verify a warning renders in Vietnamese while the cell reference it
  names is unchanged.
- [ ] 1.3 Implement content sniffing over a bounded prefix in `crates/io/src/sniff.rs` with the
  extension as tie-breaker only; verify a delimited file with a spreadsheet extension is detected
  as delimited with the mismatch reported, an extension-free file is detected, and unrecognized
  content is refused naming what was inspected.
- [ ] 1.4 Implement the engine-side file layer in `crates/engine/src/io.rs` owning open, atomic
  save and path handling; verify the three failure kinds (corrupt, unsupported format,
  unsupported encryption) produce distinct messages and command-line exit statuses.

## 2. Package reading

- [ ] 2.1 Implement package container reading with pre-parse limits (entry count, uncompressed
  size, compression ratio) in `crates/io/src/pkg/container.rs`; verify a compression bomb is
  refused by header arithmetic with bounded memory and the ratio limit named.
- [ ] 2.2 Implement XML reading with entity expansion and external entity resolution disabled in
  `crates/io/src/pkg/xml.rs`, plus a nesting-depth limit; verify recursive entities fail naming
  the expansion limit, deeply nested XML fails naming the depth limit, and no external resource is
  ever resolved.
- [ ] 2.3 Implement reading both conformance forms and reporting which was used in
  `crates/io/src/pkg/read.rs`; verify a strict-form and a transitional-form file each open with
  content intact and the form reported.
- [ ] 2.4 Implement reading of every modelled part — cells, formulas, styles, number formats,
  sheet structure, dimensions, panes, outlines, names, tables, conditional formatting, validation,
  annotations, protection, authoring locale; verify a fixture exercising each part opens with a
  structural comparison showing no difference from the expected model.
- [ ] 2.5 Implement opaque retention of unmodelled parts keyed by package path in
  `crates/io/src/pkg/retain.rs`; verify a file with an unmodelled part round-trips it unchanged
  and the open result names it as preserved.
- [ ] 2.6 Implement macro-content retention without execution; verify a macro-bearing file round
  -trips its macro content, nothing is executed, and the open result reports its presence.
- [ ] 2.7 Implement the accepted-deviation list with a test and an observation note per entry in
  `crates/io/src/pkg/lenient.rs`; verify an on-list deviation opens with a warning, an ambiguous
  deviation reports the content as unreadable rather than guessing, and the list's notes are
  present for every entry.
- [ ] 2.8 Implement encrypted-file identification and honest refusal in
  `crates/io/src/pkg/encrypted.rs`; verify an encrypted workbook is reported as
  password-protected and unsupported in the interface language, distinctly from corrupt, and that
  no circumvention is attempted.
- [ ] 2.9 Add the package fuzz target and hostile corpus in `crates/io/fuzz/` and
  `crates/io/tests/hostile_pkg.rs` (truncated packages, cyclic relationships, mislabelled parts,
  enormous attribute values); verify each errors or opens with warnings, none panics or hangs, and
  a refused file leaves the session unaffected.

## 3. Package writing

- [ ] 3.1 Implement conformant writing of every modelled part in
  `crates/io/src/pkg/write.rs`, printing formulas through the interchange dialect; verify a
  workbook exercising every property round-trips with no structural difference and that formulas
  entered under vi-VN are stored with interchange separators.
- [x] 3.2 Implement deterministic output — sorted iteration, fixed archive entry order, fixed
  compression settings, no implicit timestamps — in `crates/io/src/pkg/write/order.rs`; verify
  saving an unchanged workbook twice produces byte-identical files.
      Implemented by `crates/io/src/spreadsheet.rs`; verified by
      `xlsx_is_deterministic_and_independent_reader_sees_values_formulas_styles_and_errors`
      and `open_edit_save_undo_and_conversion_keep_original_bytes_until_explicitly_converted`.
- [ ] 3.3 Implement retained-part write-back and the drop-with-loss-warning rule; verify a
  retained part is written verbatim when still consistent, and that an edit making it inconsistent
  produces a save warning naming the dropped part.
- [ ] 3.4 Implement save loss reporting and confirmation in
  `crates/engine/src/cmd/save.rs`; verify a lossy save warns and requires confirmation in the
  interface, and that an automation save reports the loss in its result rather than succeeding
  silently.
- [ ] 3.5 Add conformance validation of the output in `crates/io/tests/conformance.rs`; verify a
  file opened with an on-list deviation and saved produces output a validator reports as
  conformant.
- [ ] 3.6 Establish the round-trip corpus in `crates/io/tests/corpus/` with a per-file manifest
  recording its provenance, and the gate test in `crates/io/tests/roundtrip.rs`; verify every
  corpus file round-trips within its recorded expectations and that a file without provenance
  fails the corpus lint.
- [ ] 3.7 Add a Vietnamese-content round-trip test; verify Vietnamese sheet names, defined names,
  table column labels and cell text survive unchanged with diacritics intact.
- [ ] 3.8 Document the written form, the fidelity obligations, the accepted deviations and the
  limits in `docs/file-formats.md`; verify the documented limits match the enforced constants with
  a test.

## 4. Delimited text

- [ ] 4.1 Implement encoding detection returning a candidate with confidence in
  `crates/io/src/text/detect.rs`, covering UTF-8 with and without a mark, UTF-16 both orders, the
  Windows Vietnamese code page and the legacy Vietnamese encodings; verify a marked UTF-8 file
  reports UTF-8 without importing the mark, and a legacy-encoded file yields correct diacritics
  with the encoding reported.
- [ ] 4.2 Add the legacy Vietnamese decoding tables with their sources recorded in
  `crates/io/src/text/tables/`; verify a fixture per encoding decodes to the expected Vietnamese
  text and that a table without a recorded source fails the provenance check.
- [ ] 4.3 Implement the import preview with per-column typing and encoding override in
  `crates/engine/src/cmd/import_text.rs`; verify changing the encoding re-decodes the preview,
  the chosen encoding is used on commit, and undecodable bytes are reported by row and column with
  a replacement character.
- [ ] 4.4 Implement delimiter detection and quoting rules in
  `crates/io/src/text/parse.rs`; verify a quoted field containing the delimiter imports as one
  cell, a quoted field spanning two lines imports with a line break, and the hostile delimited
  corpus (unterminated quotes, mixed line endings, embedded NUL, a million columns, lone high
  bytes) errors or warns without panicking.
- [ ] 4.5 Implement column typing behaviour in `crates/io/src/text/typing.rs`; verify a text
  column preserves leading zeros on Vietnamese phone numbers, nineteen-digit identifiers keep every
  digit, a day-month-year choice overrides the locale, and default typing under vi-VN reads comma
  decimals and day-first dates.
- [ ] 4.6 Implement the no-evaluation rule and its reported opt-in in
  `crates/io/src/text/formulas.rs`; verify a field beginning with an equals sign imports as text
  by default, enabling interpretation parses it and is stated in the result, and command-like
  content causes no action.
- [ ] 4.7 Implement delimited export with quoting, locale delimiter, encoding choice and loss
  reporting in `crates/io/src/text/write.rs`; verify a cell containing a comma, a quote and a line
  break round-trips, a vi-VN export uses semicolons and says so, the default export is UTF-8 with
  the encoding stated, the optional byte-order mark is available, and unrepresentable characters
  under a legacy encoding are reported per cell.
- [ ] 4.8 Implement the export loss report; verify exporting a multi-sheet formatted workbook
  names the sheet written and lists formulas, formatting and other sheets as not carried, and that
  automation receives the same list.
- [ ] 4.9 Implement the documented delimited limits; verify an over-long line fails naming the
  limit with no half-built document.

## 5. Foreign-format import

- [ ] 5.1 Implement the binary package import in `crates/io/src/foreign/binary_pkg.rs`; verify
  values, formulas and structure arrive, formulas recalculate to the same values, and unsupported
  elements are reported with sheet and location.
- [ ] 5.2 Implement the open document format import in `crates/io/src/foreign/odf.rs`; verify the
  same obligations and that Vietnamese text arrives with correct diacritics.
- [ ] 5.3 Implement the older binary format import in `crates/io/src/foreign/legacy.rs`, honouring
  the declared code page; verify a declared Vietnamese code page decodes correctly and is reported,
  and that an implausible code page is reported with an override offered rather than importing
  mojibake.
- [ ] 5.4 Implement region-level error isolation in `crates/io/src/foreign/isolate.rs`; verify an
  unreadable third sheet does not lose the others, unreadable cells are blank and flagged by
  region, and the document still opens.
- [ ] 5.5 Implement the read-only presentation and save-format behaviour in
  `crates/engine/src/cmd/open.rs`; verify a foreign-format document is presented as needing a save
  in the supported format, a plain save offers that format rather than overwriting, and a save in
  a read-only format is refused with a translated message.
- [ ] 5.6 Implement the format support listing in `crates/engine/src/cmd/formats.rs`; verify a
  client receives separate read and write lists and that an attempted unsupported write fails
  consistently with the listing.
- [ ] 5.7 Add the per-format coverage documentation and the agreement test in
  `docs/foreign-formats.md` and `crates/io/tests/coverage_agreement.rs`; verify the documented
  coverage matches the reported capabilities and that a data-only import reports a partial outcome
  naming the charts.
- [ ] 5.8 Add fuzz targets and hostile corpora per foreign format; verify truncated record streams
  report their offset, absurd declared dimensions allocate per content rather than per declaration
  within the memory limit, and no input panics or hangs.

## 6. Detection, recovery and atomic save

- [ ] 6.1 Implement damaged-file reporting in `crates/engine/src/io/damaged.rs`; verify a
  truncated package reports where parsing stopped, and that an open failure leaves an already-open
  document, its selection and its history unchanged.
- [ ] 6.2 Implement partial recovery in `crates/engine/src/io/recover.rs`; verify readable sheets
  are offered as a recovered partial document with the loss listed, saving defaults to a new file
  with overwriting requiring confirmation, and automation does not receive a document unless
  recovery was requested.
- [ ] 6.3 Implement atomic save with pre-check and post-write verification in
  `crates/engine/src/io/atomic.rs`; verify an interrupted save leaves the original intact, the
  output is validated before replacing, and an unwritable target or directory fails early with a
  translated message.
- [ ] 6.4 Implement periodic recovery recording and the start-up restore offer in
  `crates/engine/src/io/autosave.rs`, writing to the per-user application data location; verify an
  abnormal exit leads to a listed offer with last-record times, declining retains the data for the
  documented period, a normal save clears the record, and nothing is written beside the user's
  file.
- [ ] 6.5 Implement already-open and locked-file handling in
  `crates/engine/src/io/open_state.rs`; verify reopening activates the existing document with no
  second copy, and a locked file is reported with a read-only option.
- [ ] 6.6 Implement platform path handling in `crates/engine/src/io/paths.rs`; verify a save and
  reopen through a Vietnamese directory name with spaces succeeds with the correct stored path, a
  case-only collision on a case-insensitive filesystem requires confirmation, and an unusable path
  fails naming the reason.
- [ ] 6.7 Document detection, the failure kinds, recovery and the atomic save guarantee in
  `docs/file-io.md`; verify the documented recovery interval and retention period match the
  constants with a test.

## 7. Print layout

- [ ] 7.1 Implement the per-sheet page setup record in `crates/model/src/print.rs` with the paper
  table and locale-sourced default; verify a new vi-VN workbook defaults to A4, the paper list
  includes the ISO A series and North American sizes with dimensions, and per-sheet orientation is
  independent.
- [ ] 7.2 Implement scaling by percentage and fit-to-pages in
  `crates/engine/src/print/scale.rs`; verify fit-to-one-page-wide reports the effective
  percentage with no break inside a column, a fit below the documented minimum applies the minimum
  and reports that content will not fit, and a set percentage is reflected exactly.
- [ ] 7.3 Implement print areas and hidden-row handling in
  `crates/engine/src/print/area.rs`; verify a print area limits output, two non-adjacent areas
  paginate separately in the documented order, hidden rows and columns do not print, and an empty
  area reports nothing to print rather than a blank page.
- [ ] 7.4 Implement repeating title rows and columns in `crates/engine/src/print/titles.rs`;
  verify a header row appears on all three pages of a three-page sheet and is not duplicated on the
  page where it is content.
- [ ] 7.5 Implement page order, manual breaks and automatic break recomputation in
  `crates/engine/src/print/breaks.rs`; verify the two page orders produce the documented
  sequences, a manual break forces a new page, and a scale change recomputes automatic breaks
  while preserving manual ones.
- [ ] 7.6 Implement headers and footers with fields and translated presets in
  `crates/engine/src/print/headers.rs`; verify a date field prints day-month-year under vi-VN,
  page numbering honours the first page number with a consistent page count, preset names are
  Vietnamese under a Vietnamese interface, and over-wide Vietnamese sections elide or wrap rather
  than overlapping.
- [ ] 7.7 Implement the printed extras in `crates/engine/src/print/extras.rs`; verify gridlines
  are off by default, errors set to print as blank leave values unchanged, and comments set to
  print at the end appear after the content with their references.
- [ ] 7.8 Implement `paginate` returning page count and per-page ranges in
  `crates/engine/src/print/paginate.rs`, using the shared text-measurement path; verify automation
  receives the page count and ranges, two identical runs agree, and a sheet of Vietnamese text with
  tone marks paginates on rendered heights with no clipping.
- [ ] 7.9 Document page setup, scaling, pagination and the Vietnamese defaults in
  `docs/printing.md`; verify the documented minimum scale matches the constant with a test.

## 8. PDF export

- [ ] 8.1 Create `crates/pdf` (`vietcell-pdf`, layer 0) with the object writer, content streams and
  vector operators in `src/write.rs`; verify the layer check reports no toolkit or filesystem
  dependency and a browser-target build succeeds.
- [ ] 8.2 Implement font embedding with subsetting in `crates/pdf/src/font.rs`; verify a PDF
  containing Vietnamese tone marks renders correctly in an independent renderer in continuous
  integration, extracted text matches the source characters, a small subset of a large font
  produces a correspondingly small embedded font, and a character with no available glyph is
  reported with its cell as a non-success outcome.
- [ ] 8.3 Implement vector drawing of borders, fills, charts, sparklines and conditional visuals in
  `crates/pdf/src/draw.rs`; verify a magnified chart stays sharp, data bars and icon sets appear,
  and a supported-format image is embedded without re-encoding by byte comparison.
- [ ] 8.4 Implement deterministic output with timestamps taken from an explicit input in
  `crates/pdf/src/det.rs`; verify two exports of an unchanged workbook with the same settings are
  byte-identical.
- [ ] 8.5 Implement the export command consuming `paginate` in
  `crates/engine/src/cmd/export_pdf.rs`; verify the page count equals the reported count with
  matching page ranges, headers and footers match print, the command line reports page count and
  warnings, the browser build produces the same bytes, and an unwritable destination fails before
  rendering.
- [ ] 8.6 Implement the documented PDF limits and partial-file cleanup in
  `crates/pdf/src/limits.rs`; verify an over-limit export fails naming the limit with no partial
  file, and the hostile workbook corpus (enormous row heights, thousands of shapes, dense
  combining marks) exports or errors without panicking.
- [ ] 8.7 Document the PDF writer, font embedding and the limits in `docs/pdf-export.md`; verify
  the documented limits match the constants with a test.

## 9. Integration checks

- [ ] 9.1 Add an end-to-end test in `crates/engine/tests/it/main.rs` that builds a Vietnamese
  workbook from commands, saves it, reopens it, imports a legacy-encoded delimited file into it,
  paginates on A4 and exports to PDF; verify every stage reports its warnings and the final text is
  extractable from the PDF unchanged.
- [ ] 9.2 Verify the full-fidelity gate: the round-trip corpus, the save-twice determinism test,
  the conformance validation and every fuzz corpus all run in continuous integration, and record
  which ran and which were skipped.
- [ ] 9.3 Run `cargo xtask ci` and record what passed, what was skipped and why; verify the layer
  check reports `crates/io` and `crates/pdf` free of filesystem, path and toolkit dependencies.
