# QACI integration and preview delivery

Make small commits, push checkpoints and open each PR against `main`. Merge a validated PR after
its checks pass; avoid stacking new feature PRs on long-lived feature branches. A feature need
not represent the entire MVP to be integrated, but its scope and remaining limitations must be
clear. Use a merge commit and match the reviewed head SHA; do not use an admin bypass.

```mermaid
flowchart LR
  PR[PR to main] --> Fast[Format, workflow lint, policy tests]
  Fast --> Linux[Linux: all ten gates]
  Fast --> Windows[Windows: all ten gates]
  Fast --> Wasm[Byte codecs on wasm32]
  Linux --> Gate[ci-gate]
  Windows --> Gate
  Wasm --> Gate
  Gate --> Merge[Maintainer or agent merges the checked head]
  Merge --> Main[CI on main]
  Main --> Preview[Separate Windows preview, CLI demo and checksums]
```

`ci.yml` runs on PR updates, main pushes, merge groups and manual dispatch. New PR commits cancel
superseded PR runs. Main verification is allowed to finish and save its cache; the latest pending
main run is retained. The native matrix still runs `cargo xtask ci --no-skips` on both platforms.
`ci-gate` fails when any required job fails, is cancelled or is skipped. It is the stable check
name to require in main protection rules. Preflight uses pinned actionlint 1.7.12 with release
SHA-256 verification, plus standard-library Python policy tests.

Rust 1.100.1 is pinned in `rust-toolchain.toml`. CI disables incremental compilation and debug
symbol generation for dev/test profiles; debug assertions, lint severity, tests and recordings
remain enabled. Desktop/CLI packaging builds the whole workspace with all targets so its feature
union matches CI and reuses the tested egui dependencies.

Caches are scoped by OS, architecture, compiler, dependency manifests and native/wasm profile.
PRs restore available main caches. Only a successful main job saves a new revision snapshot;
cancelled/failed PRs no longer create immutable partial snapshots. During migration, native jobs
can restore an existing v3 cache. Daily maintenance removes caches of closed PRs, retains two
recent main native snapshots per OS and one wasm snapshot, and retires a legacy main cache only
after the same OS has a successful v4 native replacement. Unrecognized branch caches are retained.
Manual maintenance defaults to a dry run:

```powershell
$env:GITHUB_REPOSITORY='Qaci-Vietsoft/VietCell'
python tools/ci/cache_maintenance.py
python tools/ci/cache_maintenance.py --apply
```

`Windows preview` is a separate workflow, so packaging does not delay PR checks. It resolves a
successful `ci-gate` for the current main SHA before checking out the source to package. Stale
main runs, PR/fork runs and unrelated workflow successes cannot publish a preview. Manual dispatch
also requires successful current-main CI.

Stale completions are filtered before joining the preview-build concurrency group, so rerunning
an older CI cannot cancel the current verified package. Main is checked again after evidence lookup.
Artifacts include the source SHA, notices, CLI demo, sample workbook and SHA-256 checksums;
retention is 14 days. Failed UI comparisons remain available
for seven days. This is preview distribution; `BUILD-INFO.json` keeps `mvp_complete=false`.

Local equivalents:

```powershell
python tools/ci/lint_workflows.py
python -m unittest discover -s tools/ci -p 'test_*.py'
cargo xtask ci --no-skips
cargo check --locked -p vietcell-io -p vietcell-pdf --target wasm32-unknown-unknown
```

The repository's built-in auto-merge setting is currently disabled. The available credential has
Write access, so repository protection and auto-merge settings need an administrator. Until those
are configured, the maintainer/agent performs the checked-head merge through `gh pr merge --merge
--match-head-commit <sha>`. A `ci-gate` success is required by the integration procedure.
