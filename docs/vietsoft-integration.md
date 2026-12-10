# VietCell within VietSoft

VietCell is a spreadsheet application in VietSoft. The shared design language belongs to
VietSoft; spreadsheet behaviour and the toolkit-free engine remain owned by VietCell. This
record reconciles the references supplied by the project PIC on 10 December 2026. It is a
handoff and implementation guide, not a claim that the desktop application ships today.

## Evidence and its limits

| Reference | What was inspected | What it establishes |
|---|---|---|
| `Downloads/system design/VietSoft/VietSoft/README.md`, `tokens.json`, component documentation and `assets/Apps/VietCell.svg` | Local files; source metadata says `dev@a28296b`, synced 2026-12-09 | Current design tokens, typography, naming, app identity and known accessibility exceptions |
| `Downloads/system design/V-Launcher — layout desktop.html` | Rendered in a browser; inspected the installed-app, Store, installation and offline screens | Intended interaction and visual examples, not a running service or an API specification |
| `Downloads/file cai test/feco-launcher-window.exe` | File identity; attempted native launch produced no observable launcher window | A Windows reference binary exists; installation, opening VietCell and update behaviour remain unverified |
| `Downloads/file cai test/feco-launcher-macos` | File identity only, on Windows | A macOS reference binary exists; it was not executed |

The supplied package describes Askama HTML/CSS components. It contains no JavaScript component
runtime, Rust UI library, launcher SDK, app manifest schema, authentication contract or release
signing configuration. The README explicitly says the Slint launcher does not yet consume its
tokens. Matching the package therefore means adapting its design values to VietCell's interface,
not replacing the approved egui/eframe architecture with Slint or embedding the Store in a sheet.

`docs/reference/vietsoft-design.json` records the design facts used here and SHA-256 identities
of the supplied references. Hashes identify inputs; they do not establish a trusted signature,
permission to redistribute assets, or that a binary works. No reference binary, upstream source,
logo or font has been bundled into VietCell by this review.

## Design mapping

| VietCell surface | Shared source | Implementation obligation |
|---|---|---|
| Window, panels, menus, dialogs | `vs-bg`, `vs-card`, `vs-heading`, `vs-fg`, `vs-muted`, `vs-muted-fg`, `vs-border` | One light/dark token definition in `crates/ui/src/theme.rs`; no hard-coded colours in controls |
| Primary action | `vs-primary-strong` with `vs-on-primary` | Indigo platform action colour; green app identity does not replace the shared action palette |
| Links and selected text | Light: `vs-primary-strong`; dark: `vs-secondary` / `vs-heading` | Do not use the dark primary background colour as small text on a card; test each actual pair |
| Focus | `vs-ring` | Visible 3px ring and 3px separation; keyboard navigation and accessible names in Vietnamese |
| Outcome/status area | `vs-ok-*`, `vs-wait-*`, `vs-bad-*`, `vs-info-*` | Translate text and include a label or glyph; partial/unsupported/failure must remain distinct |
| App identity | Original `VietCell.svg`, tint `#08774D` | Use the supplied mark once its redistribution terms are recorded; do not redraw or substitute another app's mark |
| UI type | Be Vietnam Pro, weights 400/500/700/800 | Embed offline fonts with the supplied OFL text and attribution; verify Vietnamese glyphs and stacked marks |
| Density and scale | `pad`, `gap`, their compact variants, named control/radius tokens | Map CSS pixels to logical UI units, preserve user/system scale, and test long Vietnamese labels |
| Motion | 150/220/400ms; reduced-motion setting | Honour reduced motion; no decorative animation in editing or command execution |
| Sheet contents | Workbook formats and independent sheet tokens | Platform theme must not rewrite cell formatting, workbook colours, history or modified state |

The provided fonts are twelve **WOFF2 subsets**, not one complete native font. The desktop font
task must obtain a complete OFL TTF/OTF or produce a licensed, reproducible conversion/merge and
check coverage. Loading only the Vietnamese subset omits Latin glyphs. Do not simply rename a
WOFF2 file to `.ttf`. No font is shipped until that task is verified.

The web tokens specify 44 logical pixels for hit targets and 48 for ordinary controls. Treat
those as shared defaults for dialogs and app chrome. A dense spreadsheet grid still needs its
own documented layout and keyboard accessibility; do not enlarge every cell to a Store button.

The source documents known contrast exceptions: `vs-border` is decorative, not a sufficient
input boundary; the dark primary colour is not small-text colour on dark cards. A control
boundary can use `vs-muted-fg`; a dark link uses `vs-secondary`. These semantic mappings must
pass the existing 3:1 non-text and 4.5:1 text requirements. Copying every CSS usage unchanged
would violate VietCell's accessibility requirements.

Voice: Vietnamese first for Vietnamese users, English source keys with locale catalogues,
short sentence-case labels, action verbs, and factual messages. Do not copy sample security,
storage, billing or availability claims into the app before they are verified. French and
Japanese in the Store do not establish additional VietCell shipping locales: the locale set is
described for `services/feco-server` and selected by `Accept-Language`, an HTTP header rather
than anything a desktop application reads, and the supplied font ships only `vietnamese`,
`latin-ext` and `latin` subsets with no CJK coverage, so even the Store's Japanese falls back to
a host font. Adding those catalogues here would produce two empty files and a check that
honestly reports itself skipped.

The package also confirms, from outside this repository, two decisions already made in
`crates/core/src/coerce.rs`: "Số dùng dấu chấm ngăn nghìn: 1.248 V-Coin" groups thousands with a
dot and leaves the comma as the decimal mark, which is why a dot cannot also be a date separator
-- accepting `31.12.2026` would make `1.234` ambiguous between a number and the start of a date.
The source's rule "chỉ nói điều đã được xác nhận" is the same rule as the outcome model's refusal
to present `Partial` or `Unsupported` as success.

## Launcher and application responsibilities

| Owner | Responsibility | Current evidence |
|---|---|---|
| VietCell | Registered spreadsheet commands; document lifecycle; explicit unsaved-change decisions; local editing without a mandatory network/account dependency | Foundation requirements; session/lifecycle implementation still pending |
| V-Launcher / platform | Catalogue, download, installation, updates, rollback and revocation | Shown in the prototype; not verified against a working launcher |
| Joint integration | Stable app identity, launch arguments, file-open handoff, exit behaviour, supported targets, release metadata and compatibility | No contract supplied; record and test it before implementation |
| Platform security/release owners | Verification policy, trusted keys, signature/manifest formats, publication and rollback operations | Prototype mentions HTTPS, SHA-256 and TUF, but supplies no wire format or trust roots |

No launcher endpoint, token format, deep-link scheme, app id or SSO flow is inferred here.
Neither a launcher account nor V-Coin is a requirement for editing a local spreadsheet.
The prototype's `1.4.2`, `92 MB`, installed counts and update counts are mock data, not release
versions, measured package sizes or completed work. The Cargo packages remain version `0.1.0`.

Before packaging, obtain from the VietSoft integration owner:

1. Catalogue/app identifier and the versioned manifest schema, with a real example.
2. Windows/macOS package layout, executable names, arguments and file associations; whether
   opening files uses arguments, IPC or another contract. Paths with spaces/diacritics need tests.
3. Ownership of installation/update versus app recovery, including how unsaved work survives
   shutdown, failed update and rollback; no forced discard by a launcher command.
4. Signing/hash metadata, trust-root delivery and revocation/offline policy, plus supported
   architectures, OS versions and minimum compatible launcher version.
5. Whether settings such as language, theme and scale are passed to applications, and their
   schema and precedence. Until a contract exists, use VietCell's own system/user preferences.
6. Redistribution terms for the brand/app marks and icon set; the package includes the font's
   OFL text but does not supply a blanket asset licence.

These missing inputs concern launcher integration and release work. They do not block the
toolkit-free command/session foundation.

## Landing order and verification

1. Complete `foundation-core-and-command-model`: validated parameters, honest shared outcome
   formatting, session/history rollback, Vietnamese messages and CI with no skipped checks.
2. Implement cell storage (change 3 group 1), then `runnable-shell-and-feature-reachability`.
   Its font tasks 2.4/2.5 and theme task 4.6 use the mapping above; add original assets only
   with attribution. Demonstrate editing, selection, undo and unsupported-result reporting.
3. Extend that shell in `ui-shell-and-accessibility`, covering both themes, Vietnamese, text
   scaling, reduced motion and a light sheet under dark chrome. Existing accessibility and
   command-reachability gates still apply.
4. Plan launcher packaging as a separate platform integration change once its contract is
   available. Installation, signing and publishing are not covered by XLSX import/export.

Run `python tools/check-vietsoft-design.py` to check the recorded semantic colour pairs. With
`--source <directory-containing-tokens.json>`, it also checks the supplied token identity and
values against the snapshot. This validates reference data only; it does not certify a GUI,
font renderer, binary, TUF implementation or launcher integration.
