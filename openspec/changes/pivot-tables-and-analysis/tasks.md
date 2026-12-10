# Tasks

## 1. Pivot cache and aggregation

- [ ] 1.1 Implement the columnar pivot cache with interned distinct values and per-record indices
  in `crates/model/src/pivot/cache.rs`; verify a cache over a table holds each distinct value once
  with Vietnamese labels unchanged, and that the distinct-item list is available without rescanning
  records.
- [ ] 1.2 Implement cache staleness tracking and reporting in
  `crates/model/src/pivot/stale.rs`; verify a source change leaves the output unchanged until
  refresh, a refresh picks it up, and staleness is reported in the interface and in automation
  results.
- [ ] 1.3 Implement the four field areas with ordering in
  `crates/model/src/pivot/layout.rs`; verify moving a field from rows to columns recomputes with
  that field across the top, a numeric field added twice yields two columns with distinct
  translated captions, and reordering row fields changes the nesting.
- [ ] 1.4 Implement aggregation over record index sets in
  `crates/engine/src/pivot/aggregate.rs`, reusing the function library's range rules; verify a
  numeric field defaults to sum, a text field to count, blanks and text are excluded from numeric
  aggregation, and a source error is reported in the affected cell rather than skipped.
- [ ] 1.5 Implement subtotals and grand totals from the record sets in
  `crates/engine/src/pivot/totals.rs`; verify an average grand total differs from the average of
  displayed subtotals on data where it should, subtotals toggle per field, and a field set to show
  two subtotal functions yields two rows with translated captions.
- [ ] 1.6 Add the aggregation correctness test suite in
  `crates/engine/tests/pivot_aggregation.rs` with cases where sum-of-subtotals and
  aggregate-of-records disagree; verify every case asserts the record-based answer.
- [ ] 1.7 Implement the cache limits in `crates/model/src/pivot/limits.rs`; verify a source
  exceeding the documented record or distinct-item count fails naming the limit before building the
  cache.
- [ ] 1.8 Document the cache model, the aggregation basis and the limits in `docs/pivot-tables.md`;
  verify the documented limits match the constants with a test.

## 2. Pivot item ordering, filtering and display variants

- [ ] 2.1 Implement item sorting by label with locale collation, by a value field, and by a manual
  order in `crates/engine/src/pivot/order.rs`; verify Vietnamese place names sort in vi-VN order,
  descending by a value column puts the largest first, a manual order survives a refresh with the
  same items, and a newly introduced item is placed by the documented rule and reported.
- [ ] 2.2 Implement per-field item inclusion and label and value filters in
  `crates/engine/src/pivot/filter.rs`; verify excluding items removes their records, a label
  filter restricts by text match under locale rules, and a value filter restricts by the aggregated
  value.
- [ ] 2.3 Implement the display variants as a second pass over the aggregated grid in
  `crates/engine/src/pivot/display.rs`; verify percentage-of-column cells sum to one hundred
  percent, a running total accumulates in the current item order, a rank variant orders correctly,
  and a zero base reports the division error rather than showing zero or blank.
- [ ] 2.4 Implement date and numeric grouping as derived fields in
  `crates/engine/src/pivot/group.rs` using the core serial module and locale formatting; verify
  year-and-month grouping yields two levels with Vietnamese month names under vi-VN, numeric bands
  use the stated width with locale-formatted labels, and non-date values land in a reported other
  band named in the result.
- [ ] 2.5 Implement calculated fields and items evaluated against aggregated values in
  `crates/engine/src/pivot/calculated.rs`; verify a ratio field divides the aggregates rather than
  aggregating the ratios on data where the two differ, a calculated item adds a row while leaving
  the originals, and a field referring to a missing field is reported broken with the unknown-name
  error in its cells.
- [ ] 2.6 Document the display variants, the grouping rules and the calculated-field basis in
  `docs/pivot-tables.md`; verify the documented basis is asserted by the calculated-field test.

## 3. Pivot layout, refresh, drill and structural behaviour

- [ ] 3.1 Implement the compact, outline and tabular layout forms with repeated labels and blank
  rows in `crates/engine/src/pivot/form.rs`; verify switching to tabular gives each row field its
  own column and that repeated-label and blank-row settings take effect.
- [ ] 3.2 Implement empty-cell and error-cell text and the preserve-formatting option in
  `crates/engine/src/pivot/present.rs`; verify a custom empty-cell text appears where there are
  no records, and that manually applied formats survive a refresh when preservation is enabled.
- [ ] 3.3 Implement the managed output range with conflict refusal in
  `crates/engine/src/pivot/output.rs`; verify a refresh that would grow over existing content fails
  naming the conflicting cells with the previous output intact.
- [ ] 3.4 Implement drill-through in `crates/engine/src/pivot/drill.rs`; verify a drill produces
  the contributing records with the cache's field names as headers, a stale cache is flagged on the
  drill result, and automation can request a drill and receive the records.
- [ ] 3.5 Add pivot source, output and cache ranges to the structural rewrite pass; verify an
  insertion inside the source grows it and a refresh includes the new rows, and that the structural
  coverage test lists all three among the visited subsystems.
- [ ] 3.6 Implement the pivot commands with headless listing in
  `crates/engine/src/cmd/pivot.rs`; verify an automation client can create a pivot table over a
  table and assign fields, and that reading one reports the source, field assignments with order,
  aggregations, display variants and filters.
- [ ] 3.7 Implement unsupported-source reporting for external connections and multidimensional
  models in `crates/engine/src/pivot/unsupported.rs`; verify a file's externally-sourced pivot
  table is reported as an unsupported source with its location and is not rebuilt from nothing.

## 4. Slicers and timelines

- [ ] 4.1 Implement slicer and timeline objects with cache-level filter state in
  `crates/model/src/pivot/slicer.rs`; verify one slicer connected to two pivot tables filters
  both, connections are listed and editable, and disconnecting leaves that pivot table's other
  filters intact.
- [ ] 4.2 Implement slicer item listing with locale collation, no-data marking and clear-filter in
  `crates/engine/src/pivot/slicer_items.rs`; verify Vietnamese items list in vi-VN order, items
  with no data under other filters are marked with show-or-hide honoured, clearing restores every
  item, and deselecting everything yields the documented empty result with the exclusion reported.
- [ ] 4.3 Implement timelines with granularity and contiguous range selection in
  `crates/engine/src/pivot/timeline.rs`; verify selecting three months filters to them, a
  granularity change to quarters covers the previously selected months with the change reported,
  Vietnamese period labels are used under vi-VN, and a non-date field is refused with a translated
  message.
- [ ] 4.4 Implement the report filter area and the per-item report action in
  `crates/engine/src/pivot/report_filter.rs`; verify a single filter item restricts the report,
  the show-pages action creates one sheet per item with the count reported, and multiple selection
  is indicated rather than showing one item.
- [ ] 4.5 Apply the visual object requirements to filter surfaces; verify anchoring moves a slicer
  on insertion, the accessibility check lists a slicer lacking alternative text, and a theme change
  restyles it unless overridden.
- [ ] 4.6 Implement keyboard operability and announcements for filter surfaces in
  `crates/ui/src/pivot/slicer_keys.rs`; verify keyboard toggling changes the selection with no
  focus trap, assistive technology reports each button's role, translated name and selected state,
  and a keyboard-driven filter change is announced through a live region.
- [ ] 4.7 Implement the filter surface commands with headless selection read and write in
  `crates/engine/src/cmd/slicer.rs`; verify setting a slicer's items recomputes the connected
  pivot tables with the new selection reported, and that reading a timeline returns its field,
  granularity and range.

## 5. Goal seeking, data tables and scenarios

- [ ] 5.1 Implement the shared `SolveOutcome` enum in
  `crates/engine/src/whatif/outcome.rs` with the optimal, feasible, infeasible, limit-reached and
  out-of-scope variants; verify a test asserts a caller cannot read a solution without matching the
  variant.
- [ ] 5.2 Implement goal seeking in `crates/engine/src/whatif/goal_seek.rs`; verify a monotonic
  reachable target converges within tolerance with the iteration count reported, an unreachable
  target reports non-convergence with the closest value and a restorable original, an automation
  non-convergence restores the input unless keeping was requested, and a non-formula target or an
  unrelated input cell is refused with the reason.
- [ ] 5.3 Implement one- and two-variable data tables in
  `crates/engine/src/whatif/data_table.rs`; verify each row of a one-variable table holds its
  input's result, a two-variable grid fills every interior cell, editing the referenced formula
  recomputes the table, and an erroring combination holds its error while the rest compute.
- [ ] 5.4 Implement scenarios with summary reports in
  `crates/engine/src/whatif/scenario.rs`; verify showing a five-cell scenario undoes in one step,
  a summary over three scenarios and two result cells produces a sheet with translated headings, a
  scenario whose changing cell was deleted is reported broken and refuses to show, and Vietnamese
  names and comments round-trip.
- [ ] 5.5 Store scenario and data table definitions in the workbook and include them in the
  structural rewrite pass; verify a round trip preserves them, a two-variable table recomputes to
  the same results after reopening, and a fully deleted reference leaves the definition reported
  broken.

## 6. The constrained optimizer

- [ ] 6.1 Implement the optimizer model — objective, goal, variables, constraints including bounds,
  equalities, inequalities, integer and binary — in `crates/model/src/whatif/solver_model.rs`;
  verify several named models per sheet round-trip through a save and reopen with options intact.
- [ ] 6.2 Implement the linear continuous method in
  `crates/engine/src/whatif/solver/linear.rs`; verify a feasible linear problem returns an
  optimal outcome with every constraint satisfied and the objective reported.
- [ ] 6.3 Implement integer restrictions by branch and bound with cooperative interruption in
  `crates/engine/src/whatif/solver/integer.rs`; verify an integer-restricted variable's reported
  solution is an integer, and that a long search can be interrupted leaving the session responsive.
- [ ] 6.4 Implement the smooth nonlinear local method in
  `crates/engine/src/whatif/solver/nonlinear.rs` returning the feasible variant rather than
  optimal; verify a local result is never reported as optimal and that the reason optimality is not
  proven is carried.
- [ ] 6.5 Implement problem-class detection and out-of-scope refusal in
  `crates/engine/src/whatif/solver/scope.rs`; verify a model outside the declared classes is
  refused naming why rather than returning a local result as optimal.
- [ ] 6.6 Implement independent post-search constraint verification through recalculation in
  `crates/engine/src/whatif/solver/verify.rs`; verify a solution violating a constraint beyond
  tolerance produces a reported failure naming the constraint, and that verification runs on a
  separate code path from the search.
- [ ] 6.7 Implement infeasibility and limit reporting with restoration in
  `crates/engine/src/whatif/solver/report.rs`; verify an infeasible model restores the variable
  cells and says no feasible solution was found, and that reaching the iteration or time limit is
  reported as such with the best solution carried.
- [ ] 6.8 Implement the answer and sensitivity reports in
  `crates/engine/src/whatif/solver/sheets.rs`; verify an answer report lists the objective, each
  variable's initial and final value and each constraint's value, status and slack with translated
  headings, and that a sensitivity report unsupported by the method is refused with a reason rather
  than produced empty.
- [ ] 6.9 Implement the optimizer limits in
  `crates/engine/src/whatif/solver/limits.rs`; verify exceeding the documented variable or
  constraint count fails before the search, and that exceeding the time limit stops with the limit
  reported.
- [ ] 6.10 Document the methods, their scope, their stopping criteria and their tolerances in
  `docs/what-if.md`; verify a test compares the documented criteria and tolerances with the
  constants.

## 7. Data tools

- [ ] 7.1 Implement text to columns sharing the delimited-text preview and typing code in
  `crates/engine/src/cmd/text_to_columns.rs`; verify an overwrite is reported with its cell count
  and requires confirmation with automation failing unless requested, a qualified field keeps its
  delimiter, a text-typed column keeps Vietnamese leading zeros, and fixed-width positions split by
  character rather than byte.
- [ ] 7.2 Implement duplicate removal in `crates/engine/src/cmd/remove_duplicates.rs`; verify the
  removed and remaining counts are reported, case-differing Vietnamese values are duplicates,
  diacritic-differing values are not, and a two-hundred-row removal undoes in one step.
- [ ] 7.3 Implement consolidation by position and by label in
  `crates/engine/src/cmd/consolidate.rs`; verify by-label alignment works across differently
  ordered Vietnamese labels, a label present in one source is reported as partial coverage, a
  linked consolidation updates on recalculation, and non-numeric source cells are excluded and
  reported by location.
- [ ] 7.4 Implement outline subtotals in `crates/engine/src/cmd/subtotal.rs`; verify subtotal rows
  appear at each change of a sorted Vietnamese category with translated captions and a grand total,
  the outline collapses to subtotals only, a hidden-row-respecting aggregation reflects visible rows
  with the behaviour documented, and unsorted data is warned about in the interface and reported in
  automation.
- [ ] 7.5 Implement pattern fill in `crates/engine/src/cmd/pattern_fill.rs`; verify a consistent
  pattern fills with the count reported, non-matching rows are left empty and named, no inferable
  pattern fails writing nothing, and character-based transformations keep Vietnamese diacritics
  intact.
- [ ] 7.6 Implement range-to-table and table-to-range conversion in
  `crates/engine/src/cmd/convert_table.rs`; verify header detection is reported and overridable,
  structured references are rewritten to range references in one undo step with the count reported,
  and a banded table converts to cells that keep their appearance.
- [ ] 7.7 Implement the shared skipped-and-partial result shape across every data tool in
  `crates/engine/src/analysis/effect.rs`; verify automation receives counts, skipped locations and
  reasons for each tool, each operation is a single undo step, and an operation that skipped
  anything reports warnings or a partial outcome rather than success.
- [ ] 7.8 Document the data tools, their comparison rules and their reporting in
  `docs/data-tools.md`; verify the documented duplicate-comparison rules match the implementation
  with a test.

## 8. Integration checks

- [ ] 8.1 Add an integration test in `crates/engine/tests/it/main.rs` building a Vietnamese sales
  dataset, creating a pivot table with date grouping and a calculated field, adding a slicer and a
  timeline, charting the output, then refreshing after a source change; verify staleness is
  reported before the refresh and every aggregate matches its record-based expectation.
- [ ] 8.2 Add a what-if integration test running goal seeking, a two-variable data table, three
  scenarios with a summary, and optimizer models in each problem class including an infeasible one
  and one exceeding the time limit; verify every outcome variant is exercised and none of the
  non-optimal cases reports success.
- [ ] 8.3 Run `cargo xtask ci` and record what passed, what was skipped and why; verify the
  aggregation correctness suite, the constraint verification path and the structural coverage test
  all ran.
