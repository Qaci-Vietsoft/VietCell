# Vietnamese functions

VietCell adds a small number of calculations that Vietnamese users otherwise do by hand. They
are **extensions**, not parity functions, and this document says what that means, what each one
does, and where the edges are.

## The extension namespace

Every extension function is named with the prefix `VN.` — `VN.WORDS`, `VN.NAME`, `VN.LUNAR`
and `VN.SOLAR`. The prefix is a leading dot segment. Published function names use dots *inside* a
name (`NORM.DIST`) and never as a leading namespace, so nothing a parity function is called can
begin with `VN.`, and a reader can tell from the name alone which kind of function they are
looking at.

The prefix is `EXTENSION_PREFIX` in `crates/functions/src/spec.rs`. A test checks this document
against that constant, so the two cannot drift apart.

Three rules follow from the namespace, and the registry enforces the first two:

- An extension declared **without** the prefix is refused.
- A parity function declared **with** the prefix is refused: the name would claim to be ours
  when the behaviour is the published one.
- Extensions are counted apart from parity functions in coverage reporting, because the two
  numbers measure different things — how much of the published library VietCell covers, and how
  much VietCell adds. Adding them together would inflate both.

## Portability: what happens in another application

An extension function does not exist outside VietCell, so a workbook using one will not
recalculate that cell elsewhere. The intended behaviour is that saving such a workbook writes
the formula **and** the last value VietCell computed, so another application shows the number
rather than an empty cell, and that the save reports which cells are affected.

The cached value is written: a saved cell holds both `VN.WORDS(...)` and the reading VietCell
last computed, and reopening the file in VietCell recalculates it
(`crates/engine/tests/qa_localization.rs`, `qa_l10n_vn_functions_survive_save_and_reopen`).

> **Status: not implemented yet.** The save-time report naming the affected cells (part of task
> 1.4 of `vietnamese-language-features`) has not been built. Saving a workbook that uses an
> extension function reports nothing special yet.

## `VN.WORDS` — an amount in Vietnamese words

Writes a number out in words, for the "Bằng chữ" line of an invoice.

```
VN.WORDS(number, [currency], [closing], [lower case])
```

### The reading rules

Vietnamese does not read every digit by its own name. Four places are irregular, and all four
are common enough that getting one wrong makes the result useless:

| Rule | Word | What it does |
|---|---|---|
| tens contraction | `mười` | A ten is "mười", not "một mươi": 10 is `mười`. |
| unit after a ten | `mốt` | One in the units place of a ten is "mốt": 21 is `hai mươi mốt`. It belongs to twenty and above — 11 is `mười một`, never "mười mốt". |
| five after a ten | `lăm` | Five after any ten is "lăm": 15 is `mười lăm`, 25 is `hai mươi lăm`. A bare five is `năm`. |
| zero-tens filler | `lẻ` | A lone unit with no tens takes a filler: 105 is `một trăm lẻ năm`. Vietnamese uses "lẻ" or "linh"; VietCell reads **lẻ**. |

Each rule in this table is named in `crates/functions/src/vn/words/irregular.rs`, has at least
one reference case in `crates/functions/tests/vn_words.rs`, and a test checks that this table
and that code agree.

Two further rules are not irregular forms but do decide the reading:

- **Groups of three.** The magnitude words are `nghìn`, `triệu`, `tỷ`, and past a billion they
  are reused rather than replaced: `nghìn tỷ`, `triệu tỷ`, `tỷ tỷ`. A group with nothing in it
  is skipped along with its word, so a million reads as `một triệu` and not "một triệu không
  nghìn không trăm".
- **A later group reads its zero hundreds.** Only the most significant group may omit its
  hundreds. Every group after it reads a zero hundreds as `không trăm`, because dropping it
  would make 1,005 and 1,050 sound alike — `một nghìn không trăm lẻ năm` against `một nghìn
  không trăm năm mươi`.

### The options

| Option | Default | Effect |
|---|---|---|
| capitalization | **on** | `Một trăm nghìn`. An amount written out on an invoice line starts with a capital letter, which is what this function is for, so this is the default; turn it off for a reading used inside a sentence. |
| currency word | **none** | Appended after the number, for example `đồng`. Not assumed: only the person filling in the invoice knows which currency it is. |
| closing word | **off** | Appends `chẵn`, which says the amount is exact. Off by default, because "chẵn" on an amount that is not exact is a false statement about money. |
| negatives | **refused** | A negative amount returns an error naming the option. On an invoice a negative amount is far more often a mistake in the sheet than something somebody meant to write out. Turn the option on and the reading begins with `âm`. |

### Fractions

**The fraction is read, not dropped.** It is introduced by `phẩy` and then read digit by digit:
1.5 is `một phẩy năm`, and 0.25 is `không phẩy hai năm`.

Two documented limits:

- **Four decimal places.** The fraction is rounded to four places, half away from zero, and
  trailing zeros are not spoken — 1.50 is `một phẩy năm`. Past four places a `f64` carries the
  artefacts of its own arithmetic (0.1 plus 0.2 is not exactly 0.3), and reading those out
  would be reading noise. A fraction that rounds to nothing at four places is not read.
- **Rounding carries.** 1.99999 reads as `hai`, not as one and a fraction that no longer
  exists.

### The magnitude limit

The largest number that can be read out is **9,007,199,254,740,992** (2^53). Past this a `f64`
no longer holds every whole number, so the digits that would be read out are not the digits
anybody entered — the reading would be a confident statement about a number the sheet never
had. A number past the limit returns an error that names the limit. The limit is where the
storage stops being exact; it is not a round number somebody chose.

`NaN` and infinity are refused the same way.

## `VN.NAME` — a Vietnamese name in its parts

Splits a personal name into family, middle and given parts.

```
VN.NAME(name, [part])
```

### The convention

A Vietnamese name is written **family name first, then any middle names, then the given name**.
In `Nguyễn Văn An`, the person is called `An`. A list of people in Vietnam — a class list, a
payroll, a phone book — is ordered by the **given** name, which is why knowing which token is
which matters: a spreadsheet that treats the first word as the given name gets a whole country's
worth of names backwards.

The split is by position, which is the one thing about a Vietnamese name that is reliable:

| Tokens | Family | Middle | Given |
|---|---|---|---|
| 3 or more | the first | everything between | the last |
| 2 | the first | — | the last |
| 1 | — | — | the only token |
| 0 | — | — | — |

A one-token name goes to the **given** name, because that is the part a person is called by and
the part a column sorts on.

Spacing is not preserved: tokens are rejoined with one space each, so a name typed with two
spaces between tokens comes back with one.

### When the split may be wrong

The split always produces an answer. Some names do not fit the positional rule, and the function
reports that rather than handing back a confident answer somebody then sorts a payroll by. Three
reasons are reported:

| Reason | When |
|---|---|
| the name has too few parts to split | One token, or none. |
| the family name may be both of the first two tokens | Either the pair is a compound family name in its own right (`Tôn Thất`, `Nguyễn Phúc`, `Công Tằng`), or the second token is a family name of its own and the person carries one from each parent (`Nguyễn Trần Minh Anh`). Position cannot tell either from `Trần Văn Nam`, where the second token is an ordinary middle name. |
| the first token is not a recognised family name | Not an error. Vietnam has family names outside any list, and names get entered in a hurry. It is a signal that the first token may not be a family name at all — which is exactly when a person should look. |

Both lists the signal uses — common family names, and compound family names — are deliberately
short and are used **only to raise a doubt**. A name is never rejected for being absent from
them. Matching ignores case and accents, so a column typed as `NGUYEN VAN AN` still gets the
same signal as `Nguyễn Văn An`.

### What this never does

**The function never rewrites the source cell, and never changes the name.** The parts are the
tokens exactly as they were written:

- No diacritics are restored. `Nguyen Van An` is split, not corrected to `Nguyễn Văn An`.
  Restoring tone marks from unaccented text is guesswork — `ba`, `bà`, `bá`, `bả`, `bã` and `bạ`
  are six different words — and guessing at somebody's name is worse than leaving it as typed.
  This is an explicit non-goal, not a missing feature.
- No case is changed. `ĐẶNG tRẦN cÔN` splits with its case intact.
- No spelling is normalised. A letter written as a base character plus a combining mark stays
  that way, because changing it would change the bytes of a name in somebody's file.

Putting the parts back together returns the name character for character, which is what a test
in `crates/functions/tests/documentation.rs` and the round-trip test in `join.rs` hold in place.

## What is not covered, across all of these

- No published Vietnamese citation is recorded for the reference cases yet. The cases cite the
  requirement and the rule table, both checkable in this repository; a citation of a grammar or
  of the ministry circular that governs invoice wording needs someone who can hold the document
  open, and task 2.5 stays open until then.
- The functions are resolved around the pinned evaluator, not inside it (the evaluator has no
  extension point for host functions): after an ordinary pass, each `VN.` call's arguments are
  evaluated in its cell, the call is replaced by its result in the evaluator's copy of the
  formula only, and the workbook is recalculated so dependents see it
  (`crates/engine/src/calc_vn.rs`). The cell's own formula text is never changed. The limit of
  this: a `VN.` call whose argument is a LET or LAMBDA parameter cannot be evaluated outside
  that scope and gives an error.

## `VN.LUNAR` and `VN.SOLAR` — the Vietnamese lunar calendar

```
VN.LUNAR(date, [part])
VN.SOLAR(day, month, year, [leap])
```

`VN.LUNAR` gives the lunar date written `d/m/yyyy`, with a leap month written `d/m nhuận/yyyy`
(23/05/2020 is `1/4 nhuận/2020`). `part` returns one piece instead: `ngày`/`day` (1),
`tháng`/`month` (2), `năm`/`year` (3), or `nhuận`/`leap` (4, TRUE or FALSE). `VN.SOLAR` goes
back: the date of a lunar day, with `leap` choosing the leap month of that number; a leap month
in a year that has none, or a day 30 in a 29-day month, is an error.

The conversion is Hồ Ngọc Đức's published astronomical algorithm (new moons and solar terms by
the Jean Meeus series), reckoned in **UTC+7** whatever the machine's timezone — which is why
Vietnam's Tết in 1985 fell on 21 January, a month before China's. Valid for the Gregorian years
1900 to 2199; outside that the function returns an error rather than an extrapolated date.
Reference cases (`crates/functions/src/vn/lunar.rs`): Tết in selected years from 1900 to 2026, the leap months of 2020 (4th), 2023 (2nd) and 2025 (6th), and a day-by-day round
trip from 1960 to 2040.

`AMLICH`, the name some Vietnamese spreadsheet add-ins use, is not registered: an extension
must carry the `VN.` prefix (see the namespace section above).

`VN.NAME(full_name, [part])` takes `họ`/`family` (1), `đệm`/`middle` (2) or `tên`/`given` (3),
and returns the given name when `part` is left out.
