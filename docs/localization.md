# Localization

How a string gets from a contributor's keyboard to a Vietnamese user's screen, what is
deliberately never translated, and what the repository checks.

Vietnamese is a shipping language, not a later addition. That is a constraint on every change
that adds user-facing text, and the check below is what makes it one rather than an intention.

## The workflow

**A feature change adds English only.** Three new labels mean three new English strings and no
catalogue edits. Translations are supplied separately, so translation work never blocks a
feature and a feature never waits on a translator.

```rust
// A label. Borrows, so it costs no allocation.
let label = t!(catalogue, "Sheet already exists");

// A message with values. Returns a `Formatted`; `text` is what to show.
let message = t!(catalogue, "Deleted {count} rows from {sheet}", count = 3, sheet = name);
```

The catalogue is an argument, not a global. Nothing reads an ambient language, because a global
would make the same call produce different text depending on what ran before it, and would make
two windows in different languages impossible.

Declarations that store a key for later display use `t!("Close document")`. This returns the
English literal and is valid in a constant command declaration. It does not translate at
declaration time: registry listing and result formatting look up that key in the user's
catalogue. The extractor recognises both forms, so a stored label cannot disappear from coverage.

## English source text is the key

There is no separate identifier. `"Sheet already exists"` is both the English a reader sees and
the key its Vietnamese translation is stored under.

Two consequences follow, and the second surprises people:

1. **A missing translation falls back to readable English.** It cannot fall back to
   `label.sheet.exists`, because no such thing exists. A catalogue entry whose key looks like an
   identifier is refused at load for exactly this reason.
2. **Changing the English wording is a key change, and its translations go missing.** That is
   the honest outcome rather than a flaw: the Vietnamese text was a translation of the *old*
   wording, so showing it under the new wording would be wrong rather than merely stale. The
   coverage report lists the orphaned entry so it can be re-supplied.

## Catalogues

One file per language, under `crates/i18n/locales/`, named for the language tag:

```toml
# crates/i18n/locales/vi-VN.toml
"Sheet already exists" = "Trang tính đã tồn tại"
"Deleted {count} rows from {sheet}" = "Khỏi {sheet} đã xoá {count} dòng"
```

An entry whose translation is empty is **dropped rather than stored**, so the lookup falls back
to English instead of showing a blank label. An empty key, or a key shaped like an identifier,
is an error rather than an untranslated string.

## Placeholders are named, and a translation may reorder them

Values are identified by name, never by position. This is what lets a translation put them in
its own order without any change in code:

| | |
|---|---|
| English | `Deleted {count} rows from {sheet}` |
| Vietnamese | `Khỏi {sheet} đã xoá {count} dòng` |

Both fill from the same arguments. A literal brace is written `{{` or `}}`.

**A translation naming a placeholder the English source does not define** — a typo such as
`{conut}` — produces two separate outcomes, and keeping them apart is deliberate:

- **The repository check fails,** naming the string and the placeholder.
- **The interface falls back to English** for that one string, so a person sees a correct
  sentence in the wrong language rather than `Đã xoá {conut} dòng`.

Blocking the interface on a catalogue typo would make a translation mistake worse than no
translation at all.

## What is never translated

These are interchange contracts. Translating one would change what a file or a formula means,
which is a defect and not a localization gap.

| Not translated | Why |
|---|---|
| Worksheet function names | A formula must mean the same thing in every locale |
| Error value text — `#REF!`, `#DIV/0!` | Part of the file and formula interchange contract |
| Address notation — `A1`, `$C$9`, `R1C1`, `B:D` | The same text must be valid in any locale |
| The logical literals `TRUE` and `FALSE` | A formula result must not change meaning with the interface language |
| Number-format codes | Stored in the file and read by other applications |
| Command identifiers, such as `home.bold` | Automation addresses commands by them |

A Vietnamese user therefore sees `#DIV/0!` in a cell. The **explanation** of why is translated;
the value's own text is not. The same split applies to a command outcome: the message a person
reads is translated, the outcome an automation client reads is not.

## Interface language is separate from data locale

Two independent settings:

- **Interface language** decides which catalogue is consulted. Changing it changes menus and
  messages.
- **Data locale** decides how numbers and dates are read and written — whether `1.234,56` is a
  number, whether `03/04` is 3 April or 4 March.

Changing one never changes the other. A user may read a Vietnamese interface while entering
numbers in another convention, or the reverse.

## What the checks enforce

```
cargo xtask i18n-report
```

Two halves, with different scopes.

**Coverage** is workspace-wide, because a `t!` anywhere declares a translatable string. The
report lists, per language, the percentage translated and **the strings that are missing by
name** — a count tells a translator nothing. It also lists entries for strings the sources no
longer declare, which is usually a wording that changed.

**The hard-coded-string check** applies only to crates that present text to a person: at or
above the interface layer, excluding the tooling layer that `layers.toml` declares. Below the
interface layer a literal is usually one of the interchange contracts above, so flagging it
there would be a defect. Tooling is excluded because its output goes to a contributor's
terminal, not to a user.

A literal is reported when it looks like something a person reads: **two or more words made of
letters**. That heuristic is deliberately quiet — `a1`, `#REF!`, `{:>8}`, `utf-8` and `SUM` are
not flagged — because a check that cries wolf acquires an allow-list, and the allow-list then
carries the real answer instead of the rule.

**Test code is not scanned.** A `#[cfg(test)]` item is skipped by both halves: its `t!` calls
are fixtures, and demanding Vietnamese for them would turn the catalogue into a list of test
strings; its prose literals are assertion messages, which no user reads.

The check runs inside the single repository check command:

```
cargo xtask ci
cargo xtask ci --no-skips
```

Under `--no-skips`, a check that could not run is a failure. The translation check reports
*skipped* while there is nothing to check — no `t!` call site, no catalogue, no user-facing
crate — rather than passing on an empty scope, which would be the one thing the project's own
rules forbid: a check that did not run reported as passed.

The foundation now declares real command/status keys and ships `vi-VN.toml`, so this check runs
rather than skips. A missing Vietnamese catalogue is reported as missing keys. The catalogue
gate also rejects malformed templates, unknown placeholders and omitted source placeholders;
runtime formatting falls back to English for those strings. Reordering or repeating a named
placeholder remains allowed.

For a translator's sorted list of declared source keys:

```
cargo xtask i18n-report --keys
```

## Adding a language

1. Add `crates/i18n/locales/<tag>.toml` with the language's tag as the filename.
2. Run `cargo xtask i18n-report` to list what is missing.
3. Fill in entries. A string left out shows English; nothing breaks and nothing blocks.

At runtime an incomplete catalogue mixes that language with English rather than breaking the
interface. That fallback does not turn a repository coverage finding into a pass. Foundation
task 4.3 requires the currently declared Vietnamese keys to be covered; the report names missing
keys so they can be supplied. Runtime fallback and verified release coverage are separate facts.
