# Design

## Context

See `proposal.md` — Why. This change serializes the model from `workbook-model-and-editing`, uses
`formula-engine`'s parser and printer for formula text in both directions, and
`locale-and-number-formats` for format codes and encodings.

Two constraints dominate. First, every parser here reads **untrusted input**: a workbook arrives
by email from someone the user half-knows, and the no-panic rule stops being a quality goal and
becomes the security boundary. Second, the same code must run in the browser build, where there is
no filesystem — so the format crates work on bytes and the engine owns all file access.

## Goals / Non-Goals

**Goals:**

- A reader that opens the files people actually have, including ones that deviate from the
  specification, while never guessing at an ambiguity.
- A writer whose output is conformant, deterministic and byte-identical across runs.
- Honest reporting: every unread element, every unwritten element, every substitution, located.
- A print path that is engine-side and reportable, so pagination is testable without a window.

**Non-Goals:**

- Writing the foreign formats. Reading them is the user's need; writing them would double the
  fidelity surface for little gain.
- Opening encrypted files in this change. Identified and refused honestly; a later change may add
  it.
- Executing anything a file contains. Macro content is opaque bytes that survive a round trip.
- A print *preview*. Pagination is here; drawing it is `ui-shell-and-accessibility`'s.

## Decisions

### Format crates take bytes; the engine owns the filesystem

`crates/io` exposes `read(bytes, &Options) -> (Workbook, Warnings)` and `write(&Workbook,
&Options) -> Vec<u8>`. It has no path or filesystem dependency, which the layer check enforces.
`crates/engine`'s `io.rs` does the opening, atomic replacement and recovery, because that is where
platform behaviour belongs.

This is what makes the browser build work with the same code, and it also makes the whole format
layer fuzzable from a byte slice with no setup.

### Detect by content, with the extension only as a tie-breaker

A sniffer reads a bounded prefix and matches signatures: the package magic, the compound-file
magic, the UTF-16 byte-order marks, then heuristics for delimited text. The extension decides only
between formats whose content is genuinely ambiguous. A mismatch is reported because it is often
the first sign a file is not what the user was told it was.

### One pass over the package, warnings as data

Reading walks the package's relationships, loads the parts it models, and collects
`Warning { location, kind, detail_key }` values rather than logging. Warnings are returned with the
workbook, so the interface, the command line and the agent interface all render the same list — the
mechanism `engine/command-registry` already requires for partial outcomes.

Unmodelled parts are retained as opaque bytes keyed by their package path, and written back
verbatim. When an edit makes a retained part inconsistent, the writer drops it and emits a loss
warning — which is why the spec distinguishes "preserved" from "reported as loss".

### Hard limits before parsing, not during

Entry count, uncompressed size, compression ratio, XML depth and entity expansion are checked at
the package and parser boundary, before any part is materialized. A compression bomb is refused by
arithmetic on the archive's own headers, so the bomb never gets allocated.

XML is read with entity expansion disabled entirely and external entity resolution disabled — the
reader never resolves anything outside the bytes it was given. That removes a whole class of
file-reads-local-file attacks rather than trying to filter them.

### Lenient reading, conformant writing, no round-tripping of deviations

The reader has an explicit list of accepted deviations, each with a test and a note on where it
was observed. Anything not on that list and not unambiguous is reported as unreadable. The writer
has no deviation mode: output always conforms, even when the input did not. Keeping these
asymmetric is what stops "accept anything" from becoming "emit anything".

### Determinism is engineered, not hoped for

Byte-identical output requires: sorted iteration everywhere (the model's row-major guarantee plus
sorted maps for styles, names and relationships), no timestamps unless passed in, no hash-order
iteration, and a fixed archive entry order with fixed compression settings. A test saves twice and
compares bytes; it would catch any accidental reintroduction of nondeterminism.

### Encoding detection returns a *candidate with confidence*, never a silent decision

For delimited text, detection returns the candidate encoding and a confidence, and the import
preview shows it. Legacy Vietnamese encodings are the reason: they are statistically close to each
other and to Windows code pages, and a wrong silent guess produces text that looks like data but
is mojibake. So the user sees the guess and can change it, and the import result records which
encoding was used.

Decoding is done with a lookup table per supported legacy encoding, committed with a note on its
source. Undecodable bytes produce a located warning plus a replacement character — never a
silent drop, because a silent drop looks like clean data.

### Imported fields never evaluate

A field starting with a formula character is text unless the user opts in. This is a deliberate
departure from convenience: delimited import is the classic vector for formula injection, and the
user importing a file from outside has no reason to want it evaluated by default. The opt-in is
reported in the result so it is visible in automation logs.

### Print layout lives in the engine and is reportable as data

`paginate(&Sheet, &PageSetup) -> Pagination { pages: Vec<PageRange>, effective_scale }`. No
drawing, no window. The interface's preview renders this; the PDF writer consumes it; a test
asserts on it. That is why the spec can require pagination to be headless, deterministic and
reportable.

Row heights for pagination come from the same text-measurement path the grid uses, so the
Vietnamese tone-mark line-height case is accounted for rather than discovered at print time.

Paper default comes from the locale's data — one more field in the locale file, not a branch in
the print code.

### A small PDF writer of our own, at layer 0

`crates/pdf` writes PDF directly: objects, content streams, vector operators, font embedding with
subsetting. It is layer 0, so it has no toolkit dependency and works in the browser build.

*Alternative considered:* an existing PDF crate. Several exist, and this is a real trade — our own
writer is more work and more risk. The reasons to own it: the font-subsetting path is exactly where
Vietnamese rendering succeeds or fails, and we need the missing-glyph case to be *reported per
cell* rather than silently dropped, which a general library will not do; and determinism requires
control over object order and timestamps. The decision is revisitable if a crate meets both needs
with a permitted licence.

*Trade-off accepted:* writing a PDF font subsetter is the single hardest piece of this change.
Mitigation is in the Risks section.

### Atomic save with verification

Write to a temporary file in the target directory, re-read and validate the output, then rename
over the target. Writability of the directory is checked first, so the common failure is reported
before any work. Recovery data goes to the platform's per-user application data directory, never
beside the user's file.

## Risks / Trade-offs

- **The PDF font subsetter is the hardest code in this change and the most likely to produce
  subtly broken output.** → Test by extracting text from the generated PDF and comparing it to the
  source, and by rendering with an independent renderer in CI and comparing images; treat
  "renders in one viewer" as insufficient evidence.
- **Legacy Vietnamese encoding detection will sometimes guess wrong.** → Never decide silently:
  show the guess with its confidence, make the override one click, and record the encoding used in
  the result.
- **Lenient reading can accumulate into an unprincipled parser.** → The accepted-deviation list is
  explicit, each entry has a test and a note on where it was observed, and adding one is a visible
  change.
- **Byte-identical output is easy to break accidentally.** → A save-twice test runs in CI; any new
  map iteration or timestamp breaks it immediately rather than months later.
- **Hostile files are the product's main attack surface.** → Fuzz every parser from a byte slice,
  keep a hostile corpus in CI, enforce limits before allocation, and disable XML entity and
  external resolution entirely.
- **Preserving unmodelled parts can resurrect stale content.** → Drop a retained part the moment an
  edit makes it inconsistent, and warn; a stale preserved part is worse than an honest loss.
- **Refusing to write foreign formats will frustrate some users.** → Report it plainly in the
  format listing and in the save refusal, so the limitation is discoverable rather than surprising.

## Migration Plan

No migration. Order: the sniffer and the package reader with their fuzz targets and limits land
first; the writer and the determinism test next; delimited text and the foreign imports after;
print layout and PDF last, since PDF consumes pagination. The round-trip corpus is established with
the writer so every later change inherits the gate.

## Open Questions

- Whether to adopt an existing PDF crate instead of our own writer. Deferrable but worth revisiting
  before the subsetter is written: it changes no requirement, only the implementation, and the
  decision criteria are stated above.
- Which legacy Vietnamese encodings to include beyond the common ones. Deferrable: the spec requires
  detection with override and reporting, and each table is additive data.
