# Proposal

## Why

Nobody adopts a spreadsheet whose functions are nearly right. A user's existing workbooks are
full of function calls, and a workbook that opens with the wrong total is worse than one that does
not open. The function library is also the largest single body of work in the product and the
easiest to get superficially wrong: a function can look correct on a tidy example and disagree on
blanks, text that looks numeric, errors inside a range, or an argument omitted in the middle.
Specifying the registry, the argument-handling rules and the coverage obligations before writing
hundreds of functions is what keeps those disagreements from accumulating one function at a time.

## What Changes

- Introduce the **function registry**: each function declared with its name, category, arity
  including optional and repeating arguments, the shape each argument takes, whether it is
  volatile, and a translated description — enumerable at run time so the interface, the command
  line and the agent interface all discover the same catalogue.
- Define the **shared argument rules** every function inherits: how blanks, text, logicals and
  errors are treated in a range argument versus a direct argument, how an omitted middle argument
  differs from an omitted trailing one, and how a scalar function lifts over an array.
- Define the **coverage obligation by category** — the categories VietCell ships, how a function's
  presence is measured, and the rule that a function which is present but incomplete must say so
  rather than return a plausible number.
- Define **function help and discovery**: translated descriptions and per-argument help, the
  category listing, search by name and by description in Vietnamese and English, and the
  recently-used list — with function *names* kept untranslated because they are an interchange
  contract.
- Define the **accuracy and testing obligation**: every function has cases covering its documented
  edge behaviour, numerical functions state their accuracy expectations, and statistical and
  financial results are checked against independently computed references.

## Capabilities

### New Capabilities
- `calc/function-registry`: how a function is declared, what the engine guarantees about its
  arguments and results, the shared argument-handling rules, and volatility declaration.
- `calc/function-coverage`: the categories VietCell covers, how coverage is measured and
  reported, the accuracy and testing obligation, and the rule for reporting an incomplete
  function honestly.
- `calc/function-help-and-discovery`: translated descriptions and argument help, categories,
  bilingual search, and the recently-used list.

### Modified Capabilities
<!-- None. This change populates the call mechanism `calc/evaluation` already specifies. -->

## Impact

- Creates `crates/functions` (layer 1) and the function-catalogue commands in `crates/engine`.
- Function names and argument orders become a compatibility surface: once shipped, changing one is
  **BREAKING** for every workbook that uses it.
- Establishes the coverage report that `cargo xtask` produces and that the project's parity
  documentation reads.
- Depends on `formula-engine` for how a call is parsed and how arguments are shaped, on
  `locale-and-number-formats` for text, date and currency behaviour, and on
  `workbook-model-and-editing` for the ranges, names and tables functions read.

## Out of scope

- The individual semantics of every function. The specs here fix the registry, the shared rules,
  the coverage obligation and the help surface; each function's own behaviour is implemented and
  tested against public documentation under the coverage obligation, and a function whose
  behaviour needs a design decision gets its own change.
- Functions that reach outside the workbook — web requests, external data connections, cube
  queries. They are named as deliberately absent in the coverage capability and owned by a later
  change; shipping them as stubs that return a plausible value is forbidden here.
- The Insert Function dialog, the formula autocomplete and the argument tooltip —
  `ui-shell-and-accessibility` builds them on this change's help surface.
- PivotTable aggregation and the analysis tools — `pivot-tables-and-analysis`.
