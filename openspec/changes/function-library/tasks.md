# Tasks

## 1. Registry and declaration

- [ ] 1.1 Create `crates/functions` (`vietcell-functions`, layer 1) with `FnSpec`, `ArgSpec`,
  `Category`, `RetShape` and `Completeness` in `src/spec.rs`; verify the layer check reports the
  crate free of model, engine, filesystem and network dependencies.
- [ ] 1.2 Implement the declaration macro in `crates/functions/src/declare.rs` making a missing
  description, a missing argument help entry, or a help entry naming a non-existent argument a
  compile error; verify three fixture declarations each fail to compile for those reasons.
- [ ] 1.3 Implement the sorted static registry with run-time enumeration in
  `crates/functions/src/registry.rs`; verify enumeration reports name, category, arguments and
  description for every function, and that a duplicate name fails a test naming it.
- [ ] 1.4 Implement case-insensitive name lookup with canonical-case storage in
  `crates/functions/src/registry/lookup.rs`; verify a lower-case name resolves and the stored
  formula holds canonical case, under both English and Vietnamese interface languages.
- [ ] 1.5 Add the one-catalogue test in `crates/engine/tests/catalogue_single_source.rs`
  asserting the interface, command line and agent interface all enumerate the same set from this
  registry.

## 2. Argument handling machinery

- [ ] 2.1 Implement arity validation covering required, optional and repeating groups with a
  documented maximum in `crates/calc/src/call/arity.rs`; verify too few arguments fails at parse
  time naming the function and count, a repeating group accepts eight arguments in order, and
  exceeding the maximum is reported.
- [ ] 2.2 Implement the `ArgValue` states including `Omitted` distinct from `Blank` in
  `crates/calc/src/call/args.rs`; verify an empty middle position arrives as omitted, a trailing
  omission takes the declared default, and a blank-cell reference arrives as blank.
- [ ] 2.3 Implement shape delivery and pre-body coercion in `crates/calc/src/call/shape.rs` with
  infallible accessors on `Args`; verify a scalar numeric argument given locale-parsable text
  arrives as a number, a reference argument arrives unflattened, and non-parsing text yields the
  wrong-value-type error without entering the body.
- [ ] 2.4 Implement the range-versus-direct treatment rules in
  `crates/calc/src/call/range_rules.rs`; verify text in a range is ignored by numeric
  aggregation, a logical is ignored in a range but counted when direct, an error in a range
  propagates, and blanks are excluded from both sum and count in averaging.
- [ ] 2.5 Implement caller-side array lifting with broadcasting and per-element error
  preservation in `crates/calc/src/call/lift.rs`; verify a scalar function over a ten-cell range
  returns ten elements, a row and a column broadcast to a rectangle, a range-taking aggregation is
  called once, and one erroring cell errors only its own element.
- [ ] 2.6 Add the argument-rule matrix test in `crates/calc/tests/arg_rules.rs` exercising every
  combination of declared shape against every actual operand kind, independent of any particular
  function; verify each cell of the matrix has an asserted expectation.
- [ ] 2.7 Add a lint or test forbidding a function body from calling the coercion API in
  `crates/functions`; verify a fixture body that coerces fails the check.
- [ ] 2.8 Document the argument rules, the omitted states and the lifting behaviour in
  `docs/function-arguments.md`; verify the doc's matrix matches the matrix test with a comparison
  test.

## 3. Purity, volatility and limits

- [ ] 3.1 Pass the clock and the random source through the evaluation context in
  `crates/calc/src/ctx.rs`, with no ambient access from `crates/functions`; verify a function
  cannot obtain either without the context, which the layer check and a compile-fail fixture
  demonstrate.
- [ ] 3.2 Implement volatility declaration and its propagation to the dependency graph; verify an
  undeclared clock or random read fails the purity test naming the function.
- [ ] 3.3 Add the no-input-output harness test in `crates/functions/tests/purity.rs` failing on
  filesystem or network access while exercising the whole catalogue; verify no function triggers
  it.
- [ ] 3.4 Add the no-mutation test in `crates/calc/tests/no_mutation.rs` exercising the catalogue
  against a workbook; verify no cell, name, style or setting changes.
- [ ] 3.5 Implement the hostile-argument sweep in `crates/functions/tests/hostile.rs` (empty
  ranges, maximum arrays, one-megabyte text, infinities, subnormals, extreme serials) over every
  registered function; verify each returns a value or an error and none panics.
- [ ] 3.6 Enforce the engine array-size limit inside the calling machinery; verify a function
  whose result would exceed the limit returns the limit error with no allocation attempted, and
  that an aggregation over a range with no numeric values returns its documented result rather
  than an accidental zero.

## 4. Completeness and coverage reporting

- [ ] 4.1 Implement the `Completeness` handling and the unsupported outcome mapping in
  `crates/calc/src/call/complete.rs`; verify an unimplemented case returns an unsupported result
  naming the function and case in the interface language, automation receives an unsupported
  outcome rather than a value, and a `Working` function whose body can return the unsupported
  error fails a test.
- [ ] 4.2 Add the `DELIBERATELY_ABSENT` table with reasons in
  `crates/functions/src/absent.rs`; verify a workbook using such a function opens with the
  unknown-name error in the cell and the unsupported function named in the open result.
- [ ] 4.3 Add the category assignment check in `crates/functions/tests/categories.rs`; verify
  every function reports exactly one declared category and an out-of-set category fails naming the
  function.
- [ ] 4.4 Commit the cited published function-list snapshot at
  `crates/functions/reference/function-list.toml` with its source URL and retrieval date; verify a
  test rejects a snapshot missing either field.
- [ ] 4.5 Implement `xtask functions-report` in `xtask/src/functions.rs` writing
  `docs/function-coverage.md` with present, working and incomplete counts, the absent list, and
  the source citation; verify present equals working plus incomplete, the report is byte-identical
  on a second run, and a stale snapshot makes the report say stale.
- [ ] 4.6 Make the repository check fail on a stale committed report; verify adding a function
  without regenerating fails the check naming the document.

## 5. Accuracy and edge-case obligations

- [ ] 5.1 Define the per-function accuracy declaration and the tolerance-based assertion helper in
  `crates/functions/src/accuracy.rs` and `crates/functions/tests/support/tolerance.rs`; verify a
  numeric function without a declared accuracy fails a check.
- [ ] 5.2 Add a lint or test forbidding exact floating-point equality in
  `crates/functions` tests; verify a fixture test using exact equality fails the check.
- [ ] 5.3 Implement non-convergence reporting for iterative methods in
  `crates/functions/src/iterate.rs`; verify a non-converging case returns an error naming the
  method rather than its last iterate, and that the function's documentation states the method's
  limits.
- [ ] 5.4 Implement the per-function edge-coverage check in
  `xtask/src/functions/edges.rs` requiring tests for empty input, blanks, numeric-looking text,
  logicals, errors in ranges, boundary numbers and the omitted and maximum argument counts;
  verify a function added without one of those classes fails naming the class.
- [ ] 5.5 Require both date systems in date and time function tests; verify the edge check fails a
  date function tested under only one system.
- [ ] 5.6 Require Vietnamese input in text function tests with character-based assertions; verify
  the edge check fails a text function tested only with ASCII, and that a character-count
  assertion over Vietnamese text passes while a byte-count one would not.

## 6. Help, search and discovery

- [ ] 6.1 Route descriptions and argument help through the translation system in
  `crates/functions/src/help.rs`; verify every function has a description and per-argument help or
  the check fails naming the gap, that help and declared arguments correspond one to one, and that
  Vietnamese help falls back to English only where a translation is missing.
- [ ] 6.2 Add the Vietnamese help catalogue entries for the shipped functions in
  `crates/i18n/locales/vi-VN.toml`; verify the coverage report shows the function help keys
  complete for vi-VN.
- [ ] 6.3 Implement bilingual, diacritic-insensitive function search in
  `crates/functions/src/search.rs` indexing the active language's text and English; verify a
  Vietnamese description word finds an English-named function, the term without diacritics still
  finds it, and a name prefix ranks first.
- [ ] 6.4 Implement category browsing with a stable order in
  `crates/functions/src/browse.rs`; verify a category lists identically under both interface
  languages and that category names are translated while function names are not.
- [ ] 6.5 Implement the bounded recently-used list in user preferences in
  `crates/engine/src/prefs/recent_functions.rs`; verify using a function promotes it to first, the
  least recent falls off at the documented bound, and a saved workbook contains no such list.
- [ ] 6.6 Expose categories, listings, descriptions and search through the command line and the
  agent interface in `crates/engine/src/cmd/functions.rs`; verify the command line prints a
  function's name, category, arguments with help and description in the interface language, and
  that agent search returns the same ordered results as the interface.
- [ ] 6.7 Add the inert-help test in `crates/functions/tests/help_inert.rs`; verify
  instruction-phrased help text causes no action when displayed or returned to an agent, and that
  markup or command-like sequences in a translated string are shown as text.
- [ ] 6.8 Document the help surface, the search behaviour and the recently-used bound in
  `docs/function-help.md`; verify the documented bound matches the constant with a test.

## 7. Integration checks

- [ ] 7.1 Add an integration test in `crates/calc/tests/it/main.rs` evaluating a workbook that
  exercises each category, under vi-VN with semicolon separators and Vietnamese text and dates;
  verify every result matches its cited reference within tolerance.
- [ ] 7.2 Verify the unsupported path end to end: a workbook using an incomplete function and one
  using a deliberately absent function both open with their cases reported, in the interface, the
  command line and the agent interface alike.
- [ ] 7.3 Run `cargo xtask ci` and record what passed, what was skipped and why; verify the purity
  harness, the hostile sweep, the edge-coverage check and the coverage report all ran.
