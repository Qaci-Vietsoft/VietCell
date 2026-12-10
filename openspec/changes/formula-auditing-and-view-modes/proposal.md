# Proposal

## Why

A spreadsheet's hardest moment is not writing a formula; it is being handed someone else's workbook
with a total that is wrong and no idea why. Everything specified so far computes correctly and
reports its own failures, but nothing helps a user *investigate*: there is no way to see which cells
feed a total, to see every formula at once, to step through a nested expression, or to watch a cell
while editing elsewhere. For a product aimed at people who inherit spreadsheets from colleagues,
that is the gap between usable and trusted.

Two smaller gaps sit beside it. The sheet is only ever shown one way, with no page-oriented view, so
a user laying out a report prints to find out what it looks like. And there is no way to ask what a
workbook actually contains before sending it to someone — hidden sheets, author names, external
links — which matters for both correctness and privacy.

## What Changes

- Introduce **formula auditing**: tracing which cells a formula reads and which formulas read a
  cell, showing formulas instead of results across a sheet, a background check that lists suspicious
  formulas with a reason, stepping through a nested formula's evaluation, and watching chosen cells
  while working elsewhere.
- Introduce **view modes**: the normal view, a page-oriented view showing margins and page
  boundaries, a page-break view where breaks can be dragged, saved named views that restore a
  workbook's display settings, and a personal view of filters and sorts that does not disturb other
  people's.
- Introduce **workbook inspection**: a report of what a workbook contains and costs — counts,
  hidden content, external references, author names and other identifying detail — with the ability
  to remove what the user chooses before sharing.

## Capabilities

### New Capabilities
- `ui/formula-auditing`: tracing precedents and dependents, showing formulas, the formula check,
  step evaluation, and the watch list.
- `ui/view-modes`: the display modes, saved named views, and the personal filter view.
- `ui/workbook-inspection`: the content and cost report, the identifying-detail report, and removal
  on request.

### Modified Capabilities
<!-- None. Auditing reads the dependency graph and the parse tree as they are already specified;
     view modes read the print settings `io/print-layout` already defines. -->

## Impact

- Adds auditing, view-mode and inspection modules to `crates/ui`, plus the queries they need on
  `crates/calc`'s dependency graph and `crates/formula`'s parse tree, exposed as commands.
- Formula auditing is the first feature that reads the dependency graph for a purpose other than
  recalculation, which tests whether that graph is queryable rather than only traversable.
- Workbook inspection is the first feature whose purpose is to find and remove personal data,
  which is a privacy obligation the project states but has had no surface for.
- Depends on `formula-engine` for the graph and the parse tree, `file-formats-print-and-export` for
  the page settings the page views display, and `ui-shell-and-accessibility` for the shell these
  surfaces live in.

## Out of scope

- A dependency diagram drawn as a graph of boxes and arrows. Tracing here marks cells and lists
  references; a visual graph is a later addition on the same queries.
- Changing how recalculation works. Auditing observes the graph; it does not alter evaluation.
- Collaborative views that other people can see. The personal filter view here is local to one
  user; anything shared needs the identity and synchronization that `sharing-and-version-history`
  and a later collaboration change own.
- Removing personal data automatically, on save or on export. Inspection reports and removes only
  what the user chooses, because silently stripping a workbook's authorship is also a surprise.
- A macro or script debugger. Stepping here walks one formula's evaluation; script stepping already
  exists in `automation/scripts-and-recording`.
