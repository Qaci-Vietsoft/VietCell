# Tasks

## 1. Extension namespace and portability

- [ ] 1.1 Add the extension-function prefix and the `Extension` marker to the registry in
  `crates/functions/src/spec.rs`; verify the catalogue listing shows each extension with its prefix
  marked as a VietCell extension rather than a parity function.
- [ ] 1.2 Add the collision check in `crates/functions/tests/no_published_collision.rs` comparing
  extension names against the committed published function list; verify a fixture extension named
  after a published function fails the check naming both.
- [ ] 1.3 Extend `xtask functions-report` to count extension functions separately in
  `docs/function-coverage.md`; verify parity and extension counts are reported apart and that
  neither total includes the other.
- [ ] 1.4 Implement the portability warning on save in
  `crates/engine/src/cmd/save.rs`; verify saving a workbook using an extension function reports the
  affected cells, the written file carries the last computed value for each, and reopening in
  VietCell recalculates.
- [ ] 1.5 Document the extension namespace, the portability behaviour and the prefix in
  `docs/vietnamese-functions.md`; verify the documented prefix matches the constant with a test.

## 2. Number to words

- [ ] 2.1 Implement the digit-group walker in `crates/functions/src/vn/words/groups.rs` with the
  grouping words for thousand, million and billion; verify a billions-magnitude number produces the
  grouping words in conventional order with no group omitted or repeated.
- [ ] 2.2 Implement the irregular-form table in `crates/functions/src/vn/words/irregular.rs`, each
  entry commented with the rule it encodes — the tens contraction, the unit-after-ten form, the
  five-after-ten form, the zero-tens filler; verify 21, 15 and 105 each produce the conventional
  Vietnamese reading.
- [ ] 2.3 Implement the options for capitalization, currency word and closing word in
  `crates/functions/src/vn/words/options.rs`; verify the đồng currency option appends the đồng word
  and the closing word appears only when that option is on.
- [ ] 2.4 Implement the documented fractional behaviour and the magnitude limit in
  `crates/functions/src/vn/words/bounds.rs`; verify a fractional input follows the documented rule
  rather than dropping the fraction silently, and that an over-limit or disallowed-negative input
  returns an error naming the limit.
- [ ] 2.5 Add the cited reference cases in `crates/functions/tests/vn_words.rs`, each case recording
  its Vietnamese source; verify every case passes and that an unsourced case fails the corpus lint.
- [ ] 2.6 Document the reading rules, the options and the fractional default in
  `docs/vietnamese-functions.md`; verify each irregular rule the doc lists has a matching test.

## 3. Name parsing

- [ ] 3.1 Implement the split into family, middle and given parts in
  `crates/functions/src/vn/name/split.rs`; verify a three-token name splits conventionally and a
  many-token name puts every interior token in the middle part.
- [ ] 3.2 Implement the confidence signal in `crates/functions/src/vn/name/confidence.rs`; verify a
  compound family name is split by the documented rule **and** reported as uncertain, and that a
  single-token name puts the token in the given name with the parts-too-few reason reported.
- [ ] 3.3 Implement the recompose function in `crates/functions/src/vn/name/join.rs`; verify a name
  with diacritics and mixed case round-trips character for character through split and recompose.
- [ ] 3.4 Add the given-name sort case in `crates/functions/tests/vn_name_sort.rs`; verify a column
  of names split and sorted by the given-name part follows vi-VN collation.
- [ ] 3.5 Document the convention, the uncertainty cases and the explicit non-goal of diacritic
  restoration in `docs/vietnamese-functions.md`; verify the doc states that the function never
  rewrites the source cell.

## 4. Lunar calendar conversion

- [ ] 4.1 Implement new-moon and solar-longitude computation in
  `crates/functions/src/vn/lunar/astro.rs`; verify computed new moons match a cited astronomical
  table within the documented tolerance.
- [ ] 4.2 Implement month numbering and leap-month derivation in
  `crates/functions/src/vn/lunar/month.rs` with the reckoning offset as a documented constant;
  verify a date in a leap month is marked as leap distinctly from the ordinary month of the same
  number.
- [ ] 4.3 Implement both conversion directions and the documented valid range in
  `crates/functions/src/vn/lunar/convert.rs`; verify a published date converts and round-trips, and
  that a date outside the range errors naming the range rather than extrapolating.
- [ ] 4.4 Add the timezone-independence test in `crates/functions/tests/vn_lunar_tz.rs`; verify the
  same date converts identically with the process timezone set to three different zones.
- [ ] 4.5 Add the cited multi-decade reference table in
  `crates/functions/tests/corpus/lunar.toml` including leap-month years, with its source recorded;
  verify every row passes and that a table without a recorded source fails the corpus lint.
- [ ] 4.6 Document the algorithm, the reckoning offset, the valid range and the source in
  `docs/vietnamese-functions.md`; verify the documented range matches the constants with a test.

## 5. Extension functions obey the library contract

- [ ] 5.1 Declare arity, argument shapes, volatility and translated help for all three functions in
  `crates/functions/src/vn/mod.rs`; verify help is shown in Vietnamese under a Vietnamese interface
  and that the help-completeness check passes.
- [ ] 5.2 Verify array lifting for the scalar-argument functions; confirm the number-to-words
  function over a range returns a same-shaped array through the caller's lifting path, with no loop
  in the function body.
- [ ] 5.3 Include the extension functions in the hostile-argument sweep and the purity harness;
  verify none panics on extreme numbers, empty text, one-megabyte text or dense combining marks, and
  that none reads the clock, filesystem or network — the lunar function taking its date from its
  argument.
- [ ] 5.4 Add the per-function edge-case tests the coverage check requires; verify the check passes
  for all three and that removing one case class fails it naming the class.

## 6. Spell-check engine

- [ ] 6.1 Create `crates/spell` (`vietcell-spell`, layer 1) with the matcher in `src/check.rs`
  taking a word list and a string; verify the layer check reports no model, interface, filesystem or
  network dependency.
- [ ] 6.2 Add the Vietnamese word list asset with its source, licence and version recorded in
  `ATTRIBUTION.md`; verify the provenance check lists it, and that removing the record fails the
  check.
- [ ] 6.3 Implement tokenization and the skip rules in `crates/spell/src/tokens.rs`; verify codes
  mixing letters and digits are skipped, words under the documented length are skipped, and only
  text content is considered.
- [ ] 6.4 Implement suggestion ranking in `crates/spell/src/suggest.rs` reusing the diacritic
  folding from `crates/core`; verify a wrong-tone-mark word ranks the correctly accented word above
  a letter-edit candidate.
- [ ] 6.5 Implement the unavailable-dictionary path in `crates/spell/src/load.rs`; verify a
  dictionary that cannot be loaded makes checking report itself unavailable rather than flagging
  nothing.
- [ ] 6.6 Document the dictionary's coverage and limits in `docs/spell-check.md`; verify the doc
  states what is not covered — proper nouns, place names, loanwords, technical terms.

## 7. Spell check in the session and the interface

- [ ] 7.1 Implement marks as session state in `crates/engine/src/spell/marks.rs`; verify checking a
  cell leaves its value, format and formula unchanged with no undo step, and that a saved workbook
  contains no marks.
- [ ] 7.2 Implement the scoped, off-by-default, interruptible run in
  `crates/engine/src/cmd/spell_check.rs`; verify a new workbook flags nothing until checking is
  run, a hundred-thousand-cell sheet stays responsive with progress shown, and an interrupted run
  reports which range was covered.
- [ ] 7.3 Implement the exclude-range setting stored in the workbook in
  `crates/model/src/spell_exclude.rs`; verify a marked range is skipped and the exclusion survives a
  save and reopen.
- [ ] 7.4 Implement suggestion application as one undoable command in
  `crates/engine/src/cmd/spell_apply.rs`; verify dismissing changes nothing, applying affects only
  that word in that cell, and a workbook-wide correction reports the count and undoes in one step.
- [ ] 7.5 Implement the workbook and user custom dictionaries in
  `crates/model/src/spell_dict.rs` and `crates/engine/src/prefs/spell_dict.rs`; verify a
  workbook-added term travels with the file, a user-added term does not appear in a saved workbook,
  and both lists are shown separately and removable.
- [ ] 7.6 Implement the mark presentation in `crates/ui/src/spell/mark.rs`; verify the mark uses an
  underline in addition to colour, meets the glyph contrast requirement in both themes, and that
  suspected words in a cell are reported to assistive technology.
- [ ] 7.7 Implement the headless check and apply commands in
  `crates/engine/src/cmd/spell_report.rs`; verify automation receives each suspected word with its
  cell and ranked suggestions, a plain check changes no cell, and an explicit bulk correction
  reports every cell changed.

## 8. Integration checks

- [ ] 8.1 Add an integration test in `crates/engine/tests/it/main.rs` building a Vietnamese invoice
  sheet — amounts read out in words with the đồng option, a name column split and sorted by given
  name, a lunar-date column — then saving, reopening and recalculating; verify every value is
  unchanged and the save reported the portability warning.
- [ ] 8.2 Add a spell-check integration test over a Vietnamese report sheet with deliberate
  tone-mark typos, product codes and an excluded range; verify only the typos are flagged, the codes
  and excluded range are not, and applying one correction undoes in one step.
- [ ] 8.3 Run `cargo xtask ci` and record what passed, what was skipped and why; verify the
  provenance check covers the dictionary, the collision check ran, the purity harness includes the
  extension functions, and both cited corpora ran.
