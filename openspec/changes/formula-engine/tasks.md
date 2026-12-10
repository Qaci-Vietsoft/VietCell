# Tasks

## 1. Tokenizer and syntax tree

- [ ] 1.1 Create `crates/formula` (`vietcell-formula`, layer 1) with the token kinds and
  tokenizer in `src/lex.rs`, taking a `Dialect` for separators; verify tokens are produced for
  references, names, literals, operators and brackets, and that a doubled quote inside a text
  literal yields one quote character.
- [ ] 1.2 Define the `Dialect` type and the interchange and locale dialects in
  `crates/formula/src/dialect.rs`; verify the interchange dialect uses a comma argument separator
  and a dot decimal separator, and that a vi-VN dialect uses a semicolon and a comma.
- [ ] 1.3 Define the syntax tree in `crates/formula/src/ast.rs` with nodes for literals,
  references with anchor flags, names, structured references, function calls, operators, array
  constants and the reference-error node; verify the tree is constructible and comparable for
  equivalence in tests.
- [ ] 1.4 Add the fuzz target and hostile-input corpus in `crates/formula/fuzz/` and
  `crates/formula/tests/hostile.rs` (unbalanced brackets, a million operators, embedded NUL, very
  long quoted strings, deep parentheses); verify every case returns an error and none panics or
  overflows the stack.

## 2. Parser

- [ ] 2.1 Implement precedence-climbing parsing over an explicit stack in
  `crates/formula/src/parse.rs` with the full operator set; verify multiplication binds tighter
  than addition, unary minus binds tighter than exponentiation, comparison is lowest, and
  parentheses are retained where they change the result.
- [ ] 2.2 Implement reference, range, union and intersection operands in
  `crates/formula/src/parse/refs.rs`; verify a sheet-range reference parses, a union passes both
  areas to a function, an intersection yields the overlap, and a non-overlapping intersection
  parses to a form that evaluates to the empty-intersection error.
- [ ] 2.3 Implement name and structured-reference parsing in
  `crates/formula/src/parse/structured.rs`; verify a Vietnamese column label with spaces parses,
  header and totals selectors resolve to those rows, the this-row form parses inside a table, and
  an undefined name parses rather than failing.
- [ ] 2.4 Implement literal parsing including array constants in
  `crates/formula/src/parse/literal.rs`; verify scientific notation, a doubled quote escape, a
  two-by-three array constant, an error literal, and that a ragged array constant fails naming the
  inconsistency.
- [ ] 2.5 Implement the locale-entry rules in `crates/formula/src/parse/locale.rs`; verify
  semicolon-separated arguments parse under vi-VN, a comma decimal literal parses under vi-VN,
  an ambiguous comma fails with a translated message naming the expected separator, and an
  interchange-form formula parses under any locale.
- [ ] 2.6 Implement the documented parse limits (length, depth, argument count, array size) and
  positioned errors in `crates/formula/src/parse/limits.rs`; verify exceeding depth fails naming
  the limit, a missing parenthesis reports the expected position, and the explanation is
  translated while the position stays numeric.
- [ ] 2.7 Wire typed entry to the parser in `crates/engine/src/cmd/cell_entry.rs`; verify a
  leading equals sign stores a formula, an apostrophe before one stores text, and a parse failure
  leaves the cell's previous content intact.
- [ ] 2.8 Document the grammar, the precedence table and the limits with their sources in
  `docs/formulas.md`; verify the documented limits match the enforced constants with a test.

## 3. Printer

- [ ] 3.1 Implement explicit-worklist printing in `crates/formula/src/print.rs` taking a dialect
  and a notation; verify printing a maximally nested tree succeeds or returns a size error without
  overflowing the stack.
- [ ] 3.2 Implement A1 and R1C1 printing in `crates/formula/src/print/notation.rs`; verify both
  notations describe the same references, and that R1C1 printing without a base cell fails saying
  a base is required.
- [ ] 3.3 Implement name, structured-reference and sheet-name printing with quoting in
  `crates/formula/src/print/names.rs`; verify a Vietnamese sheet name with spaces is quoted and
  reparses identically, and a Vietnamese column label prints as stored.
- [ ] 3.4 Implement reference-error printing in `crates/formula/src/print/errors.rs`; verify a
  deleted range prints as the reference-error text and reparses to the error rather than an
  address.
- [ ] 3.5 Add the round-trip property test in `crates/formula/tests/roundtrip.rs` over the formula
  corpus and the fuzzer's inputs; verify parse-print-parse yields equivalent trees, anchoring is
  preserved, and dropping redundant parentheses still reparses equivalently.
- [ ] 3.6 Add the no-drift test in `crates/formula/tests/dialect_drift.rs` asserting the display
  and interchange prints of a corpus formula differ only in separators.

## 4. Reference adjustment

- [ ] 4.1 Implement the `Transform` type covering copy offsets, moves and structural insert and
  delete in `crates/formula/src/adjust/transform.rs`; verify each transform kind is constructible
  from the parameters the engine supplies.
- [ ] 4.2 Implement copy and fill adjustment in `crates/formula/src/adjust/copy.rs`; verify a
  relative reference keeps its relationship, mixed anchoring shifts only its relative half, a
  sheet-qualified reference keeps its sheet, and a filled formula is adjusted rather than
  sequenced.
- [ ] 4.3 Implement the out-of-grid rule in `crates/formula/src/adjust/bounds.rs`; verify a
  reference shifted above the first row becomes the reference error without wrapping or clamping,
  and that an absolute reference in the same formula is untouched.
- [ ] 4.4 Implement move adjustment in `crates/formula/src/adjust/move.rs`; verify a referring
  formula follows a moved cell, a moved formula keeps its outside targets, and that the engine
  reports cells a move would overwrite before proceeding.
- [ ] 4.5 Implement insert adjustment in `crates/formula/src/adjust/insert.rs`; verify a
  reference beyond the insertion shifts, a spanning range grows, and a reference before the
  insertion is unchanged.
- [ ] 4.6 Implement delete adjustment in `crates/formula/src/adjust/delete.rs`; verify a
  reference into deleted cells errors, a spanning range shrinks and still evaluates, a fully
  deleted range errors, and a whole-column reference survives a row deletion.
- [ ] 4.7 Implement sheet-operation adjustment in `crates/formula/src/adjust/sheets.rs`; verify a
  rename to a Vietnamese name rewrites every reference with quoting in one undo step, a sheet
  deletion errors its references, and moving a sheet out of a sheet range is reported naming the
  affected formulas.
- [ ] 4.8 Apply adjustment to name definitions and keep structured references identity-based;
  verify a structured reference survives a table move with unchanged text, a name's range grows
  with an insertion, and a name whose range is fully deleted stays present and broken.
- [ ] 4.9 Report the adjustment summary from the engine's structural pass in
  `crates/engine/src/structural/report.rs`; verify a deletion that errors fifty formulas undoes in
  one step, the result reports the count and locations, and automation receives the same summary.

## 5. Evaluator

- [ ] 5.1 Create `crates/calc` (`vietcell-calc`, layer 2) with the operand model (value,
  reference, array) and the frame-stack evaluator in `src/eval.rs`; verify a reference-taking
  function receives the reference, a value-taking function receives a coerced value, and an array
  operand keeps its dimensions.
- [ ] 5.2 Wire coercion and error propagation to the core value model in
  `crates/calc/src/eval/coerce.rs` with no second implementation; verify locale-parsing text
  coerces, the first error in argument order wins, an error-inspecting function is still called,
  and a test asserts the coercion paths call into `vietcell-core`.
- [ ] 5.3 Implement the operators in `crates/calc/src/eval/ops.rs`; verify division by zero gives
  the division error rather than infinity, Vietnamese case-differing text compares equal, and an
  overflowing result gives the invalid-number error.
- [ ] 5.4 Implement determinism and purity guarantees in `crates/calc/src/eval/mod.rs`; verify a
  non-volatile formula evaluates identically twice, the corpus evaluation modifies no cell, name,
  style or setting, and two independent formulas give the same results in either order.
- [ ] 5.5 Implement name and structured-reference resolution at evaluation time in
  `crates/calc/src/eval/resolve.rs`; verify a changed name definition is picked up, a structured
  aggregate includes rows added to its table, and a deleted table errors its structured
  references.
- [ ] 5.6 Implement the special forms in `crates/calc/src/eval/special.rs` — conditional
  selection, reference from text, reference offsetting, hidden-row-aware aggregation, error
  trapping; verify only the taken branch is evaluated, a text-built reference resolves at
  evaluation with an invalid address erroring, and a trapping wrapper substitutes its fallback.
- [ ] 5.7 Implement local bindings and lambdas in `crates/calc/src/eval/bind.rs`; verify a bound
  expression used twice is evaluated once, shadowing is scoped to the formula, a lambda applied per
  element returns a same-shaped array, and recursion past the depth limit gives the
  invalid-number error naming the limit.
- [ ] 5.8 Implement the evaluation limits and the cooperative interruption check in
  `crates/calc/src/eval/limits.rs`; verify an oversized intermediate array errors naming the
  limit, the hostile-formula corpus neither panics nor overflows, and an interrupted recalculation
  leaves computed values with the remainder still marked dirty.

## 6. Dependency graph and recalculation

- [ ] 6.1 Implement the graph with cell nodes and range nodes in
  `crates/calc/src/graph/mod.rs`; verify entering a formula records both inputs, editing it swaps
  the dependency, and clearing it removes every edge.
- [ ] 6.2 Implement the range-containment index in `crates/calc/src/graph/ranges.rs` behind a
  `mark_dirty(cell)` interface; verify a whole-column aggregate holds one edge by memory
  assertion, a write inside the column marks it dirty, and a write elsewhere does not.
- [ ] 6.3 Implement dirty propagation in `crates/calc/src/graph/dirty.rs`; verify only dependents
  are evaluated by instrumented counter, transitive dependents update, and the deduplicating
  visited set prevents repeated work.
- [ ] 6.4 Implement the explicit-stack topological evaluation and on-stack cycle detection in
  `crates/calc/src/graph/order.rs`; verify a chain evaluates correctly in one pass, two
  differently-built copies of a model agree on every value, and a dependency chain at the maximum
  depth completes or reports the depth limit without overflowing.
- [ ] 6.5 Implement cycle reporting in `crates/calc/src/graph/cycles.rs`; verify a self-reference
  is caught naming the cell with no hang, an indirect three-cell cycle lists all three, and the
  message is Vietnamese under a Vietnamese interface with unchanged cell references.
- [ ] 6.6 Implement iterative calculation in `crates/calc/src/graph/iterate.rs` with the maximum
  count and change threshold; verify a converging cycle stops on the threshold and says so, a
  non-converging one stops at the count and reports the limit rather than convergence, and the
  setting is off in a new workbook.
- [ ] 6.7 Implement volatility handling in `crates/calc/src/graph/volatile.rs`; verify a
  clock-reading formula changes across passes, dependents of a volatile formula recalculate every
  pass, and a test asserts no undeclared function reads the clock or the random source.
- [ ] 6.8 Implement calculation mode and the full-recalculation command in
  `crates/engine/src/cmd/calc.rs`; verify manual mode marks dependents stale in the interface and
  in automation, full recalculation re-evaluates everything by counter, and automation can set and
  read the mode.
- [ ] 6.9 Implement the graph limits in `crates/calc/src/graph/limits.rs`; verify exceeding the
  total edge limit fails naming it with the workbook left consistent.
- [ ] 6.10 Add recalculation benchmarks in `crates/calc/benches/recalc.rs` for a dependency chain,
  an aggregate-heavy sheet and a wide independent sheet; verify the benchmark records baselines
  that later changes compare against.
- [ ] 6.11 Document the graph, the recalculation order, volatility, cycles and iterative
  calculation in `docs/recalculation.md`; verify the documented limits match the constants with a
  test.

## 7. Dynamic arrays and spilling

- [ ] 7.1 Implement array operands and shape broadcasting in
  `crates/calc/src/array.rs`; verify a range times a scalar lifts, a row plus a column broadcasts
  to a rectangle, mismatched same-orientation shapes error, and an error element is preserved per
  element.
- [ ] 7.2 Implement the spill record in `crates/model/src/spill.rs` as an anchor-owned range;
  verify a five-value result shows across five cells with only the anchor holding a formula,
  typing into a non-anchor spilled cell is refused with a translated explanation, and clearing the
  anchor blanks the range.
- [ ] 7.3 Implement blocked-spill detection and reporting in
  `crates/calc/src/spill/block.rs`; verify an obstruction gives the blocked-spill error leaving the
  obstruction untouched, the first obstructing cell is named, clearing it restores the spill, and
  spilling past the grid is blocked naming the bound.
- [ ] 7.4 Implement spill resizing in `crates/calc/src/spill/resize.rs`; verify shrinking
  releases cells, growth into an obstruction blocks and clears the previous values, and a resize
  undoes together with its triggering edit.
- [ ] 7.5 Implement anchor-notation spill references in
  `crates/formula/src/parse/spill_ref.rs` and their resolution in `crates/calc`; verify an
  aggregate over a spill grows with it without editing the formula, and that the notation on a
  non-spilling cell gives the reference error.
- [ ] 7.6 Implement implicit intersection as a parser-marked call-site property in
  `crates/formula/src/parse/intersect.rs` and `crates/calc/src/eval/intersect.rs`; verify a
  documented context intersects to the formula's own row, a non-documented context lifts and
  spills, and a formula outside the referenced rows errors.
- [ ] 7.7 Implement array and spill size limits in `crates/calc/src/spill/limits.rs`; verify an
  oversized spill errors naming the limit with no allocation attempted, and that a test compares
  the documented limits with the constants.
- [ ] 7.8 Include spill ranges in the structural rewrite pass's coverage test; verify a new
  structural operation that does not handle spills fails that test.
- [ ] 7.9 Expose spill extent and block reasons through automation in
  `crates/engine/src/cmd/spill.rs`; verify automation reading a spilling cell reports the anchor
  formula, range and values, and that entering an obstructed formula returns a blocked-spill
  outcome naming the cell rather than success.
- [ ] 7.10 Document spilling, lifting, broadcasting and implicit intersection with its enumerated
  contexts in `docs/dynamic-arrays.md`; verify every listed context is marked by the parser, with
  a test driving the doc's list.

## 8. Integration checks

- [ ] 8.1 Add an integration test in `crates/calc/tests/it/main.rs` building a model with
  Vietnamese names and tables, entering formulas under vi-VN with semicolon separators, saving the
  interchange form, reloading and recalculating; verify every value matches and the stored formulas
  use commas.
- [ ] 8.2 Add a structural-edit integration test exercising insert, delete, move, rename and sheet
  deletion across formulas, names, conditional ranges, tables and spills; verify each reports its
  summary, undoes in one step, and leaves the workbook identical to its starting state.
- [ ] 8.3 Run `cargo xtask ci` and record what passed, what was skipped and why; verify the fuzz
  corpus and the hostile-formula sweep both ran and that the layer check reports `crates/formula`
  free of model and interface dependencies.
