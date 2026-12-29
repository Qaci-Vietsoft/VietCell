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
  Main --> Rehearse[Optional versioned release rehearsal]
  Rehearse --> Artifact[Verified optimized Windows, macOS and Linux artifact]
  Tag[Version tag on a verified main commit] --> Release[Release resolver]
  Artifact --> Release
  Release --> Draft[Complete draft with three ZIPs, checksums and manifest]
  Draft --> Publish[GitHub Release or pre-release]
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
Release builds use a separate `release` cache containing `target/release` rather than native test
outputs. A rehearsal dispatched from main saves a shared snapshot; maintenance keeps one release
snapshot per OS. Tag runs restore the default-branch cache and do not save isolated tag snapshots.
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

## Versioned CD

`Release` publishes portable packages for the three default platforms when a SemVer tag is
pushed. Asset names follow the DevOps contract `<app-id>-<version>-<platform>.zip`, lowercase,
with the tag's leading `v` removed: tag `v1.2.0` publishes `vietcell-1.2.0-windows-x64.zip`,
`vietcell-1.2.0-macos-arm64.zip` and `vietcell-1.2.0-linux-x64.zip`, each with a `.sha256`, plus
`vietcell-1.2.0-manifest.json`. `tools/ci/release_policy.py::names()` is the single source of
these names. Other assets, such as a user guide PDF, may be attached by hand. Examples:
`v0.1.0-rc.1` creates a GitHub pre-release; `v0.1.0` creates a regular release. Both desktop and
CLI package versions must match the tag's base version (or its exact prerelease version).
Tags with leading-zero numeric identifiers or build metadata are rejected.

Release verification is independent of current main: an older commit is eligible if it belongs
to main history and that exact SHA has successful same-repository main `ci.yml` evidence with
`ci-gate` passed. PR/fork evidence, unrelated workflows, moving tags and missing gates fail before
building. CI is not repeated for a version tag. If a tag arrives while main CI is still running,
the workflow fails with an instruction to rerun after CI completes.

For the fastest delivery, rehearse the candidate **after main CI passes**, then push a tag to
the same revision. Manual dispatch runs from main and defaults to `dry_run=true`; a missing tag
then means the current main candidate. Dry runs create neither a tag nor a GitHub Release.

```powershell
gh workflow run release.yml --repo Qaci-Vietsoft/VietCell --ref main -f tag=v0.1.0-rc.1 -f dry_run=true
# After the rehearsal passes, tag its recorded source SHA, not a later main revision.
git tag -a v0.1.0-rc.1 <verified-source-sha> -m 'VietCell v0.1.0-rc.1'
git push upstream refs/tags/v0.1.0-rc.1
```

A successful rehearsal builds only the desktop and CLI with `cargo build --locked --release
-p vietcell -p vietcell-cli` on `windows-2025`, `macos-15` (arm64) and `ubuntu-24.04`, packages
each with `tools/package-release.ps1` (which refuses a dirty tree for the release profile), runs
the actual CLI demo, and checks notices, binary/ZIP hashes and Unix executable bits. The
`assemble` job reverifies all three archives, writes the manifest and uploads one versioned
artifact for 30 days; a missing or failed platform stops the release. The per-platform steps
live in `.github/actions/package-release`, which `Package smoke` also runs on pull requests that
touch packaging: it builds, packages and verifies all three platforms (including macOS arm64,
which `ci-gate` does not build) and keeps the ZIPs as 7-day run artifacts. It publishes nothing
and is not part of `ci-gate`; still rehearse `Release` before tagging. The tag workflow selects an
unexpired successful same-repository main rehearsal for that exact tag and SHA, downloads it by
artifact ID, verifies its digest and rechecks its contents and original CI run. Promotion skips
all platform builds. If no suitable artifact remains, the workflow builds and verifies it once.
The fast development preview remains separate and is never promoted as an optimized release.

Only the delivery job has `contents: write`; source checkouts do not persist credentials. Files
are uploaded to a draft, existing asset names are accepted only when size and SHA-256 match, and
the draft becomes public after all three assets and the tag/CI evidence are checked again.
Release notes include source, CI evidence, package checksum and generated changes. Prereleases
do not replace the latest stable release. Completed published versions are skipped on rerun;
conflicting or incomplete published releases are refused rather than overwritten.

If an upload fails, use **Re-run failed jobs**, which reuses the successful package artifact and
resumes matching draft assets. Do not rebuild and clobber a partial draft: ZIP timestamps can
change its digest. A rerun with conflicting bytes stops and leaves the draft unchanged.
For manual publication after a tag already exists, dispatch `Release` on main with the exact tag
and `dry_run=false`. Tags created by another workflow's `GITHUB_TOKEN` do not trigger a push run;
that workflow must explicitly dispatch `Release` instead.

These packages use Cargo's optimized release profile but still carry `mvp_complete=false`.
Publishing a version does not certify all WBS/MVP work complete. Installers, code signing and
in-app automatic updates are outside this portable package delivery workflow.

Local equivalents:

```powershell
python tools/ci/lint_workflows.py
python -m unittest discover -s tools/ci -p 'test_*.py'
cargo xtask ci --no-skips
cargo check --locked -p vietcell-io -p vietcell-pdf --target wasm32-unknown-unknown
```

## VietSoft acceptance

The pinned OpenSpec CLI is 2.3.0 (`npm ci --ignore-scripts`, Node >=22.20). Preflight validates
all specs/changes, the generated spec book, the feature matrix and the tracked VietSoft records,
and runs the independent process-tool scenario tests. Main regression also runs nightly at
00:00 Asia/Ho_Chi_Minh. Preview eligibility still requires successful push-to-main evidence;
nightly and PR runs do not publish previews.

`VietSoft assurance` separately builds the real macOS app/CLI and runs all ten gates on
`macos-15-intel`. Its Linux coverage job installs cargo-llvm-cov 0.9.1 and measures the entire
workspace with a 70% line threshold. No crate is excluded to raise the result. Logs/LCOV and
failed macOS comparisons are retained for 14 days even when the jobs fail. These results remain
pending until the hosted run finishes; they do not prove fresh installation or human acceptance.
The tooling choices are grounded in the [OpenSpec installation guide](https://github.com/Fission-AI/OpenSpec/blob/main/docs/installation.md),
[cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov) and
[GitHub runner labels](https://docs.github.com/en/actions/reference/runners/github-hosted-runners).

The available credential has Write access and no administrator permission. An administrator must
require `ci-gate`, `macos`, `coverage`, at least one independent human approval, stale-approval
dismissal and no force-push/bypass on main. Until then, enforce the same conditions procedurally.
The maintainer/agent may use `gh pr merge --merge --match-head-commit <sha>` only after G1,
independent QA/report review, current human PR approval, task completion and technical gates all
pass. A technical CI success alone does not authorize merging an unaccepted change.

See [M1 readiness](process/m1-readiness.md) for 16/17/18 December gates and the still-proposed
VietCell milestone assignment. `python tools/process/check.py --release --json` must fail while
required acceptance evidence is pending. SSO, code signing, user trials, security review and
market deployment require their actual owners; neither a GitHub Release nor this checker
certifies G2/G3/G4. The bootstrap PR stays draft pending human acceptance.
