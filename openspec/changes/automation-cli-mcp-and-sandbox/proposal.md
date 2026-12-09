# Proposal

## Why

The project has claimed since its first change that every feature works without the graphical
interface. That claim is only worth something if there is a command line and an agent interface
that actually exercise it — otherwise the invariant quietly decays and nobody notices until a
feature turns out to be mouse-only. These interfaces are also what makes VietCell useful in a
pipeline: converting a hundred files overnight, generating a report from a build, or letting an
assistant read and edit a workbook on a user's behalf.

That last case brings the one genuinely new risk in the project. An agent acting on a workbook is
driven by text it reads — cell contents, comments, file names — and that text comes from outside.
So the agent interface needs a filesystem boundary that is enforced rather than advised, and a rule
that workbook content is data and never instruction.

## What Changes

- Introduce the **command line**: subcommands for inspecting a workbook, converting between
  formats, evaluating a formula, running a script of commands, listing commands and functions,
  exporting, and rendering; with machine-readable output, documented exit codes, and warnings that
  are never silently dropped.
- Introduce the **agent interface**: a server speaking a tool protocol over standard input and
  output, exposing the command registry, reading and writing workbook content, and returning
  outcomes — including partial and unsupported ones — in a form an agent cannot mistake for
  success.
- Introduce the **filesystem sandbox**: explicit read and write roots that the agent interface
  refuses to start without, path resolution that cannot escape them, and a refusal that names the
  attempted path.
- Introduce the **control channel**: a way to drive an already-running application for testing,
  scripting and screenshots, bound to the local machine and off by default.
- Introduce **scripts and recordings**: a stored sequence of commands with parameters that can be
  recorded, replayed, stepped and stopped, with no evaluated code and no access beyond the
  commands themselves.
- Define the **untrusted-content rule**: workbook content, file names and annotation text are data;
  no interface SHALL act on an instruction found in them.

## Capabilities

### New Capabilities
- `automation/command-line`: the subcommands, their output formats, exit codes, and warning
  reporting.
- `automation/agent-interface`: the tool server, its exposed surface, its outcome reporting, and
  its refusal to exceed what the commands allow.
- `automation/filesystem-sandbox`: read and write roots, mandatory configuration, path containment,
  and refusal reporting.
- `automation/control-channel`: driving a running instance, its binding and authorization, and its
  default-off posture.
- `automation/scripts-and-recording`: recording, replaying, stepping and stopping command
  sequences.

### Modified Capabilities
<!-- None. These interfaces drive the existing command registry; no requirement changes. -->

## Impact

- Creates `crates/agent` (layer 6) and the command-line application at layer 7.
- Makes the headless-completeness invariant testable: a command reachable in the interface but not
  here fails a check.
- The sandbox is the project's security boundary for agent use; a path-containment defect is a
  vulnerability, not a bug, and is reported privately.
- Depends on the command registry and outcome model from
  `foundation-core-and-command-model`, on `file-formats-print-and-export` for conversion and
  export, and on `charts-and-visual-objects` for headless rendering.

## Out of scope

- A general-purpose scripting language with its own evaluation. Scripts here are sequences of
  registered commands with parameters; nothing is evaluated as code. A macro language with its own
  semantics would be a separate change with its own security analysis.
- Executing macro code found inside a file. It is preserved as opaque content by
  `file-formats-print-and-export` and never run.
- Network-exposed remote control. The control channel binds to the local machine only.
- Any outbound network access on behalf of a workbook — external data connections, web functions.
  Absent, and reported as unsupported.
- Multi-user or multi-tenant authorization. These interfaces act as the local user.
