# Tasks

## 1. Editable ranges within a protected sheet

- [ ] 1.1 Implement the editable-range record with names and multi-area coverage in
  `crates/model/src/range_permission.rs`; verify ranges are listable with their names and areas, and
  that the declarations remain stored while the sheet is unprotected.
- [ ] 1.2 Add the editable-range check to `write_cells` in
  `crates/engine/src/write.rs` beside the existing protection checks; verify an edit inside a
  declared range succeeds on a protected sheet, an edit outside is refused with the protection
  reason, and the boundary test still passes.
- [ ] 1.3 Implement session gating by passphrase in
  `crates/engine/src/range_permission/gate.rs`; verify a correct passphrase unlocks the range for
  the session, an incorrect one refuses without disclosing content or the passphrase, and no command
  returns a passphrase.
- [ ] 1.4 Add the honest framing strings to the translation catalogue; verify the message where a
  passphrase is set and where it is requested both state that it guards accidents and is not
  security, and that the documentation disclaims the format's own guarantees.
- [ ] 1.5 Verify every write path honours the ranges: paste over mixed cells yields a partial outcome
  naming the unwritten cells, an automation write outside a range fails with the same reason as the
  interface, and a replayed script attempting it is refused with the failed entry reported.
- [ ] 1.6 Add editable ranges to the structural rewrite pass and its coverage test; verify an insert
  grows an area, a fully deleted range remains and is reported broken, declarations survive a save
  and reopen with their gating, and the coverage test lists them among the visited subsystems.
- [ ] 1.7 Implement the editable-cell indication in
  `crates/ui/src/range_permission/indicate.rs`; verify editable cells carry a non-colour signal
  meeting glyph contrast, assistive technology reports editability as the active cell moves, and a
  refused edit names the protection and says other ranges are editable.
- [ ] 1.8 Implement the headless range-permission commands and the per-sheet count limit; verify
  automation can declare a range with writes inside succeeding and outside refused, listing reports
  name, areas and gating without the passphrase, and exceeding the count fails naming the limit.

## 2. Version recording and the store

- [ ] 2.1 Implement the version store with its documented location in
  `crates/engine/src/version/store.rs`, writing inside a configured write root for automated
  interfaces; verify the location is documented and that an automated recording lands inside the
  write root.
- [ ] 2.2 Implement recording after a successful atomic save with the minimum interval in
  `crates/engine/src/version/record.rs`; verify a save after edits records a dated version, three
  saves inside the interval yield one version dated at the latest, an unchanged save records
  nothing, and a store that cannot be written leaves the save successful with the failure reported.
- [ ] 2.3 Implement the retention bound and space reporting in
  `crates/engine/src/version/retain.rs`; verify the list shows count and total space, reaching the
  count or size bound discards the oldest unnamed version keeping the newest, and clearing is
  confirmed first then reports the space freed.
- [ ] 2.4 Implement naming and notes with exemption from automatic discarding in
  `crates/engine/src/version/name.rs`; verify a named version is kept while an unnamed one is
  discarded at the bound, removing a named version is confirmed and reported, and names and notes
  survive into a later session.
- [ ] 2.5 Implement the moved-and-received reporting in
  `crates/engine/src/version/link.rs`; verify a moved workbook reports whether its history was
  found rather than showing an empty list, and a received workbook reports that history is local to
  the machine that made it.
- [ ] 2.6 Document the store location, the bounds, the interval and the move consequence in
  `docs/version-history.md`; verify the documented bounds match the constants with a test.

## 3. Comparison and restore

- [ ] 3.1 Implement structural comparison with rename detection in
  `crates/engine/src/version/diff/structure.rs`; verify a renamed sheet is reported as a rename
  rather than every cell changing.
- [ ] 3.2 Implement located cell comparison in
  `crates/engine/src/version/diff/cells.rs`; verify three differing cells are each reported with
  sheet, reference and both values, and that comparing modifies neither version nor any open
  document.
- [ ] 3.3 Implement the comparison bound in `crates/engine/src/version/diff/limits.rs`; verify
  differences beyond the documented bound return what completed and state the truncation.
- [ ] 3.4 Implement restore as a new document in
  `crates/engine/src/cmd/version_restore.rs`; verify restoring opens a new document leaving the file
  and the store unchanged, the interface states which version and date it came from, and saving over
  the original uses the ordinary overwrite confirmation and records a new version.
- [ ] 3.5 Implement the headless version commands; verify automation listing reports date, name, note
  and size, restore yields a document without touching the original, and comparison returns located
  differences as structured data with truncation stated.

## 4. File sharing and read-only

- [ ] 4.1 Implement copy production with loss reporting in
  `crates/engine/src/cmd/share_copy.rs` composing the existing format writers; verify the losses are
  listed with locations before the copy is produced and only on confirmation, versions and personal
  views are named as not travelling, the copy is written where the user chose with nothing
  transmitted, and automation receives the same list.
- [ ] 4.2 Implement read-only session state in
  `crates/engine/src/session/read_only.rs`; verify every document-changing command is refused naming
  the read-only state with the document unchanged, and that saving defaults to a new file with
  overwriting the original requiring explicit confirmation.
- [ ] 4.3 Implement the stored read-only recommendation in
  `crates/model/src/read_only_hint.rs`; verify opening offers read-only first while still allowing an
  editable open, and that setting it states it is a request rather than a restriction.
- [ ] 4.4 Implement the continuous read-only indication in
  `crates/ui/src/read_only.rs`; verify the state is shown at all times rather than only at the
  moment of refusal, and that it is exposed to assistive technology.
- [ ] 4.5 Implement mentions as text in `crates/model/src/annotation/mention.rs`; verify a mention
  round-trips unchanged, opening and saving a workbook with mentions makes no outbound request as the
  network-observing test asserts, searching comments lists every mention of a person with its cell,
  and inserting one states that nobody is notified.
- [ ] 4.6 Implement changed-on-disk reporting and the refusal to merge in
  `crates/engine/src/io/concurrent.rs`; verify a file changing while open tells the user with the
  consequence of reload and of keeping stated, both-changed offers saving to a new file rather than
  combining, and the documentation and interface state that simultaneous editing is unsupported.
- [ ] 4.7 Implement the headless sharing commands; verify producing a copy to a write-root path
  reports the losses, a read-only open from the command line refuses an edit with its documented exit
  code, and a copy targeted outside the write roots is refused with the containment error.

## 5. Integration checks

- [ ] 5.1 Add an integration test in `crates/engine/tests/it/main.rs` for the shared-form case: a
  protected sheet with two gated editable ranges, edits inside and outside each, a save, a named
  version, a further round of edits, a comparison, and a restore; verify every refusal carried the
  right reason, the named version survived retention pressure, and the restore left the original
  untouched.
- [ ] 5.2 Verify the honest-framing strings are present and translated: the passphrase guard wording,
  the read-only recommendation wording, the mention notifies-nobody wording and the
  no-simultaneous-editing statement all appear in the Vietnamese catalogue.
- [ ] 5.3 Run `cargo xtask ci` and record what passed, what was skipped and why; verify the write
  boundary test, the structural coverage test including editable ranges, and the network-observing
  test over mentions all ran.
