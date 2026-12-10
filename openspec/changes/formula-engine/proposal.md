# Proposal

## Why

Everything before this change stores data. A spreadsheet earns its name when a cell can compute
from other cells, and when changing one number updates the hundred cells that depend on it
without recomputing the sheet. That means a parser that agrees with the formula language users
and files already carry, an evaluator with the documented coercion and array semantics, and a
dependency graph that recalculates the right cells in the right order. These are also the parts
where "nearly right" is worst: a formula that silently computes the wrong answer is worse than one
that fails.

## What Changes

- Introduce the **formula language**: tokenizing and parsing to a syntax tree, the operator set
  and its precedence, literals, references, ranges, unions and intersections, defined names,
  structured table references, function calls, and array constants.
- Introduce **locale-aware entry and interchange-stable storage**: a formula is typed with the
  locale's argument separator and decimal separator, and stored in the interchange form, so a
  file written in Vietnam opens correctly anywhere.
- Introduce **formula printing**: a formula renders back to text in A1 or R1C1 notation and in a
  stated dialect, so the formula bar, the file writers and automation all produce consistent text.
- Introduce **reference adjustment**: how references change when a formula is copied, filled, or
  moved, and when rows, columns, cells or sheets are inserted or deleted.
- Introduce **evaluation**: operand resolution, the documented coercion rules, errors as values,
  names and table references, the special forms whose arguments are not plain values, and the
  bindings of local variables and user-defined lambdas.
- Introduce **dependency-driven recalculation**: a dependency graph including whole-range
  dependents, dirty marking, topological evaluation, volatile functions, cycle detection, and the
  iterative-calculation setting for deliberate circularity.
- Introduce **dynamic arrays**: a formula returning an array spills into neighbouring cells,
  reports a blocked spill, lifts scalar functions over arrays, and applies implicit intersection
  where the documented behaviour requires it.

## Capabilities

### New Capabilities
- `calc/formula-syntax`: the formula language — tokens, grammar, precedence, references, names,
  structured references, array constants — plus locale-aware entry and interchange-stable storage.
- `calc/formula-printing`: rendering a parsed formula back to text in a chosen notation and
  dialect, and the round-trip guarantee between parsing and printing.
- `calc/reference-adjustment`: how references are rewritten by copy, fill, move and structural
  insert and delete, including what becomes a reference error.
- `calc/evaluation`: evaluating a formula to a value — operand resolution, coercion, error
  handling, names and tables, special forms, local bindings and lambdas.
- `calc/dependency-recalculation`: the dependency graph, dirty propagation, evaluation order,
  volatility, cycle detection and iterative calculation.
- `calc/dynamic-arrays`: array results, spilling and its failure modes, array lifting of scalar
  operations, and implicit intersection.

### Modified Capabilities
<!-- None. The foundation's value model and the model's cell storage are used as specified. -->

## Impact

- Creates `crates/formula` (layer 1) and `crates/calc` (layer 2), and adds the formula-entry and
  recalculation commands to `crates/engine`.
- The syntax tree's shape is consumed by the function library, the file formats and the formula
  bar, so changing it after those land is **BREAKING**.
- Recalculation performance is the product's most visible performance characteristic; this change
  establishes the benchmarks later changes must not regress.
- Depends on `locale-and-number-formats` for the argument separator and the decimal separator at
  entry, and on `workbook-model-and-editing` for the cells, names and tables being referenced.

## Out of scope

- The worksheet functions themselves — `function-library`. This change specifies how a function
  call is parsed, how its arguments are resolved and how its result is handled; the catalogue of
  functions and their individual semantics are that change's.
- Reading and writing formulas in files — `file-formats-print-and-export` uses this change's
  parser and printer.
- The formula bar, reference colouring, autocomplete and the formula auditing interface —
  `ui-shell-and-accessibility`.
- Multi-threaded or incremental-across-sessions recalculation. Single-threaded recalculation is
  specified here; parallelism is a later change that must not change results.
