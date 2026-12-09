# Proposal

## Why

Everything specified so far is reachable only by typing a command. The interface is what makes
VietCell a product rather than a library: a grid you can scroll through a million rows without a
stutter, a formula bar that shows you which ranges your formula touches, a ribbon where the
command you want is where you expect it. It is also where the project's accessibility commitment
is either kept or quietly abandoned — a grid is one of the hardest things to make usable by
keyboard and screen reader, and retrofitting that is far more expensive than specifying it now.

## What Changes

- Introduce the **application shell**: the window, its title, the quick-access area, the ribbon
  with its tabs and groups, the status bar, sheet tabs, several windows on one workbook, and the
  settings surface.
- Introduce the **grid view**: a virtualized grid that renders only what is visible, selection by
  mouse and keyboard including multiple areas, row and column resizing, frozen panes and splits,
  zoom, and scrolling behaviour at the grid's bounds.
- Introduce **formula entry**: the in-cell editor and the formula bar, reference colouring,
  point-and-click reference insertion, function autocomplete with the argument hint, the locale's
  argument separator, and error marking at the reported position.
- Introduce **dialogs and task panes**: how a command requests input, how a dialog's result
  returns to the command, modality rules, and the panes that stay open beside the sheet.
- Introduce **theming**: colour tokens with light and dark values, a contrast test over every
  token pair, and the rule that no colour is hard-coded.
- Introduce **accessibility**: keyboard operability with no focus trap, roles, names and states
  for every control and drawn surface, live-region announcements, screen-reader navigation of the
  grid, and the accessibility obligations drawn surfaces owe.
- Introduce the **browser build**: what the same interface does when it runs through
  WebAssembly, and what it honestly cannot do there.

## Capabilities

### New Capabilities
- `ui/application-shell`: window, ribbon, quick-access area, status bar, sheet tabs, multiple
  windows, and settings.
- `ui/grid-view`: virtualized rendering, selection, resizing, panes, zoom and scrolling.
- `ui/formula-entry`: the editor and formula bar, reference colouring and insertion, autocomplete,
  and error marking.
- `ui/dialogs-and-panes`: the dialog request protocol, modality, and task panes.
- `ui/theming`: colour tokens, light and dark values, and the contrast obligation.
- `ui/accessibility`: keyboard operability, exposed roles and states, announcements, and grid
  navigation by screen reader.
- `ui/browser-build`: the WebAssembly build's behaviour and its honestly-reported limits.

### Modified Capabilities
<!-- None. The interface consumes the engine's commands, outcomes and dialog requests as already
     specified. -->

## Impact

- Creates `crates/ui` (layer 6) and the desktop and browser applications at layer 7.
- The interface is the only crate permitted a toolkit dependency; the layer check exists to keep
  that true, and this change is where that boundary is first exercised.
- Every panel acting only through `Session::execute` is what keeps the automation interface
  complete; a panel that reaches around it would silently break that guarantee.
- Depends on every preceding change: it renders the model, runs the commands, draws the primitives
  and reports the outcomes they define.

## Out of scope

- Any engine behaviour. If a user-visible action is missing, it is a command to add in the change
  that owns it, not a panel behaviour to add here.
- The command line and the agent interface — `automation-cli-mcp-and-sandbox`.
- Collaborative editing, presence and comments-in-real-time. The annotation model exists; shared
  editing is a later change.
- Touch-first and small-screen layouts beyond the window resizing this change specifies. Named as
  deliberately absent rather than half-supported.
- Platform-specific integrations beyond opening and saving files and the native menu bar where the
  platform expects one.
