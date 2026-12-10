# Design

## Context

See `proposal.md` — Why. The dependency graph and recalculation come from `formula-engine`; the value
model the results become from `foundation-core-and-command-model`; the round-trip of Python content
from `file-formats-print-and-export`; the private vulnerability process from
`automation-cli-mcp-and-sandbox`.

This is the only change in the project that **executes content that arrived in a file**. Every other
change refuses to: macros are preserved unexecuted, scripts are command lists with no expressions,
the assistant proposes and the user applies. So the design is mostly a boundary specification, and
the feature is what fits inside it.

## Goals / Non-Goals

**Goals:**

- A boundary with no relaxation setting: no network, no filesystem, no process, no host access, ever.
- Consent that a file cannot grant itself, per workbook rather than per installation.
- A Python cell that is an ordinary dependency-graph node, so recalculation needs no special case.
- Honest states: not-run is visibly not a value, a stale cached value is never shown as current.

**Non-Goals:**

- A scripting or extension language. Python computes a cell value; it cannot call commands or write
  cells.
- Third-party packages, a package manager, an environment. A declared module list, refusals by name.
- Any opt-in for network or file access. Its absence is the feature.
- Running existing macro code. That stays preserved and unexecuted.

## Decisions

### Consent is per workbook, and content cannot grant it

Two gates: the mode (an installation setting, off by default) and a per-workbook decision. Both are
required. A workbook's own content — cells, comments, sheet names, the Python source itself — can
never enable either, which a test asserts over the same injection surface the assistant uses.

Per-workbook rather than per-installation because the threat is a specific file from a specific
sender. An installation-wide "allow Python" would make the second file as dangerous as the first.

### Presence is reported even when nothing runs

Opening a workbook with Python cells reports their count and location regardless of mode or consent.
A user who does not know a file carries code cannot make a decision about it, and silence here is
the same failure as a silent partial import.

### The sandbox denies by construction, with no relaxation path

No network, no filesystem, no process, no environment, no host interfaces — enforced by the sandbox
host, and a test asserts that no documented option and no registered command grants any of them. The
exposed name surface is enumerated and compared against a documented list, so an added name fails a
build.

That last check is the important one. Sandboxes leak by accretion: a helper exposed for convenience
becomes a path out. Enumerating the surface turns accretion into a failing test.

*Alternative considered:* a permission model where a workbook may request file access. Rejected
outright. The value of the boundary comes from it being unconditional; a request dialog becomes a
habit users click through.

### Inputs are declared, and the declaration is the dependency edge

A cell names its input ranges; those names bind to values inside the sandbox; those same ranges are
the cell's edges in the dependency graph. One declaration serves both, so a Python cell cannot read
something it did not declare *and* cannot fail to be recalculated when something it reads changes.

This is what makes Python cells ordinary graph nodes: topological order, dirty propagation and cycle
detection all work with no special case, and a cycle through a Python cell is reported like any
other.

### Non-volatile cells cannot see the clock or randomness

Determinism is a property the graph relies on: a non-volatile node re-run with unchanged inputs must
give the same answer, or incremental recalculation produces different numbers on every pass. So the
clock and the random source are unavailable unless the author declares the cell volatile, in which
case it re-runs every pass like any volatile function.

### Not-run is a distinct cell state, not a blank and not a stale number

A cell that did not execute shows a not-run state with its reason, and its dependents report
depending on an unrun cell rather than computing from a cached value. Showing the last computed
number as though current would be the project's prohibited failure — a plausible value that is not
the result of the stated computation.

The stale-cache question is a real decision: the file format carries a last-computed value. The spec
requires it to be either marked stale or withheld, and documented — never presented as current.

### Resource limits are per cell and per recalculation

Per-cell time, memory and output size, plus a total time across all Python cells in one pass.
Per-cell alone is not enough: a hundred cells each just under the limit makes a workbook that takes
minutes to open. Reaching the total stops the pass, marks the remaining cells not-run with that
reason, and tells the user.

Interruption is cooperative, as it is for recalculation generally, so it works single-threaded and in
constrained builds.

### Executions are isolated from one another

No shared mutable module state between cells, nothing persisted between executions. Two cells using
the same variable name do not see each other's values. Shared state would make results depend on
evaluation order, which the graph is free to change.

### Platform support is reported, not assumed

Where the sandbox cannot be enforced — potentially the browser build — the mode reports itself
unavailable and cells show not-run. A test compares the documented platform support against where
the mode reports available. Shipping a weaker sandbox on one platform while claiming the same
guarantees would be the worst outcome of this change.

### An escape is a vulnerability, with a suite

Reaching the network, the filesystem, a process, host memory or another cell's state is an escape,
handled through the private channel like a filesystem containment defect, fixed with a regression
case added to an escape suite that runs in continuous integration.

### The runtime's licence is checked before the dependency lands

A Python runtime is a large dependency with its own components. Its licences must be on the permitted
list and its provenance in the attribution file, or the build fails — the rule the project already
has, applied to its biggest dependency yet.

## Risks / Trade-offs

- **This is the project's largest new attack surface, by far.** → Unconditional denials with no
  relaxation path, an enumerated exposed surface, an escape suite, and the vulnerability process.
  The honest summary is that the sandbox is the feature; Python is the payload.
- **Consent fatigue would defeat the per-workbook gate.** → The decision is per workbook and the
  presence report tells the user what they are deciding about; there is no "always allow".
- **A heavy runtime affects startup and binary size.** → Load it lazily on first execution, and keep
  the mode off by default so an installation that never uses it never pays.
- **Resource limits will cut off legitimate long computations.** → Limits are documented and
  reported by name, and a timeout is distinguishable from an error so the user knows to restructure
  rather than debug.
- **The stale cached value is a trap.** → Marked stale or withheld, documented, and dependents report
  the dependency rather than computing from it.
- **A weaker sandbox on one platform would be worse than no feature there.** → Report unavailable
  rather than degrade, with a test tying documentation to behaviour.
- **Python cells make workbooks less portable.** → They do; the presence report and the inspection
  report both name them, and the not-run state makes it obvious rather than silent.

## Migration Plan

No migration. Order: the sandbox host, its denials, its enumerated surface and the escape suite land
**first and alone** — before a single Python cell can be entered, so the boundary exists before
anything can run inside it. Then consent and the presence report. Then the cell type, its declared
inputs and its graph integration. Then resource limits and the not-run states. Platform reporting
last, once there is something whose availability to report.

## Open Questions

- The declared module list's contents. Deferrable: the spec requires a declared list with refusals by
  name, not a particular set.
- Whether a rectangular return spills as a dynamic array or is refused. Deferrable in form only: the
  spec requires the behaviour documented, and spilling would reuse the existing spill rules.
- Whether the browser build can enforce the sandbox. Genuinely open, and the spec handles either
  answer by requiring honest reporting rather than assuming.
