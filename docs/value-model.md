# The value model

What a cell can hold, how the kinds turn into one another, how errors travel, and how dates are
numbers. Every formula, file format and automation call agrees on what is written here.

The authority is the code in `crates/core`. A test compares the error table below against the
enum in both directions, so a member that exists without a row here, or a row without a member,
fails the build.

## Five kinds, and no date kind

A cell value is exactly one of:

| Kind | What it holds |
|---|---|
| **blank** | Nothing has been entered |
| **number** | A 64-bit binary floating-point value |
| **text** | A string, exactly as entered |
| **logical** | True or false |
| **error** | One of the ten members below, as a value in its own right |

**Blank is not the empty string.** A cell nobody has typed into is blank; a cell holding `""` is
text. Arithmetic treats blank as zero, while text that is not a number is a wrong-type error, so
conflating the two would change results.

**There is no date kind.** A date is a number carrying a date number format, which is why adding
1 to a date adds a day: adding 1 to a number adds 1. Nothing in the engine special-cases date
arithmetic because there is no special case to make.

## Numbers are doubles, and the limit is stated

Numbers are IEEE-754 binary64. **A double carries about 15 significant decimal digits.** VietCell
rounds what it displays rather than claiming exact decimal arithmetic: one third is stored as the
nearest double to one third, and two decimals that differ only past the fifteenth significant
digit are the same double. You will not be shown a sixteenth digit the stored value does not
carry.

**A non-finite double never reaches a cell.** An infinity or a NaN produced by an operation
becomes `#NUM!`. That is not a convenience: NaN compares unequal to itself, so letting one into a
cell would make a value not equal itself and make sorting intransitive.

## The ten error members

The set is **closed**. A file declaring an error outside it does not get a new member invented
for it — a member is something formulas can test for and interchange can carry, and an invented
one would be neither. Unrecognised text is stored as `#VALUE!` and reported as a warning naming
the cell and quoting what was found.

Each member's interchange text is **the same in every locale, Vietnamese included**, because that
text is part of the file and formula interchange contract. A Vietnamese user sees `#DIV/0!` in the
cell. The *explanation* of why is translated; the value's text is not.

| Interchange text | Identifier | What it means |
|---|---|---|
| `#DIV/0!` | `division-by-zero` | A divisor was zero |
| `#VALUE!` | `wrong-type` | A value was of the wrong kind for the operation |
| `#REF!` | `broken-reference` | A reference no longer points at anything |
| `#NAME?` | `unknown-name` | A name in a formula resolves to nothing |
| `#NUM!` | `invalid-number` | A number was outside what the operation can compute |
| `#N/A` | `not-available` | A lookup found nothing, or a value is genuinely unavailable |
| `#NULL!` | `empty-intersection` | Two ranges were intersected and share no cell |
| `#SPILL!` | `blocked-spill` | A result needed more room than it had |
| `#CALC!` | `uncomputable` | A formula cannot be computed as written |
| `#GETTING_DATA` | `still-loading` | A value is still being fetched |

The identifier is for logs and automation results that want a name rather than the interchange
text. It is not user-facing: anything showing it to a person translates an explanation instead.

## Errors propagate unless an operation reads them

An error propagates through **any** operation that reads it. Adding 1 to a broken reference is a
broken reference, not 1 — and the operation does not run at all, so a sum over a number, an error
and another number does not quietly produce the sum of the two numbers.

When several operands are errors, the result is **the first one in evaluation order**. That makes
the answer deterministic rather than dependent on how a set happened to iterate.

The exception is an operation documented to inspect errors — one that tests for them, replaces
them, or reports which one. Those declare it, which means the set of operations that read errors
is a list a reviewer can produce rather than a property hidden in each implementation.

## Coercion depends on the locale

| From | To number | To text | To logical |
|---|---|---|---|
| blank | 0 | `""` | false |
| number | itself | its general form | false when zero, true otherwise |
| text | the number it spells, or `#VALUE!` | itself | `TRUE`/`FALSE` only, else `#VALUE!` |
| logical | 1 or 0 | `TRUE` or `FALSE` | itself |
| error | propagates | propagates | propagates |

**Numeric text is read under the locale's conventions.** In Vietnamese `1.234,56` is one thousand
two hundred thirty-four and fifty-six hundredths; under a dot-decimal convention the same text is
not a number at all. Grouping is validated rather than stripped: `1.234.567` reads, and `1.2.3`
is refused rather than misread as 123.

**A number's general form is not its cell format.** Joining a cell that displays
`1.234.567 ₫` to another string gives the digits, with no currency symbol and no grouping.

**The logical literals are never translated.** `TRUE` as text is `TRUE` in every locale, so a
formula's result does not change meaning with the interface language. Numeric text is
deliberately not a logical: `"0"` is a label, and turning it into false would be a guess.

## Ordering across kinds

Sorting is total and deterministic. Kinds order **blank, number, text, logical**, then errors —
errors last because they exist in the order only so a sort cannot get stuck; an operation that
reads one propagates it.

**Equality ignores letter case and nothing else.** `Đà Nẵng` equals `đà nẵng`; it does not equal
`Da Nang`, because those are different places and a lookup that conflated them would be wrong in
a way nobody asked for.

**Ordering uses the locale's collation, and the default ordering ignores case too.** That is a
consistency requirement rather than a simplification: if ordering disagreed with equality, a
binary search over a sorted range could step past a row that `=` would have matched. A
case-sensitive ordering exists under its own name for an operation that asks for it.

Vietnamese alphabetical order has three levels, as a dictionary does:

1. **Letter** — `ă` and `â` are letters after `a`, and `đ` is a letter after `d`, not accents on
   them. So `Cần Thơ` < `Đà Nẵng` < `Vũng Tàu`.
2. **Tone** — ngang, huyền, hỏi, ngã, sắc, nặng: `a` < `à` < `ả` < `ã` < `á` < `ạ`.
3. **Case** — consulted only by the case-sensitive ordering.

Code-point order gets this wrong in a way worth seeing: `Đ` is U+0110, which sits past `Z`, so
sorting by code point files `Đà Nẵng` after `Vũng Tàu`. That is why collation is a plug and not a
refinement.

## Dates are numbers counted from an epoch

A workbook records which of two epochs it counts from:

| System | Serial 0 | Serial 1 | Last serial |
|---|---|---|---|
| **1900** | — (no date) | 1900-01-01 | 2,958,465 → 9999-12-31 |
| **1904** | 1904-01-01 | 1904-01-02 | 2,957,003 → 9999-12-31 |

The same serial therefore means two different dates. Serial 45,000 is **2023-03-15** under the
1900 system and **2027-03-16** under the 1904 system — 1,462 days later, which is four years with
one leap year in them plus the one-day difference in where the two epochs start counting.

**The fractional part is the time of day.** Half a day is noon. A date and a time are one number,
which is why a timestamp needs no second kind.

Calendar arithmetic comes from a date library. There are no month-length tables and no leap-year
arithmetic written here, because getting those subtly wrong is a classic and silent failure.

## The 1900 leap-year discrepancy

**The 1900 system treats serial 60 as 1900-02-29. That date did not exist.** 1900 is divisible by
100 and not by 400, so the Gregorian calendar has no leap day that year.

This is reproduced **deliberately, as an interchange compatibility rule and not a calendar fact.**
The published file formats assign serial 60 to that date, so a file written elsewhere stores it
and expects it back unchanged, and every serial after it is one day ahead of naive day counting:
serial 59 is 1900-02-28 and serial 61 is 1900-03-01.

Two consequences are worth knowing:

- Converting serial 60 gives a **phantom-day** result rather than a date, because there is no date
  to give. Code that reaches for a calendar date without handling it gets a compile error instead
  of a wrong day.
- **The 1904 system is unaffected.** Not by convention but by construction: everything depending
  on the discrepancy lives in one module, no code path under the 1904 system refers to it, and a
  test reads the source and fails if one ever does. The 1904 epoch also begins after the
  discrepancy, so it never meets it.

## What typing into a cell means

Typed text is resolved against the **data locale**, in this order:

1. Nothing typed → **blank**.
2. Leading `=` → a **formula**. The source is handed to the formula engine untouched; nothing is
   parsed, trimmed or corrected at this stage.
3. Leading `'` → **text**, exactly as written, with the apostrophe not part of the value. This is
   how `'0912345678` keeps its leading zero; without the apostrophe the same digits are a number
   and the zero is gone.
4. `TRUE` or `FALSE`, in any case → **logical**. Untranslated, so the Vietnamese words for true
   and false stay text.
5. A date or a time → a **serial**, with a request for a matching format.
6. A number under the locale's conventions → a **number**, with a percentage remembered as one.
7. Anything else → **text**, exactly as typed.

Dates are accepted with `/` or `-`. **Not with `.`**, even though people write `31.12.2026`:
in Vietnamese `.` groups thousands, so accepting it would make `1.234` ambiguous between a number
and the start of a date. Dots give text, which is visible, rather than a wrong date, which is not.

An ambiguous date is read in the locale's order. Under vi-VN, `03/04/2026` is **3 April** — both
components are valid as a day and as a month, so nothing but the locale decides.

Two things are deliberately not resolved, stated here rather than left to be discovered:

- **A date with no year.** Completing `31/12` needs to know what year it is now, and reading a
  clock would make the answer depend on when it was asked. A caller that wants that supplies the
  year.
- **A duration past a day.** `25:00` stays text: reading it as a time of day would make it
  indistinguishable from a real one, and durations belong to a number format.
