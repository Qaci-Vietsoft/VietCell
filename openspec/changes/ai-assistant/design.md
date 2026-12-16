# Design

## Context

See `proposal.md` — Why. The function catalogue comes from `function-library`; parsing and
validation of a drafted formula from `formula-engine`; the commands a suggestion is expressed as
from `workbook-model-and-editing` and `pivot-tables-and-analysis`; the "content is data, never
instruction" rule from `automation-cli-mcp-and-sandbox`, which matters more here than anywhere else.

Two properties make this change unlike every other one. It is the **first outbound network access**
in a project whose layer check has forbidden it everywhere. And it is the **first probabilistic
output** in a project whose central rule is that nothing uncertain is presented as success. Both are
boundary problems, so both are solved by boundaries rather than by care.

## Goals / Non-Goals

**Goals:**

- A network boundary that is one crate wide and enforced by the same check that keeps the engine
  toolkit-free.
- A consent flow where the user sees the payload before it leaves, and an exclusion that genuinely
  cannot be bypassed.
- Output that cannot reach a cell without a user action, and that cannot be mistaken for verified.
- Suggestions expressed as existing commands, so everything the assistant causes is undoable,
  reportable and reviewable by machinery that already exists.

**Non-Goals:**

- An agent that acts. The agent interface already exists for that, with a sandbox and a user's own
  client taking responsibility.
- Shipping or running a model. VietCell configures a provider.
- Recommended charts, "analyze my data" dashboards, or anything that chooses an analysis. A later
  change may build them here.
- Making the assistant good. This change specifies its *boundaries and honesty*; quality is a
  function of the provider and the prompts, and is not something a spec can assert.

## Decisions

### The network boundary is a crate, enforced by the layer check

`crates/assist` at layer 5 is the only crate permitted a networking dependency, added to the layer
manifest as an explicit exception with its own rule. Every other crate's forbidden list gains the
networking crates. A test also builds the workspace without `crates/assist` and asserts everything
else still works.

This is the same mechanism that keeps the engine free of GUI toolkits, reused: the thing that must
not spread is confined to one node of a checked dependency graph, so spreading it fails a build
rather than passing review.

*Why layer 5 and not 6:* the assistant needs the command registry and the document to build
context, which live at 5 and 2. Putting it at 6 beside the interface would make it unavailable to
the command line, and the project's rule is that every feature works headless.

### The assistant proposes; the engine's existing commands act

No assistant code writes a cell. A formula draft returns text; accepting runs `cell.set`. A cleanup
suggestion returns *command id plus parameters*; accepting runs that command. This single decision
delivers most of the honesty requirements for free: undo, warning reporting, validation, protection
and partial-outcome handling all come from the command layer, unchanged.

It also constrains the feature usefully. A suggestion that no registered command can express is not
offered — which means the assistant cannot invent an operation the rest of the product does not
have, and cannot produce an effect the user has no other way to reverse.

*Alternative considered:* let the assistant write cells directly and record an undo step. Rejected:
it would create a second write path, which `workbook-model-and-editing` deliberately forbids with a
single choke point, and it would let the assistant bypass validation.

### A draft is parsed and checked before the user ever sees it

Model output goes through `crates/formula`'s parser, then a registry lookup for every function name
and a name lookup for every identifier. Anything that fails is reported as "no usable formula",
never shown as a suggestion with a defect.

This is cheap and it removes the most common bad outcome: a confident-looking formula calling a
function that does not exist, which the user accepts and then cannot debug.

Showing the draft in the *locale dialect* while storing the interchange form reuses the dialect
printer — so a vi-VN user reads semicolons, exactly as they would type them.

### Payload composition is a per-task declared shape, with a test per shape

Each task kind declares exactly which fields its payload carries, and a test asserts the composed
payload contains only those. An added field fails the test. The user can inspect the last session's
payloads.

This is what makes "only the minimum is sent" checkable rather than aspirational, and it is what
makes the exclusion enforceable: exclusions are applied during composition, in one place, and the
composition test covers the overlap case.

*Note on the bound:* the payload size must not grow with sheet size, so context gathering takes
headers, nearby shapes and the target cell — never a sheet scan. On a fifty-thousand-row sheet the
payload is the same size as on a fifty-row one.

### A formula draft is requested by an explicit key, never by ambient typing

Typing `=` followed by a natural-language description sends nothing by itself. A dedicated key —
Tab, not Enter — asks for a draft. Enter keeps its existing meaning: commit whatever is in the
formula bar through the ordinary cell-entry command, exactly as `editor.rs` already does. This
keeps the two actions — "finish typing" and "ask the assistant" — on different keys, so a person
who merely pauses mid-formula, or presses Enter out of habit, never triggers a request.

This is what makes the no-request-on-fresh-install guarantee (task 1.3) compatible with an
autocomplete-shaped feature at all: the trigger is the one and only place a request can originate
from typing, and it is a deliberate keystroke distinct from every other one the formula bar
already binds.

*Why not debounce on keystrokes, the way Colab's inline completion does:* a debounce still sends
without an explicit action, which is exactly what the off-by-default and consent requirements
forbid. A dedicated key is one frame simpler to specify, to test, and to explain to the user than
"a pause of N milliseconds," and it composes cleanly with per-category consent: the disclosure is
shown on the first Tab press of a session, not on the first keystroke.

### The provider is connected through a guided key wizard, not a sign-in

Enabling the assistant is one button, labelled "Connect" (Kết nối), but it cannot be a sign-in the
way Microsoft's own Copilot is: Microsoft is the provider and bills the account; VietCell is not,
and neither Anthropic nor OpenAI offers a public OAuth flow that hands a third-party desktop app
an API credential. There is no button that skips creating a key, because someone has to be billed
for inference and that someone is the user, through their own provider account.

So "Connect" is a three-step wizard, not a settings form: choose a provider from a short list;
the button opens that provider's key-creation page in the user's browser and waits; pasting the
key into the one field it asks for immediately sends a single minimal request to validate it
before anything is saved, and reports success or failure in Vietnamese, naming the failure kind
rather than a generic error. Only on success is the credential written to the platform store and
the assistant enabled. A person who has never heard the term "API key" still only takes three
actions: click, paste, done.

This keeps the honesty rule the rest of the change already states — the user confirms before
anything is sent — while removing every screen that assumes the reader knows what a provider,
an endpoint or a credential is. The provider abstraction `config.rs` already has (`Provider`,
`default_endpoint`, `default_model`) is what lets the wizard stay provider-agnostic: adding a
hosted VietCell-account option later is a new `Provider` variant and a different wizard step,
not a rewrite of the connect flow.

*Alternative considered:* a traditional settings page with provider dropdown, endpoint field,
model field and key field, all visible at once. Rejected as the default surface — it is correct
and should still exist for anyone who wants it (a fixed endpoint, a self-hosted gateway, a
non-default model), but it is not what a "person who doesn't know what an API key is" can act on
unassisted, which is this feature's stated audience.

### Consent is per data category, not a one-time switch

Enabling the assistant is one action; agreeing to send *cell values* rather than only *headers and
structure* is another. The disclosure reappears when a task would widen the category. This is more
friction than a single toggle and it is the right amount: a user who agreed to send column names has
not agreed to send salaries.

### Exclusions live in the workbook and are checked at composition

A sheet or range marked excluded is stored in the workbook, travels with the file, and is consulted
by the one payload composer. A task that cannot proceed without excluded content is refused rather
than run on partial context — because an explanation built on half the referenced cells is a
plausible wrong answer, which is the failure mode this change exists to avoid.

### Labelling is structural, not editorial

"Unverified model output" is a field on the result type, not a sentence someone remembered to write.
The interface renders it, the command line prints it, the structured output carries it, and the
agent interface returns it. A model-reported confidence is deliberately *not* surfaced as a
correctness measure: it measures the model's own certainty, which is not the same thing and reads to
users as a guarantee.

### Prompt injection is treated as a first-class threat, with a corpus

Cell text, comments, sheet names and file names all enter the payload as context, and all of them
can contain text shaped like instructions. The rule is the one `automation/agent-interface` already
states — content is data — but here it needs teeth, because the content and the instruction travel
to the same place.

So: context is carried in fields the request marks as data, exclusions and payload composition are
decided before any content is read into the request, and an injection corpus of instruction-shaped
cell and comment content is asserted to change neither the payload composition, the consent state,
nor any applied result. The assistant has no capability to escalate — it cannot enable itself, widen
exclusions, or apply a command — so the worst an injection achieves is a bad suggestion the user
rejects.

### Translation writes beside the source, not over it

Default destination is a new adjacent column. Overwriting the source needs the user to choose it and
confirm, with the cell count stated. Machine translation over the only copy of someone's text is
unrecoverable once saved; a column beside it costs nothing.

### Credentials go to the platform store, and are redacted everywhere else

Platform credential store where one exists, user preferences with a documented location otherwise.
The request log redacts the credential field. A recorded script, a diagnostic report and a saved
workbook are all asserted to contain none.

### Failure states are enumerated, not collapsed

Unreachable, rejected credential, exhausted quota, oversized payload, malformed response, cancelled
— six distinct outcomes with six messages. A single "assistant error" would make the feature
undebuggable for the user and for support.

## Risks / Trade-offs

- **The feature sends user data to a third party.** → Off by default; per-category consent before
  sending; payload minimal, declared and inspectable; exclusions enforced at composition; no
  retention requested; and the limit of that request stated honestly rather than implied as a
  guarantee.
- **Prompt injection through cell content is unavoidable in principle.** → Remove the escalation
  paths entirely (no self-enable, no exclusion change, no direct apply), carry content as marked
  data, and keep an injection corpus in continuous integration.
- **A plausible wrong formula is the feature's signature failure.** → Parse and validate before
  showing, outline the ranges it reads, label it unverified structurally, and never write without a
  user action.
- **Network access in a project that forbade it could spread.** → One crate, in the layer manifest
  as an explicit exception, with a build-without-it test.
- **Users will read any confidence number as a guarantee.** → Do not display the model's confidence
  at all.
- **A cleanup suggestion applied in bulk could corrupt a dataset.** → Per-cell preview with partial
  acceptance, a stated count, one undo step, and a bounded preview rather than an unreviewed bulk
  apply.
- **Quality is outside the spec's reach.** → Say so: this change specifies boundaries and honesty.
  A later change can measure suggestion quality against a task set if that becomes worth doing.

## Migration Plan

No migration. Order: the layer-manifest exception and the build-without-assistant test land first,
so the boundary exists before any request can be written; then consent, exclusions and payload
composition with their tests; then formula assistance, which is the highest-value and the easiest to
validate; then data assistance. The injection corpus lands with payload composition, not at the end.

## Open Questions

- Which providers to support first, and whether a provider interface is abstracted from the start.
  Deferrable: the spec requires one documented request shape and a configured provider, not a
  particular one. Resolved in part: OpenAI-compatible and Anthropic are both configured in
  `config.rs`; the connect wizard works for either.
- Whether a hosted VietCell-account option (no key at all, billed through VietCell) is ever
  offered. Out of scope for this change — the connect wizard's job is to make a bring-your-own-key
  flow as easy as a sign-in, not to become one.
- Whether the request log persists across sessions. Deferrable: the spec requires the session's
  payloads to be inspectable; persistence would be additive and raises its own retention question.
