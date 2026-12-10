# Design

## Context

See `proposal.md` — Why. Everything here drives the command registry from
`foundation-core-and-command-model`; conversion and export come from
`file-formats-print-and-export`; headless rendering from `charts-and-visual-objects`.

This is the change where the project's "every feature works without the GUI" invariant stops being
a promise and becomes a test. It is also the only change whose primary risk is a security risk: an
agent driven by workbook content, reading and writing files on a user's machine, is a confused
deputy unless the filesystem boundary is enforced by construction.

## Goals / Non-Goals

**Goals:**

- A command line and an agent interface derived from the registry, so neither can drift from it or
  exceed it.
- Containment that holds against traversal, links, aliases and races — verified adversarially, not
  argued.
- Outcome reporting an automated caller cannot misread: unsupported and partial are structurally
  distinct from success.
- Scripts that are data a reviewer can read, with no evaluation.

**Non-Goals:**

- A scripting language. Sequences of commands, a repeat count, nothing more. A language with its
  own semantics is a separate change with its own threat model.
- Running macro code found in files. Preserved opaquely elsewhere, never executed.
- Network-reachable control, remote agents, multi-tenant authorization.
- Outbound network access on a workbook's behalf.

## Decisions

### Both interfaces are generated from the registry, not written against it

The command line's generic executor and the agent interface's tool list are both built by walking
the registry and its parameter declarations. A test compares each exposed surface against the
registry plus a short documented list of protocol-level extras, and fails on anything else.

That test is the mechanism behind two separate requirements — "no capability beyond the commands"
and "headless completeness" — and it is the reason neither interface can quietly become the place
where a feature lives.

### Machine-readable output is a documented, versioned schema; human output is translated

Two renderers over one result type. The structured form's field names and outcome identifiers are
never translated, because a pipeline branching on a Vietnamese outcome string would break when the
language changes. Human text is translated. A test compares the documented schema against what is
emitted.

### Exit codes enumerate outcome *kinds*, not errors

Success, success-with-warnings, partial, unsupported, invalid arguments, not found, corrupt,
encrypted, internal. The three file failures get distinct codes because a pipeline's correct
response differs for each: retry, convert, or ask the user for a password. Collapsing them into
"error" is what makes batch conversion unusable.

### Warnings go to standard error and survive `--quiet`

`--quiet` suppresses progress, never warnings. A conversion that silently loses charts because the
caller asked for quiet output is the project's prohibited failure mode wearing a flag.

### The agent interface is stdio-only, with no listener

Standard input and output, no socket. There is no authentication problem to solve because there is
no channel to authenticate: the parent process is the authorization. This removes a whole class of
risk rather than mitigating it.

### Sandbox roots are required at start-up and immutable for the process lifetime

Roots are parsed before anything else and stored immutably. There is no command, no parameter, no
protocol message and no environment variable read later that can change them — a test searches the
registry and the protocol surface to assert that no such operation exists.

Making them immutable is what makes the "content cannot widen the sandbox" requirement structural.
If a widening operation existed, the prompt-injection path to it would be short.

### Containment is enforced at *use*, not only at validation

A validate-then-open sequence is a race: the path can be replaced by a link between the check and
the open. So containment is checked on the resolved path, and the open is performed in a way that
is anchored to the resolved location — opening relative to a directory handle under a root where
the platform supports it, and re-verifying the resolved identity otherwise. The spec states this as
its own scenario because it is the defect that adversarial tests usually find.

Case-insensitive filesystems, platform path aliases, long-path prefixes and unusual encodings are
all handled in one resolution function, with the adversarial suite exercising each platform's own
forms. One function, so there is one place to get it right and one place to fix it.

### All automated file output lands inside a write root

Atomic-save intermediates, recovery records, exports, rendered images: all inside the write root
containing the target, never in a system temporary directory. Otherwise the sandbox is a front door
with an open window — a caller could not read the data back, but it would still be written somewhere
unexpected.

### A containment defect is a vulnerability, with a private channel and a regression case

Stated in the spec and in the security documentation. The pattern — fix plus a case added to the
adversarial suite — is what keeps a fixed hole from reopening during a refactor.

### The control channel is default-off, local-only, token-authorized, and visible

Four independent controls, because this is a feature whose whole purpose is to let something else
drive the application:

- off unless started with the option, and never persistently enabled;
- bound to a local address only;
- a per-run token issued by the starting process;
- an indication in the application while it is active, so a user cannot be driven unknowingly.

It also offers the accessibility tree alongside a screenshot, which is what lets
`ui-shell-and-accessibility`'s checks run against the real application rather than a harness.

### Channel requests are serviced between frames

Requests are queued and drained between frames with a per-frame budget, so a client cannot stall
the interface. No second thread touching document state, which keeps the single-threaded engine
model intact.

### Scripts are a data format, and the stop command is not expressible in it

A script is a list of `{ command, params, repeat? }`. The loader rejects unknown ids *before*
executing anything, and rejects the stop command as an entry — otherwise a replay could stop its own
run, which is both confusing and a way to leave a group open.

Replay opens one undo group, so a thirty-entry script is one undo. Continue-on-failure exists but
returns a *partial* outcome listing every failure, never a success.

### Scripts record their locale

A script recorded under vi-VN carries that locale, and replay uses it unless overridden. Without
this, a script with a date or a decimal parameter would silently mean something different on
another machine — the kind of defect that produces wrong numbers rather than an error.

### Untrusted content is a type-level habit, not a reminder

Content returned from a workbook is carried in fields the documentation marks as untrusted data,
and the agent interface's documentation tells client authors the same. We cannot stop a client from
treating content as instruction, but we can make the boundary explicit at every point where
content crosses it, and we can guarantee that *our* side never does.

## Risks / Trade-offs

- **Path containment is the project's highest-consequence code.** → One resolution function,
  enforcement at use, an adversarial suite per platform in continuous integration, and a
  vulnerability process for defects.
- **Generated tool surfaces can expose a command that is inappropriate for an agent.** → The
  surface is the registry by default, which is the right default for the headless-completeness
  invariant; a command needing restriction is handled by its own enablement predicate, visibly,
  rather than by a hidden deny-list.
- **A documented output schema is a compatibility commitment.** → Version it, and treat a change as
  breaking, the same way command ids are treated.
- **The control channel is a remote-control feature on a user's machine.** → Four independent
  controls, each tested; and it is a development and test feature, documented as such.
- **Scripts without control flow will frustrate power users.** → That is the deliberate trade: a
  reviewable data format instead of an execution surface. A real macro language needs its own
  change and its own threat model, and the proposal says so.
- **Continue-on-failure can produce half-applied work.** → It is explicit, and its outcome is
  partial with every failure listed; the default rolls back.
- **Interruption and limits must not leave a partial output file.** → Automated writes go through
  the atomic-save path, so an interrupted run leaves the previous file intact.

## Migration Plan

No migration. Order: the sandbox and its adversarial suite land first, before any interface can
touch a file; then the command line with its schema and exit codes; then the agent interface; then
scripts; the control channel last, since it is a development aid and depends on a stable
interface. The headless-completeness check lands with the command line so every later change
inherits it.

## Open Questions

- Whether the agent interface should offer a narrowed, curated tool subset in addition to the full
  registry. Deferrable: the spec requires the surface not to exceed the registry, and a curated
  subset would be additive.
- The documented per-frame budget for servicing control-channel requests. Deferrable: the spec
  requires a documented budget that keeps the interface responsive, not a particular figure.
