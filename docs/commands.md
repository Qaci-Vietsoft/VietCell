# Command contract

Every production document mutation goes through `Session::execute(id, params)` or its explicit
document-target variant, `execute_for(document, id, params)`. The default target is the active
document. Explicit targeting does not change the active document. Menus, CLI and agent clients
use the same registered declaration; no GUI toolkit is needed to discover or run it.

Delimited `file.open` accepts `columnTypes`, for example `1:text,2:number,3:date-dmy,4:skip`.
Columns are numbered from one; choices are `auto`, `text`, `number`, `date-dmy`, `date-mdy`,
`date-ymd` and `skip`. A skipped column stays blank at its original position. `allText` and
`textColumns` force text for the remaining columns. Unspecified columns follow the session's
numeric/date conventions. A new text import uses the 1900 date system. Invalid type declarations
fail before a document is opened; invalid values remain exact text with located warnings.
`interpretFormulas=true` opts automatic columns into syntax parsing only. Text/number/date/skip
choices and text overrides retain their treatment. Invalid formulas remain text with cell
warnings, and the result reports that interpretation was enabled without evaluating the input.
At most 10,000 formula candidates are parsed; exceeding that limit leaves the session unchanged.

```powershell
vietcell-cli run file.open path=Class.csv delimiter=semicolon columnTypes=1:text,3:date-dmy --json
```

An identifier has at least two dot-separated segments, each starting with an ASCII lowercase
letter. Remaining characters may be ASCII letters or digits: `cell.set`, `data.sortAscending`.
Identifiers, parameter names, choice names, addresses and machine outcome tags are not translated.
Labels, descriptions, parameter labels, enablement reasons and dialog titles are English keys.

The execution boundary resolves a canonical id or a deprecated alias, checks enablement and
validates the complete parameter schema before calling `run`. Unknown names, missing required
values, wrong types, non-finite numbers and invalid choice values fail at that boundary. Optional
parameters use declared defaults, which the result reports. Transport number/logical/address
syntax is locale-independent; cell typed-entry parsing is a separate model operation.

`ValidatedParams` cannot be constructed from unchecked values. Binding a named value to a typed
`Param<T>` can report a programmer's wrong name or type; once bound, `Param<T>::value()` is
infallible. No accessor invents zero, false or empty text for a lookup error. A body must handle a
binding error as a failure, not unwrap it; this preserves the workspace's no-panic contract.

The registry's `list` exposes every canonical command, its translated labels, parameter schema,
defaults and enablement. Aliases must point to an existing canonical command, cannot form chains
or cycles, and cannot replace a command. Execution records the retired and current id in its
result. Creating a `Session` registers its lifecycle/history controls and refuses conflicting ids.

```rust
use vietcell_engine::{Session, cmd::{Registry, ParamValues}};
use vietcell_i18n::Catalogue;

let mut session = Session::new(Registry::new())?;
let commands = session.registry().list(&Catalogue::source(), Default::default());
assert!(commands.iter().any(|c| c.id == "history.undo"));

// An empty history is disabled. This really crosses the execution boundary; it is
// not a demonstration of workbook editing (the model is a separate change).
let result = session.execute("history.undo", ParamValues::new());
assert_eq!(result.outcome.kind(), "failed");
assert!(result.ui_request.is_none());
assert!(!result.format(&Catalogue::source()).is_success);
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Outcomes and input requests

Successful reports can use `DoneWithContext` to retain a translation template and separate
untranslated arguments until presentation. `DoneWithText` remains literal caller data.
File-open failures preserve their classification: exit 3 for corrupt content, 4 for an
unsupported or unrecognized format and 5 for unsupported encryption. Other failures keep
exit 1 and invocation/input errors keep exit 2. All three file failures remain `failed`
machine outcomes; their visible messages are localized without translating parser details.

| Outcome | Meaning | Shared formatter success / exit code |
|---|---|---|
| `Done` | Everything requested completed | true / 0 |
| `DoneWithWarnings` | Completed; warnings explain affected input | true / 0 |
| `Partial` | Explicit done/not-done descriptions | false / 1 |
| `Unsupported` | Understood but not implemented | false / 1 |
| `Failed` | Could not execute; changes are not retained | false / 1 |
| Any result with a dialog request | Input still required; nothing has run | false / 2 |

`CommandOutcome::format` is the shared contract for GUI, CLI and agent presentation. It carries
the stable machine status, translated explanation, translated warnings, dialog title, defaults
and alias diagnostics. Clients must not map "anything except Failed" to success.

Programmatic `execute` never asks for a dialog. An interface explicitly calls `request_input`
before an input-collecting invocation, or `request_close` for a dirty document. A close via
automation requires an explicit discard/cancel choice when the document is modified. Calling a
save-state primitive means the I/O command has already completed a real save; the foundation
does not implement a file writer or register a pretend save command.

Command bodies see a `Workspace` capability interface. The `command_` mutation primitives may
only be called from registered command code in `cmd/`. The repository's boundary gate checks
call sites; public document/session queries expose no mutable state. Model content implements
the copy-on-write adapter and its retained-size estimate; the foundation defines no cell store.

History controls and `automate.stopAction` are not recorded. Successful recordable invocations
are inspectable via `recorded_commands`; persistence and editable script formats belong to the
automation change. `automate.stopAction` aborts open groups and reports what happened in the
interface language, without inserting a stop instruction into the recorded stream.
