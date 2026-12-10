# Proposal

## Why

Some work does not fit a formula. A teacher computing a grade distribution, an analyst fitting a
curve, a student doing a statistics assignment — each reaches a point where a formula becomes a
chain of helper columns and the sheet stops being readable. A cell that holds a few lines of Python
and returns a value is a well-proven answer to that, and for Vietnamese students it is also the
language they are already taught.

The hazard is obvious. Running code from a file someone sent you is how spreadsheets became a
malware vector. So this change is mostly a specification of a boundary: what the code can reach,
what it cannot, what the user is asked before anything runs, and what happens to a workbook
containing Python when it is opened by someone who never asked for it.

## What Changes

- Introduce **Python cells**: a cell whose content is Python returning a value, taking declared
  ranges as inputs, evaluated by the dependency graph like any other formula, with results that are
  ordinary cell values.
- Introduce the **Python sandbox**: a documented isolation boundary — no network, no filesystem, no
  process creation, no access to the host or to other cells except the declared inputs — with
  resource limits on time, memory and output size, enforced rather than requested.
- Define the **consent and provenance rules**: the mode is off by default, a workbook from outside
  never runs code without the user's explicit per-workbook decision, and a workbook carrying Python
  is reported on open whether or not the mode is on.
- Define the **honest-reporting rules**: a Python cell that did not run says so, a cell that failed
  reports the error with its line, and nothing is ever presented as a computed value when it was not.

## Capabilities

### New Capabilities
- `calc/python-cells`: what a Python cell is, how it takes inputs and returns a value, how it
  participates in recalculation, and how it reports not running or failing.
- `platform/python-sandbox`: the isolation boundary and its resource limits, the consent and
  provenance rules, and the verification that the boundary holds.

### Modified Capabilities
<!-- None. A Python cell is new cell content evaluated through the dependency graph
     `calc/dependency-recalculation` already specifies; its purity obligations are stated here
     rather than by changing `calc/function-registry`. -->

## Impact

- Creates `crates/python` at layer 1 and a sandbox host beside the engine; adds a Python runtime
  dependency whose licence must be on the permitted list before it is added.
- Introduces the project's **first execution of content that came from a file**, which every
  previous change has forbidden — macros are preserved unexecuted, scripts are command lists, the
  assistant proposes rather than acts. The boundary is therefore specified before the feature.
- The sandbox is a security boundary: a defect in it is a vulnerability reported privately, like a
  filesystem containment defect.
- Depends on `formula-engine` for the dependency graph and recalculation, `foundation-core-and-command-model`
  for the value model the results become, and `file-formats-print-and-export` for how Python content
  round-trips.

## Out of scope

- A general scripting or extension language for VietCell itself. Python here computes a cell value;
  it cannot call commands, change other cells, or drive the application.
- Importing third-party Python packages, a package manager, or a virtual environment. The available
  library surface is a declared list, and anything else is refused by name.
- Network access or file access from Python, under any setting. There is no option to enable them;
  that is the point of the boundary.
- Running the macro code that existing files carry. `io/spreadsheet-package` preserves it
  unexecuted, and that does not change.
- Python in the browser build, unless the sandbox can be shown to hold there; the capability states
  the platform support honestly rather than assuming it.
