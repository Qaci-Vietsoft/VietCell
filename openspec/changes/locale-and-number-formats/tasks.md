# Tasks

## 1. Locale data and loading

- [x] 1.1 Define the `Locale` structure and its required conventions in
  `crates/i18n/src/locale.rs`, with a loader that rejects an incomplete definition; verify a
  fixture locale missing the grouping separator fails to load naming that convention.
- [x] 1.2 Add the locale files `crates/i18n/locales/en-US.toml` and
  `crates/i18n/locales/vi-VN.toml` with every required convention, and a build-time validation
  step in `crates/i18n/build.rs`; verify the build fails when a required key is removed from
  either file.
- [x] 1.3 Assert the vi-VN values in `crates/i18n/tests/it/main.rs` — comma decimal, dot
  grouping, three-digit groups, semicolon list separator, đồng symbol trailing with a
  non-breaking space, day-month-year order, 24-hour time, Monday first; verify each as its own
  assertion so a regression names the convention.
- [x] 1.4 Implement locale selection in `crates/engine/src/locale.rs` — explicit user setting,
  otherwise the operating system's regional setting, otherwise the documented default — with the
  substitution reported in the result; verify an unknown system locale activates the default and
  the report names both the requested and the used locale.
- [x] 1.5 Implement the `data.setLocale` command in `crates/engine/src/cmd/data_locale.rs`,
  changing display without rewriting stored values and adding no undo step; verify cell values
  are byte-identical after a locale switch and that history length is unchanged.
- [ ] 1.6 Store and report the workbook's authoring locale in `crates/model/src/workbook.rs`
  (lands with `workbook-model-and-editing`, which creates that crate; until then the locale is
  session state only);
  verify opening a workbook authored under another locale reports it, and that saving from vi-VN
  updates the stored locale while rewriting no cell.
- [ ] 1.7 Document the locale model, the vi-VN values and their sources in
  `docs/localization.md`; verify a test compares the vi-VN table in the doc against the loaded
  locale.

## 2. Format-code parsing

- [x] 2.1 Create `crates/numfmt` (`vietcell-numfmt`, layer 0) with `parse.rs` splitting a code
  into at most four sections and applying the documented fallbacks for one, two and three
  sections; verify a two-section code formats a negative with its second section, a four-section
  code uses its fourth for text, and a five-section code fails naming the count.
- [x] 2.2 Implement digit, optional-digit and aligning-space placeholders in
  `crates/numfmt/src/parse/digits.rs`; verify the integer part is never truncated, a fractional
  third decimal of 5 rounds the second up, and an optional fractional placeholder omits a
  trailing zero and its separator.
- [x] 2.3 Implement grouping, thousands scaling and percent in
  `crates/numfmt/src/parse/scale.rs`; verify a trailing grouping separator scales by a thousand
  with the stored value unchanged, and that 0.075 under a one-decimal percent code displays as
  7.5 with the locale decimal separator.
- [x] 2.4 Implement date and time patterns with minute-versus-month resolved during parsing in
  `crates/numfmt/src/parse/datetime.rs`; verify the same letter resolves to minutes after an hour
  pattern and to a month after a day pattern, and that a text value under a date code is not
  converted.
- [x] 2.5 Implement bracketed elapsed-time patterns in `crates/numfmt/src/parse/elapsed.rs`;
  verify a 30-hour serial shows 30 under an elapsed pattern and 6 under an ordinary one.
Three things group 2 settled that are not yet cross-checked anywhere, recorded here rather
than left implicit:

- **No `Moment` can be built yet.** `crates/numfmt` is layer 0, so it cannot reach
  `vietcell-core`, where `serial::split(serial, system)` turns a serial into a `NaiveDate` and
  a `NaiveTime`. The adapter from those to `datetime::Moment` has to live in a crate above
  both, which is `vietcell-model` or higher, and it lands with task 3.1. Until it does,
  nothing downstream can call `datetime::render`.
- **The Monday-first weekday convention is declared, not verified.** `Moment.weekday` documents
  `0 = Monday`, and `chrono`'s `Weekday::num_days_from_monday()` is the matching source, so the
  adapter above has exactly one correct spelling. The tests here pass the weekday in as input,
  so they would pass under a Sunday-first convention too; `ddd` and `dddd` would then render one
  day out with nothing to catch it. The cross-check belongs with the adapter and with task 1.3.
- **Elapsed and ordinary patterns take different inputs, on purpose.** `elapsed::render` takes a
  serial because `[h]` over thirty hours is 30, which `Moment.hour` (6) cannot express;
  `datetime::render` takes a decomposed `Moment`. Composition in task 3.1 dispatches on
  `elapsed::is_elapsed` first and `datetime::is_temporal` second.

Task 2.7 removed the limitation recorded against `scale::render` for literal placement:
`literal::pieces` keeps text on both sides of the number, so `"US$ "#,##0" chan"` lays out in
order. `scale::render` still places the digit block at the first placeholder; it is the older
path, and task 3.1 composes the two so there is one route rather than two.

- [x] 2.6 Implement fraction and scientific forms in `crates/numfmt/src/parse/forms.rs`; verify a
  two-digit denominator limit picks the nearest fraction under 100 and that a scientific code
  requiring a sign shows the exponent sign and digit count it specifies.
- [x] 2.7 Implement literals, quoting, escaping, repeat-and-fill and width padding in
  `crates/numfmt/src/parse/literal.rs`; verify repeat fills a widened column with its character
  and that padding reserves width without drawing the character.
- [ ] 2.8 Implement section colours and comparison conditions in
  `crates/numfmt/src/parse/select.rs`; verify a red negative section colours only the displayed
  text, a condition selects a later section when it does not match, and an undocumented colour
  name fails leaving the previous format in place.
- [x] 2.9 Add the hostile-input sweep for format codes in `crates/numfmt/tests/it/main.rs`
  (empty code, unbalanced brackets and quotes, 100,000-character codes, nested conditions,
  embedded NUL); verify each returns an error and none panics.

Task 2.8 is implemented and deliberately left open. `select::read` refuses an undocumented
colour naming the word written, and `select::choose` fails with it rather than skipping the
bracket, so both halves that live in this crate are checked. The clause's remaining half --
that the cell keeps the format it already had -- is a property of the command that applies a
format to a cell, and no such command exists yet. It lands with group 3 and the engine work.
Ticking now would report a clause nobody checked as checked.

Task 2.9 is done. The sweep in `crates/numfmt/tests/it/main.rs` covers the empty code,
unbalanced brackets and quotes, hundred-thousand-character codes, nested and malformed
conditions, fifty thousand nested brackets, embedded NUL and a zero-width space, over
eighteen values including the subnormals and the infinities.

It has earned its place three times: it found a non-finite value rendering as `0,00` -- zeros
supplied by the placeholders rather than by the value -- a quadratic meridiem scan that took
three minutes over a long code and now takes under a second, and it holds the line that an
unreadable bracket is refused rather than silently dropped.

## 3. Formatting values

- [x] 3.1 Implement `format(value, &Format, &Locale, width)` in
  `crates/numfmt/src/format.rs` as a pure function taking the locale explicitly, with a
  documented unconstrained-width variant; verify the same value and code produce different
  grouping under en-US and vi-VN from one call site.
Task 3.1's signature is not the one written. The task asks for `&Locale` meaning
`vietcell_i18n::Locale`, and a value meaning `vietcell_core::Value`. Neither is reachable:
`layers.toml` fails a same-layer edge, and `vietcell-core`, `vietcell-i18n` and
`vietcell-numfmt` are all layer 0. The inputs are therefore this crate's own --
`format::Subject`, a deliberately lossy view of a cell value, and `format::Conventions`, the
three locale values a formatter actually reads. The adapter from the real types is a few lines
in the first crate that can see both, which is `vietcell-engine`, and it lands when a cell is
displayed. Everything the clause asks for holds: the function is pure, the conventions are an
argument, and `format_unconstrained` is the documented no-width variant.

Three defects were found writing it, each by a test of the clause rather than by reading:

- A single-section code lost the minus sign. The digit placeholders render a magnitude, so an
  unsigned section's sign is the formatter's to supply; only a section with its own sign text
  may keep it.
- `*.` and `_.` were read as decimal points. Both take the next character as an argument, so
  `Digits::parse` put every placeholder of `*.#,##0` into the fraction and `Scale::parse` would
  have divided `*,0` by a thousand.
- A section of literal text only, such as a condition's `"cao"`, had the number appended to it.
  A section with no placeholder shows its words and nothing else.

- [x] 3.2 Implement the General format, including the fixed-to-scientific switch and the
  width-overflow marker, in `crates/numfmt/src/general.rs`; verify a very large number in a
  narrow column shows scientific, a date too wide shows the overflow marker and recovers on
  widening, and a fractional number under vi-VN uses a comma.

  The overflow marker is a run of `#` the width of the column, which only `general.rs` builds
  but `format.rs`'s own render path also reaches for: the scenario names a *date* too wide for
  its column, and a date is laid out by an ordinary code, not by General. So `format()` marks
  any `Subject::Number` whose rendered text overflows its column, whichever format code put it
  there, and `general::render` reuses the same marker when even its scientific fallback does
  not fit. Text and blanks are never marked -- a real grid lets text run over into the next
  cell rather than cutting it, and marking it here would be inventing behaviour this format
  does not have. `vietcell-model::display::value`/`value_in_column` now call
  `vietcell_numfmt::general::render` directly instead of the placeholder decimal-only
  rendering they carried before this task landed.
- [x] 3.3 Implement format-code interning and the parse cache in
  `crates/numfmt/src/cache.rs`; verify a benchmark in `crates/numfmt/benches` shows formatting
  ten thousand cells sharing one code parses that code once.

  `Cache::get` hands out an `Rc<Format>`, not a clone, so ten thousand cells sharing one code
  share the one parse's allocation too, not just the work of producing it. The "parses once"
  clause is pinned down twice: a unit test asserts `cache.parses() == 1` after ten thousand
  lookups built from fresh `String`s (so it cannot be succeeding on pointer identity), and the
  benchmark in `crates/numfmt/benches/cache.rs` fails the run (non-zero exit, the same
  convention `crates/model/benches/cells.rs` uses) if that count is ever more than one, or if
  the cached path is not actually faster than parsing the code every time.
- [x] 3.4 Add the built-in format catalogue with the vi-VN đồng currency, accounting, short and
  long date and 24-hour time entries in `crates/numfmt/src/builtin.rs`, names supplied through
  the translation system; verify the đồng entry places the symbol after the amount with dot
  grouping and no decimals, the short date is day-month-year, and the catalogue listing is
  Vietnamese when the interface language is.

  An entry's name is English source text, a key rather than a translation: `numfmt` is layer 0
  and cannot reach the translation system, so looking one up is `vietcell-model::display`'s
  `builtin_catalogue`, the first layer that sees both `numfmt` and `vietcell-i18n`. Its listing
  takes a `Catalogue` -- the interface-language one -- not the data `Locale`, because the two
  can disagree: a person can read menus in English while entering data the Vietnamese way.
- [ ] 3.5 Add a corpus test in `crates/numfmt/tests/corpus.rs` of format codes taken from the
  published format specification with their expected output per locale, each case citing its
  source; verify every case passes and that an unsourced case fails the corpus lint.
- [ ] 3.6 Document the format-code language, the General format and the built-in catalogue in
  `docs/number-formats.md`; verify every directive the doc lists is accepted by the parser, with
  a test driving the doc's table.

## 4. Text services

- [ ] 4.1 Implement NFC normalization at the entry boundary in
  `crates/core/src/text/normalize.rs`, applied by typed entry, paste and import; verify a
  precomposed and a decomposed spelling of the same Vietnamese word store identically, compare
  equal and give the same character count, and that text in an unaffected script is byte-unchanged.
- [ ] 4.2 Implement Vietnamese-aware case folding in `crates/core/src/text/case.rs`; verify
  uppercasing preserves tone marks in place, and that D with stroke folds to its own pair and is
  not equal to plain D.
- [ ] 4.3 Implement `sort_key(&str, &Locale)` with the vi-VN tailoring table in
  `crates/core/src/text/collate.rs`, as a multi-level key over base letter, diacritic, tone and
  case; verify A, A-with-breve and A-with-circumflex order in that sequence, every D word
  precedes every D-with-stroke word, and words differing only by tone order in the conventional
  sequence.
- [ ] 4.4 Add a Vietnamese ordering fixture in `crates/core/tests/collation_vi.rs` — a list of
  personal and place names in the order a Vietnamese reader expects, with the list's source
  recorded; verify sorting the shuffled list reproduces the fixture order exactly.
- [ ] 4.5 Report the collation locale in sort results in `crates/engine/src/cmd/sort.rs`; verify
  a sort result names the locale used, and that the same column sorted under two locales gives
  two stable, reproducible orders.
- [ ] 4.6 Implement `match_text` with explicit `ignore_case` and `ignore_diacritics` options in
  `crates/core/src/text/match.rs`, with no global mode; verify default matching distinguishes a
  diacritic-bearing word from its bare spelling, the opt-in finds both, and a lookup function
  stays diacritic-sensitive while the find interface has the option enabled.
- [ ] 4.7 Extend the hostile-input sweep in `crates/core/tests/it/main.rs` with text services
  (a base character plus thousands of combining marks, one-megabyte strings, unpaired surrogates
  in imported bytes); verify each completes or errors, none panics, and invalid import bytes
  produce a located warning and a replacement character.
- [ ] 4.8 Document normalization, folding, the collation tailoring and the opt-in
  diacritic-insensitive matching in `docs/text-services.md`, including the stated consequence
  that decomposed input is re-encoded; verify the doc's examples run as a doc test.

## 5. Integration checks

- [ ] 5.1 Add an integration test in `crates/engine/tests/it/main.rs` entering Vietnamese dates,
  đồng amounts and names under vi-VN, sorting them, switching the data locale to en-US and back;
  verify every stored value is byte-identical throughout and only the display text changes.
- [ ] 5.2 Verify the locale-aware list separator end to end once `formula-engine` lands: a
  semicolon-separated formula typed under vi-VN parses, saves with interchange commas, and an
  ambiguous comma fails with the expected-separator message in Vietnamese.
- [ ] 5.3 Run `cargo xtask ci` and record what passed, what was skipped and why; verify the
  translation coverage check reports vi-VN complete for the keys this change adds.
