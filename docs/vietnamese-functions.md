# Vietnamese functions

VietCell adds a small number of calculations that Vietnamese users otherwise do by hand. They
are **extensions**, not parity functions, and this document says what that means, what each one
does, and where the edges are.

## The extension namespace

Every extension function is named with the prefix `VN.` — `VN.WORDS`, and later `VN.NAME` and
`VN.LUNAR`. The prefix is a leading dot segment. Published function names use dots *inside* a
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

> **Status: not implemented yet.** The save-time warning and the cached-value write are task 1.4
> of `vietnamese-language-features` and have not been built. Until they are, saving a workbook
> that uses an extension function reports nothing special. Do not rely on the behaviour
> described in the paragraph above; it describes where this is going, not where it is.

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

### What is not covered

- No published Vietnamese citation is recorded for the reference cases yet. The cases cite the
  requirement and the rule table, both checkable in this repository; a citation of a grammar or
  of the ministry circular that governs invoice wording needs someone who can hold the document
  open, and task 2.5 stays open until then.
- The function is not callable from a formula yet. It is declared in the registry and
  implemented and tested as a library function; wiring extensions into the evaluator is separate
  work.
- `VN.NAME` and `VN.LUNAR` are not implemented.
