# Proposal

## Why

A Vietnamese user who knows exactly what they want — "tính tổng doanh thu quý 1 cho từng chi nhánh"
— often cannot write the formula, and the function help does not close that gap. The same user,
handed someone else's workbook, cannot read a nested formula to find out why a total is wrong. Those
two moments are where spreadsheets lose people, and they are where a language model genuinely helps.

But an assistant inside a spreadsheet is a different kind of feature from everything else VietCell
specifies. Every other capability is deterministic and either right or reported as unsupported. An
assistant is probabilistic: it will sometimes produce a formula that computes the wrong thing while
looking plausible. And it necessarily sends the user's data somewhere. Specifying it without
specifying those two properties would contradict the project's own rule that nothing uncertain is
presented as success.

## What Changes

- Introduce **formula assistance**: drafting a formula from a Vietnamese description, and explaining
  an existing formula in Vietnamese — both as *proposals the user accepts*, never as edits applied
  on the assistant's own authority.
- Introduce **data assistance**: suggesting cleanup operations on a range, and translating text in a
  range — each producing a reviewable preview and expressed as the engine's existing commands where
  possible.
- Introduce the **provider, consent and privacy contract**: the feature is off until turned on, the
  user is told what leaves the machine before anything does, the data sent is the minimum the task
  needs, nothing is sent from a workbook the user has not consented for, and there is a documented
  offline state in which VietCell is fully usable.
- Define the **honesty rules for probabilistic output**: a draft is labelled a draft, a confidence
  the model reports is not shown as a guarantee, an explanation is marked as possibly wrong, and no
  assistant result is ever written to a cell without an explicit user action.
- **Amend the capability domain list** with a new `assist/` prefix, since no existing domain owns
  model-mediated suggestions.

## Capabilities

### New Capabilities
- `assist/provider-and-consent`: the provider configuration, the off-by-default posture, what is
  sent and the consent that precedes it, redaction, the offline state, and the audit of requests.
- `assist/formula-assistance`: drafting a formula from a natural-language description and explaining
  an existing formula, with the accept-reject flow and the labelling that keeps a draft a draft.
- `assist/data-assistance`: cleanup suggestions and range translation, each as a reviewable preview
  mapped onto registered commands.

### Modified Capabilities
<!-- None. The assistant proposes; every change it causes goes through existing commands, so
     `engine/command-registry` and `model/conditional-formatting-and-validation` are unchanged. -->

## Impact

- Creates `crates/assist` at layer 5, beside the engine: it needs the command registry and the
  document to build context, and it must not be reachable from the engine's own evaluation path.
- Introduces the project's **first outbound network access**, which every other change has
  forbidden. The boundary is therefore specified before the feature: one crate, one documented
  request shape, no other code may make a request.
- Introduces the project's first probabilistic output, and with it the labelling rules every later
  assistant feature must follow.
- Adds a new `assist/` capability domain, amending the closed list `foundation-core-and-command-model`
  established and `ROADMAP.md` records.
- Depends on `function-library` for the function catalogue the assistant draws on, `formula-engine`
  for parsing and validating a drafted formula before it is offered, and
  `automation-cli-mcp-and-sandbox` for the rule that content is data, which applies doubly here.

## Out of scope

- An assistant that acts on its own — editing cells, running commands, or refreshing data without a
  user action per change. Agent-driven editing already exists through the agent interface, where the
  *user's own client* is the thing taking the action and the sandbox bounds it.
- Running a model locally, or bundling one. The provider is configured; VietCell ships none.
- Training, fine-tuning, or sending data for improvement of a model. The privacy contract forbids it.
- Deterministic Vietnamese language features — number to words, name parsing, lunar dates, spell
  check. Those are `vietnamese-language-features`, and they must be exactly right rather than
  hedged.
- Charts or analysis chosen by a model ("recommended charts", "analyze this"). A later change may
  add them on this foundation; they are not specified here.
