# Design

## Context

See `proposal.md` — Why. This change fills the hole `foundation-core-and-command-model`
deliberately left: that change's typed-entry, coercion and ordering requirements all take locale
conventions as an input, and nothing supplies them yet.

Two constraints are specific to this change. The format-code language is an *interchange*
language — the codes live inside files written by other applications, so its syntax is not ours
to design, only to implement from the published specification. And Vietnamese text is the one
place where the usual "just use the standard library" answer fails: Rust's `str` comparison
orders by code point, which puts the letter D with stroke far from D and scatters the
diacritic-bearing vowels.

## Goals / Non-Goals

**Goals:**

- One parser from format code to a structure, and one formatter from value plus structure to
  display text, so every surface (grid, formula bar, print, PDF, CSV export, automation) produces
  identical text.
- Locale conventions as loadable data, so a new locale is a file rather than a code change.
- Vietnamese collation and case folding correct enough to sort a customer list the way a
  Vietnamese reader expects.

**Non-Goals:**

- A general-purpose internationalization library. Only the conventions the spec lists are
  modelled; calendars other than Gregorian, and locales with non-Gregorian era years, are out.
- Formula-level text functions. They call this crate; they are specified in `function-library`.
- Shaping and font fallback for Vietnamese rendering. Layout is
  `ui-shell-and-accessibility`'s; this change is about the text's identity and order, not its
  pixels.

## Decisions

### Parse format codes once into a structure, cache by code string

A format code is parsed into `Format { sections: [Option<Section>; 4] }`, where a `Section` is a
vector of parts (digit runs, literals, date patterns, bracketed directives) plus an optional
colour and condition. The workbook interns format codes, so the parse happens once per distinct
code, not once per cell per frame.

*Alternative considered:* interpret the code string directly while formatting. Rejected — the
grid formats thousands of visible cells per frame, and re-scanning a code per cell puts string
parsing in the render loop.

### The formatter is a pure function with no locale baked in

`format(value, &Format, &Locale, column_width) -> Display` takes the locale explicitly rather
than reading a global. This is what makes the "a workbook authored under another locale displays
under the reader's locale" requirement mechanical, and it makes the formatter trivially testable
across locales.

`column_width` is an input because the General format and the repeat-and-fill marker genuinely
depend on it. Callers with no width (CSV export, automation) pass the unconstrained case, which
is a documented variant rather than a magic number.

### Minute-versus-month is resolved in the parser, not the formatter

The same pattern letter means month or minute depending on whether a time pattern precedes it.
That disambiguation happens once, during parsing, and the structure stores the resolved meaning.
Deciding it at format time would mean re-deriving context per cell and getting it inconsistently
right.

### Locale definitions are TOML files compiled in, with a runtime loader for development

Each locale is a TOML file under `crates/i18n/locales/`, validated at build time so a locale
missing a required convention fails the build rather than falling back at run time. The loader
rejects an incomplete definition, which is the spec's requirement.

*Alternative considered:* pull conventions from the operating system (ICU, or platform APIs).
Rejected — results would differ between Windows, macOS, Linux and the WebAssembly build, and the
engine must be reproducible and toolkit-free. The OS is consulted only to *choose* a locale, not
to define one.

*Alternative considered:* embed the full CLDR data set. Rejected for size and for scope: the spec
lists a closed set of conventions, and CLDR would bring a large dependency and a general
framework we would then have to constrain anyway. Our vi-VN values are derived from Vietnamese
convention and published locale data, recorded in the locale file's comments.

### The list separator problem is solved by making the parser locale-aware, the file not

A vi-VN user types `;` between arguments because `,` is their decimal separator. The formula
parser therefore takes the locale's list separator, while the stored formula always uses the
interchange comma. The spec's third scenario — an ambiguous comma — is handled by failing with a
message rather than guessing, because guessing silently changes a user's numbers.

This is a dependency in the other direction from the usual: `formula-engine` reads the locale.
It is recorded here because the decision is a locale decision, and the formula change implements
it.

### Collation: a tailored key, not a general collator

Ordering uses a sort-key function per locale. For vi-VN the key is built from a tailoring table —
a letter order list (`a, ă, â, b, c, d, đ, e, ê, …`) plus a tone-mark weight — producing a
multi-level key: base letters first, then diacritics, then tone, then case. Comparing keys is
then a byte comparison, which is fast enough for sorting a large column.

*Alternative considered:* a full Unicode Collation Algorithm implementation (`icu_collator`).
Correct and general, but heavy for two launch locales and it brings a large data table into a
layer-0 crate. The tailored-key route is a decision we can revisit: the interface is
`sort_key(&str, &Locale) -> SortKey`, so swapping the implementation does not touch callers.

*Trade-off accepted:* a tailored table is our own work and can be wrong in a corner. Mitigation is
in the Risks section.

### Normalization form: NFC on entry

Text is normalized to NFC at the boundary (typed entry, paste, import). NFC keeps Vietnamese
precomposed characters compact, matches what the file formats and the web overwhelmingly carry,
and means character counts match what a user sees. The alternative, normalizing lazily at
comparison time, would make a count function and an equality test disagree about the same cell.

*Consequence to document:* a round-trip through VietCell may change the byte encoding of text that
arrived decomposed, while never changing the text's identity. That is a stated behaviour, not a
silent rewrite — it is why the normalization requirement is in the spec.

### Diacritic-insensitive matching is a search parameter, never a mode

`match_text(needle, haystack, MatchOptions { ignore_case, ignore_diacritics })`. There is no
global flag. This is what keeps the interface's find option from changing what a lookup function
returns — the third scenario of that requirement — which would otherwise make formula results
depend on a dialog checkbox.

## Risks / Trade-offs

- **The Vietnamese collation table is hand-built and could be wrong for a corner case.** → Build
  it from published Vietnamese alphabetical order, test it against a fixture list of names and
  place names ordered by a Vietnamese reader, and document the table's source in the locale file
  so a correction is a data change, not a code change.
- **NFC normalization rewrites bytes for decomposed input.** → State it in the spec and in
  `docs/localization.md`, and keep it at the boundary so no internal path has to care.
- **Format-code behaviour is specified by another product's files, not by us.** → Derive from the
  published format specification, and keep a corpus of codes from real files with their expected
  output, so a disagreement is a failing test with a documented source rather than an argument.
- **General format depends on column width, which couples formatting to layout.** → Pass width as
  an explicit parameter with a documented unconstrained variant, so the dependency is visible and
  the headless path is well-defined.
- **Rejecting an ambiguous comma in a vi-VN formula will annoy users who paste formulas from
  elsewhere.** → The message names the expected separator, and the paste path may offer to
  reinterpret the pasted text; silently guessing is still worse than a clear refusal.
- **A tailored sort key is faster but less general than a full collator.** → Keep the `sort_key`
  interface narrow so a later move to a full collator is one crate's change.

## Migration Plan

No migration; nothing exists yet. Order within the change matters: the locale loader and its
build-time validation land before the formatter, so the formatter is never written against a
partially-specified locale.

## Open Questions

- Whether to ship a second non-English, non-Vietnamese locale in the first release to prove the
  data-driven design. Deferrable: it changes no requirement, only how early a third locale file
  appears.
- Whether the paste path should offer to reinterpret a comma-separated formula under vi-VN.
  Deferrable: the spec requires a clear refusal, and an offer on top of that is an additive
  interface change owned by `ui-shell-and-accessibility`.
