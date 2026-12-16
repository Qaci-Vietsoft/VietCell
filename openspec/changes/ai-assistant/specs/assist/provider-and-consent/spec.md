# Spec Delta

## Purpose

Governs the one place in VietCell that sends a user's data off their machine: what is configured,
what is sent, what the user agreed to before it was sent, and how the application behaves when it
is switched off or cannot reach anything.

## ADDED Requirements

### Requirement: The assistant is off until the user turns it on

The assistant SHALL be disabled in a fresh installation. No request SHALL leave the machine until
the user has enabled it and configured a provider. Enabling SHALL be a deliberate action, not a
consequence of opening a workbook, clicking a suggestion, or accepting a default.

#### Scenario: A fresh installation sends nothing

- **WHEN** VietCell is installed, started, and used to edit and save a workbook
- **THEN** no outbound request is made, which a network-observing test asserts

#### Scenario: Assistant surfaces are visibly unavailable

- **WHEN** the assistant is disabled
- **THEN** its controls are disabled with the reason exposed, and invoking its commands returns an
  unsupported outcome naming the disabled state

#### Scenario: Enabling cannot happen implicitly

- **WHEN** a workbook, a comment, a script or an agent request asks for the assistant to be enabled
- **THEN** nothing changes, and the request is reported as refused

### Requirement: One crate may make a request, and the check enforces it

Outbound network access SHALL exist only in the assistant crate. No other crate SHALL depend on a
networking crate, and the layer check SHALL fail on any such dependency.

#### Scenario: Network dependency outside the assistant fails the check

- **WHEN** any crate other than the assistant gains a direct or transitive dependency on a
  networking crate
- **THEN** the layer check fails naming the crate and the dependency path

#### Scenario: The engine still builds with the assistant removed

- **WHEN** the workspace is built without the assistant crate
- **THEN** every other crate builds and every non-assistant feature works

### Requirement: Enabling is a guided connect wizard, validated before it takes effect

The assistant SHALL be enabled through a single guided flow rather than a settings form requiring
prior knowledge of providers, endpoints or credentials. A pasted credential SHALL be validated
before the assistant is marked enabled or the credential is stored.

#### Scenario: The flow needs no prior knowledge of providers or keys

- **WHEN** the user opens the connect wizard
- **THEN** it offers a provider choice, a browser deep-link to that provider's key-creation page,
  and a single field to paste the credential into — no endpoint, model or other field is required

#### Scenario: A valid key completes the connect flow

- **WHEN** the user chooses a provider, opens its key page, and pastes a working credential
- **THEN** a single validating request succeeds, the credential is stored in the platform
  credential store, and the assistant becomes enabled

#### Scenario: An invalid key is rejected without enabling anything

- **WHEN** the pasted credential fails the validating request
- **THEN** the wizard reports the failure naming its kind, the assistant remains disabled, and no
  credential is stored

#### Scenario: A settings form remains available for direct configuration

- **WHEN** a user who already knows the provider, endpoint and model wants to set them directly
- **THEN** a non-wizard settings surface accepts them without going through the connect flow,
  subject to the same validation before the assistant is enabled

### Requirement: The user is told what will be sent, before it is sent

Before the first request of a session, and whenever the data a task would send changes category,
VietCell SHALL show what will leave the machine — which cells or text, the surrounding context, and
the provider it goes to — and SHALL proceed only on the user's confirmation.

#### Scenario: First request discloses its payload

- **WHEN** the user asks for a formula draft for the first time in a session
- **THEN** the disclosure names the provider and describes the data to be sent, and nothing is sent
  until the user confirms

#### Scenario: Declining sends nothing

- **WHEN** the user declines at the disclosure
- **THEN** no request is made and the task is reported as cancelled

#### Scenario: A wider payload asks again

- **WHEN** a later task would send a category of data the user has not yet agreed to, such as cell
  values rather than only headers
- **THEN** the disclosure is shown again for that category

### Requirement: Only the minimum needed is sent, and it is reportable

A request SHALL carry the smallest context the task needs, as documented per task — for a formula
draft, the user's description, the target cell, and the nearby headers and shapes rather than whole
sheets. The exact payload of the last request SHALL be inspectable by the user.

#### Scenario: A formula draft does not send the whole sheet

- **WHEN** a formula draft is requested on a sheet of fifty thousand rows
- **THEN** the payload contains the documented minimal context, and its size is bounded
  independently of the sheet's size

#### Scenario: The user can see what was sent

- **WHEN** the user opens the request log after a task
- **THEN** the exact payload and the provider are shown for each request of the session

#### Scenario: Payload composition is tested

- **WHEN** the payload-composition test runs per task kind
- **THEN** each payload contains only the documented fields, and an added field fails the test

### Requirement: Values the user marks confidential are never sent

The user SHALL be able to mark a sheet or a range as excluded from the assistant. Excluded content
SHALL never appear in a payload, in context or in an example, and a task that cannot proceed
without it SHALL be refused with that reason.

#### Scenario: An excluded range stays local

- **WHEN** a range is marked excluded and a task would otherwise include it as context
- **THEN** the payload omits it, which the payload test asserts

#### Scenario: A task needing excluded data is refused

- **WHEN** the user asks for an explanation of a formula whose referenced cells are all excluded
- **THEN** the task is refused naming the exclusion rather than proceeding with partial context

#### Scenario: The exclusion travels with the workbook

- **WHEN** a workbook with an excluded sheet is saved and reopened
- **THEN** the exclusion is still in force

### Requirement: Nothing is sent for training or improvement

VietCell SHALL request that the provider not retain or train on the content it sends, where the
provider's interface offers that, and SHALL state in its documentation and in the consent
disclosure what it can and cannot guarantee about the provider's retention.

#### Scenario: The request asks for no retention

- **WHEN** a request is composed
- **THEN** it carries the provider's no-retention option where one exists

#### Scenario: The limit of the guarantee is stated

- **WHEN** the user reads the disclosure or the documentation
- **THEN** it states plainly that retention beyond VietCell's request is the provider's behaviour,
  not something VietCell can enforce

### Requirement: The offline and failed states are fully usable

With no network, an unreachable provider, an invalid credential or an exhausted quota, VietCell
SHALL remain completely usable for every non-assistant feature, and the assistant SHALL report the
specific failure rather than appearing to think.

#### Scenario: No network leaves the application intact

- **WHEN** the machine has no network and a workbook is edited, recalculated, printed and saved
- **THEN** everything succeeds, and only assistant commands report unavailability

#### Scenario: Failure kinds are distinguishable

- **WHEN** the provider is unreachable, the credential is rejected, and the quota is exhausted
- **THEN** each produces its own message and its own outcome, not one generic error

#### Scenario: A pending request can be cancelled

- **WHEN** a request is slower than the documented threshold
- **THEN** progress is shown, the request can be cancelled, and cancelling leaves the document
  untouched

### Requirement: Credentials are stored by the platform, never in a workbook

A provider credential SHALL be stored in the platform's credential store or, where none exists, in
the user's preferences with its location documented. It SHALL NOT be written into a workbook, a
script, a log, a request log entry, or any exported file.

#### Scenario: A saved workbook contains no credential

- **WHEN** a workbook is saved after the assistant has been used and the file is inspected
- **THEN** it contains no credential

#### Scenario: Logs and scripts are clean

- **WHEN** the request log, a recorded script and a diagnostic report are inspected
- **THEN** none contains the credential, and the credential field is redacted where it would appear

### Requirement: The assistant is bounded and never destabilizes the session

Requests SHALL have documented limits on payload size, response size, concurrent requests and
per-session count, SHALL be reported when a limit is reached, and SHALL never panic, hang the
interface, or leave the document modified on failure.

#### Scenario: Oversized context is refused before sending

- **WHEN** a task's context would exceed the documented payload limit
- **THEN** it is refused naming the limit and nothing is sent

#### Scenario: A malformed response is handled

- **WHEN** the provider returns truncated, oversized or unparseable content
- **THEN** the task reports a failure, the session stays responsive, and nothing is written

#### Scenario: Session count is capped and reported

- **WHEN** the per-session request count is reached
- **THEN** further tasks are refused naming the cap
