# Proposal

## Why

The user reported testing the real exe and finding many buttons that "do nothing" (bấm nút
không tác dụng), plus a UI that feels hard to use. Reading `crates/ui/src/shell/status.rs`
found a likely cause for part of this: a failed command's only feedback was a plain coloured
text label in the status bar — the same bar that also shows the sheet-tab strip, at the very
bottom of the window, with no background, no icon, and the same visual weight as a success
message. A user who does not look at exactly that line at exactly that moment would reasonably
conclude the button did nothing, when it actually failed with a message nobody saw.

## What Changes

- A failed command's status line now draws inside a filled banner (`theme::ERROR_BACKGROUND`,
  contrast-verified against every existing text colour) with a bold leading mark, instead of a
  plain coloured label indistinguishable in weight from a success message.
- The leading mark is a plain `"!"`, not a Unicode symbol glyph: adding `"⚠"` first and testing
  it found the bundled interface font (Be Vietnam Pro) has no glyph for it, which panics instead
  of rendering a blank space. The fix for the missing-glyph panic is to never try to render a
  glyph the font does not have, not to add a fallback font.
- Success, partial and unsupported outcomes are visually unchanged.

Not **BREAKING**: a status rendering change only; no command behaviour changes.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `ui/application-shell`: "The shell reports outcomes, including partial and unsupported ones"
  gains the requirement that a failure be visibly distinct by shape, not only by colour, plus a
  scenario demonstrating it.

## Out of scope

- A full toast/snackbar notification system, or moving the status area elsewhere in the window.
  The banner fix is bounded and low-risk; a bigger feedback-architecture change is a separate,
  larger decision.
- Any other reported usability complaint (confusing dialogs, colour scheme, layout) — those need
  concrete repro steps from the user before they can be scoped as a change; this one was
  actionable without them because it was visible directly in the code.

## Impact

- `crates/ui/src/theme.rs`: new `ERROR_BACKGROUND` token, added to the existing contrast test's
  background list (so every foreground colour is re-verified against it automatically).
- `crates/ui/src/shell/status.rs`: failure rendering.
- `crates/ui/tests/it/status.rs`: new test for the failure mark, and that no other outcome draws
  it.
