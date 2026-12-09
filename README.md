# VietCell

A self-reliant spreadsheet application written in pure Rust, targeting Microsoft Excel's
documented behaviour as its parity goal, with Vietnamese (vi-VN) as a first-class locale.

**This repository currently holds specifications only — there is no implementation yet.**

## Where to start

| File | What it is |
|---|---|
| [`ROADMAP.md`](ROADMAP.md) | The 16 changes, their dependency order, and a workable implementation order |
| [`docs/feature-matrix.md`](docs/feature-matrix.md) | Every Excel and Google Sheets ribbon feature mapped to the capability that specifies it |
| [`SPEC.md`](SPEC.md) | Generated single-file view of all 69 capabilities |
| [`openspec/specs/`](openspec/specs/) | The current specification, one file per capability |
| [`openspec/changes/`](openspec/changes/) | Each change's proposal, spec deltas, design decisions and tasks |

## Verifying it

```bash
npm install -g openspec                      # or: openspec install
openspec validate --specs --strict            # expect 52 passed, 0 failed
openspec list                                 # 16 changes, 0/N tasks each
python tools/build-spec-book.py --check       # SPEC.md matches openspec/specs/
python tools/check-feature-matrix.py --check   # the matrix cites no capability that does not exist
```

## Project constraints

Binding on every change; they live in [`openspec/config.yaml`](openspec/config.yaml):

- **Clean room.** Excel behaviour is derived only from Microsoft's public documentation, the
  published interchange specifications (ECMA-376 / ISO-IEC 29500) and black-box observation.
  No decompilation, no reading an Office installation, no copied code, assets or wording.
- **Engine-first layering**, enforced by a check: nothing below the interface layer may depend
  on a GUI toolkit, windowing or native dialogs.
- **Every state change goes through one registered command**; every feature works headless.
- **No `unsafe`**; non-test code does not panic.
- **Nothing partial is reported as success** — in the GUI, the CLI or automation.
- **Vietnamese is a shipping requirement** of every user-facing change, not a later translation
  pass. 106 of the 523 requirements carry a Vietnamese obligation, across 43 of 69 capabilities.
