# Spec Delta

## Purpose

Closes the gap that lets engine behaviour accumulate where nobody can reach it. The interface is
already required to act only through registered commands; this is the converse — a registered
command must be reachable, from the interface and from the automation surfaces, or its absence
must be recorded as a decision rather than left as an oversight.

## ADDED Requirements

### Requirement: Every command is reachable from every surface, or its absence is recorded

Every command in the registry SHALL be reachable from the interface, from the command line and
from the agent interface. Where a command is deliberately absent from a surface, that absence
SHALL be recorded against the command and the surface, with a reason. A command absent from a
surface with no such record SHALL fail the repository check.

#### Scenario: A command with no interface path fails the check

- **WHEN** a command is added to the registry with no interface path and no recorded absence
- **THEN** the reachability check fails, names the command and names the surface it cannot be
  reached from

#### Scenario: A deliberate absence passes once recorded

- **WHEN** a command exists that is meaningful only to automation, and its absence from the
  interface is recorded with a reason
- **THEN** the reachability check passes, and the report lists the command as deliberately
  absent rather than as reachable

#### Scenario: Reachability is reported per surface

- **WHEN** the reachability report is produced
- **THEN** each command appears once with its status on each surface, so a command reachable from
  the command line but not the interface is visible as such rather than counted as reachable

### Requirement: Design absences and pending paths are reported separately

A recorded absence without an `until` field SHALL report absent by design. A recorded absence
with `until` SHALL report absent pending a named change, naming the change that owns the missing
path. A pending path SHALL NOT be counted as a settled design absence or as reachable. The
named change SHALL exist in the active change directory. A record naming an unknown or archived
change SHALL fail; date-prefixed archive directories SHALL match the original change name.

#### Scenario: A pending path identifies its owner

- **WHEN** an absence names an active change in `until`
- **THEN** the report lists the command as pending and groups it under that change

#### Scenario: An owner must exist

- **WHEN** an absence names a change that does not exist
- **THEN** the check fails naming the command and unknown change

#### Scenario: An archived owner cannot still owe a path

- **WHEN** an absence names a change archived under `YYYY-MM-DD-change-name`
- **THEN** the check fails and reports the interface path as overdue

### Requirement: Reachable from the interface means findable in the reader's own language

A command counts as reachable from the interface when a person can get to it without knowing its
identifier: through a control, a menu entry, a keyboard shortcut or a documented gesture. Its
label SHALL come from the translation system, so a command reachable only under an English label
does not satisfy this requirement for a Vietnamese user.

#### Scenario: An untranslated label does not count as reachable

- **WHEN** a command's interface label is a literal string rather than a translation key
- **THEN** the check fails, because the command is not reachable for a user reading the interface
  in Vietnamese

#### Scenario: Knowing the identifier is not a path

- **WHEN** a command can be invoked only by typing its identifier into a box
- **THEN** that does not count as an interface path, because a person who does not already know
  the identifier cannot find the command

#### Scenario: A keyboard shortcut alone is a path when it is documented

- **WHEN** a command has no visible control but has a keyboard shortcut listed where the
  application documents its shortcuts
- **THEN** it counts as reachable, and the report says which kind of path it has

### Requirement: A recorded absence expires when it stops being true

A recorded absence SHALL describe the present. When a command that was recorded as absent from a
surface becomes reachable from it, the stale record SHALL fail the check rather than being
ignored, so the record cannot drift into describing a state that no longer holds.

#### Scenario: A stale record fails

- **WHEN** a command recorded as absent from the interface gains an interface path
- **THEN** the check fails, names the command, and says the record is stale and should be removed

#### Scenario: A record for a command that no longer exists fails

- **WHEN** a command named in the absence records is no longer in the registry
- **THEN** the check fails and names it, so the records cannot accumulate entries for commands
  that have been removed or renamed

### Requirement: Reachability is demonstrated rather than asserted

An interface path SHALL be demonstrated by an automated test that reaches the command the way a
person would — through the control, not by calling the command directly — and that runs with no
display and no human present. A declaration that a command is reachable, unaccompanied by such a
test, SHALL NOT satisfy the reachability requirement.

#### Scenario: A declared path with no test does not count

- **WHEN** a command declares an interface path that no automated test exercises
- **THEN** the check reports the command as undemonstrated, distinctly from both reachable and
  absent

#### Scenario: The test drives the control, not the command

- **WHEN** the test for a command's interface path runs
- **THEN** it activates the control and observes the resulting document change, rather than
  invoking the command and asserting the control exists

#### Scenario: A removed control is caught by its test

- **WHEN** a control is removed or renamed while its command remains in the registry
- **THEN** its reachability test fails, rather than the command silently becoming unreachable

### Requirement: An outcome is reported truthfully on every surface

A command's outcome SHALL be reported with the same meaning wherever it is invoked. An outcome
that is partial, unsupported or failed SHALL be presented as such in the interface, on the
command line and in an agent result, and SHALL NOT be presented as success on any of them. The
text a person reads SHALL come from the translation system; the outcome's own identity SHALL NOT
be translated, so an automation client reads one stable set of outcomes in every locale.

#### Scenario: A partial outcome is visible in the interface

- **WHEN** a command applied to a range succeeds for some cells and not others
- **THEN** the interface reports it as partial, says what was not done, and does not show a
  success message

#### Scenario: An unsupported outcome is not dressed as success

- **WHEN** a command reports that what was asked for is not supported
- **THEN** every surface says so, and none of them reports the operation as done

#### Scenario: The reader's language changes the text, not the outcome

- **WHEN** the same partial outcome is produced with the interface language set to Vietnamese and
  then to English
- **THEN** the message a person reads is in that language while the outcome an automation client
  reads is identical in both

### Requirement: A change is not complete while a command it introduced is unreachable

A change SHALL NOT be recorded as complete while a command it added is unreachable from a surface
and has no recorded absence. The repository check that enforces this SHALL run as part of the
single check command, so completion cannot be claimed without it having run.

#### Scenario: The check runs with the others

- **WHEN** the single repository check command is run
- **THEN** the reachability check runs with the rest, and its result is reported as passed, failed
  or skipped, never as passed when it did not run

#### Scenario: A change with an unreachable command cannot pass
 
- **WHEN** a change adds a command, provides no interface path and records no absence, and the
  check command is run
- **THEN** the check command fails, so the change cannot be reported complete on the strength of
  its own tests passing
