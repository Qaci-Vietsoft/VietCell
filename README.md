# VietCell

A self-reliant spreadsheet application written in pure Rust, targeting Microsoft Excel's
documented behaviour as its parity goal, with Vietnamese (vi-VN) as a first-class locale.

**A minimal native spreadsheet and CLI are runnable.** You can create workbooks, edit cells
with Vietnamese numeric input, navigate, undo/redo, and add, rename, copy, move, hide/show,
delete and colour sheet tabs. These use the same registered engine commands.
The File ribbon creates classroom templates, opens/saves XLSX, previews CSV/TSV and exchanges
ODS values. Home applies custom number formats and Insert provides cell links and symbols.
File settings switch the display locale. Formulas now calculate with automatic/manual modes,
F9, dynamic arrays, relative fill/copy, AutoSum, defined names and a searchable function library. See
[formula support](docs/formulas.md) for verified examples and limits. The 48 requested CEL rows
remain the full scope; this runnable shell is an early milestone, not feature parity.
See [demo progress](docs/demo-progress.md) for verified behaviour and remaining work.

VietSoft delivery follows [the repository process](docs/process/README.md). The
[M1 readiness review](docs/process/m1-readiness.md) reconciles the supplied WBS with code
evidence and the 16/17/18 December submission, security and deployment gates. VietCell's
assignment to M1 still awaits PM confirmation; a portable preview is not market acceptance.

Run the desktop app with `cargo run -p vietcell`. List headless commands with
`cargo run -p vietcell-cli -- list --json`.
Pass a workbook path to the desktop executable to open it on launch. Ctrl+F1 toggles the
ribbon. Windows preview downloads and packaging instructions are described in
[Windows preview](docs/windows-preview.md); the complete MVP is still in progress.

## Where to start

| File | What it is |
|---|---|
| [`docs/huong-dan-su-dung/`](docs/huong-dan-su-dung/README.md) | Hướng dẫn sử dụng VietCell bằng tiếng Việt, có ảnh chụp màn hình |
| [`ROADMAP.md`](ROADMAP.md) | The 17 changes, their dependency order, and implementation order |
| [`docs/vietsoft-integration.md`](docs/vietsoft-integration.md) | How VietCell fits the supplied VietSoft design and launcher references; verified facts and missing integration contracts |
| [`docs/commands.md`](docs/commands.md), [`docs/history.md`](docs/history.md) | Implemented command/session APIs, history budgets and outstanding panic semantics |
| [`docs/feature-matrix.md`](docs/feature-matrix.md) | Every Excel and Google Sheets ribbon feature mapped to the capability that specifies it |
| [`SPEC.md`](SPEC.md) | Generated view of the 52 currently synced main capabilities; change deltas describe the remaining plans |
| [`openspec/specs/`](openspec/specs/) | The current specification, one file per capability |
| [`openspec/changes/`](openspec/changes/) | Each change's proposal, spec deltas, design decisions and tasks |

## Verifying it

```bash
npm ci --ignore-scripts                      # OpenSpec 2.3.0 pinned; Node >=22.20
npx --no-install openspec validate --all --strict
openspec validate --specs --strict            # expect 52 passed, 0 failed
openspec list                                 # active plans; task completion is not acceptance
cargo xtask ci --no-skips                      # Rust, layering, provenance, boundary and translation gates
python tools/check-vietsoft-design.py          # recorded design colours in both themes
python tools/build-spec-book.py --check       # SPEC.md matches openspec/specs/
python tools/check-feature-matrix.py --check   # the matrix cites no capability that does not exist
python tools/process/check.py --json           # structural consistency; reports pending gates
python tools/process/check.py --release --json # requires every release gate's acceptance evidence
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
  pass. The current foundation catalogue is checked against declared source keys.
