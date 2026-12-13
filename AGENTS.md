# VietSoft workflow

- Read `docs/quy-trinh/README.md` and `docs/process/README.md` before changing behaviour.
- New changes use a Vietnamese proposal, delta, design and tasks; keep OpenSpec keywords in
  English. Use one intent, one owner and a verb-first change/branch name. Existing English
  plans are migration debt; do not translate or close them without verifying their contents.
- Product implementation requires a recorded human G1 approval of the exact proposal/delta.
  A request to continue coding is not evidence of an independent spec review.
- An independent testing agent/session must write scenario tests from the approved spec before
  implementation and verify the built revision afterwards. Delegate that testing work to a
  separate agent with only the proposal/spec and build as inputs, never design/tasks/code history.
  It may write only scenario tests, evidence and test-report.md. The implementation agent must
  not alter or disable those tests. Record pre-G1 tooling checks as provisional, not accepted QA.
- Before merge require all tasks complete, no critical verification findings or open blocker/high
  defects, independent QA evidence reviewed by a human, a current human PR approval and green CI.
  Do not merge a PR that lacks these records, even if all technical tests pass.
- Archive only a fully verified and approved change after merge, in a separate commit. A complete
  checklist alone is not acceptance. Keep legacy unverified changes open with their missing gates.
- Update the tracked Daily, change/release tracking, test and defect registers. Never backdate
  approvals, fabricate signatures, user trials, coverage or G2/G3/G4 outcomes.

The initial `update-vietsoft-workflow` change bootstraps repository tooling/docs at the user's
request; it changes no spreadsheet behaviour. Its implementation checks remain provisional until
human review. It must stay a draft PR while the process/release gates lack their evidence.

## Integration workflow

- Use `upstream` for Qaci-Vietsoft/VietCell. Start small branches from current `upstream/main`.
- Commit and push reviewable checkpoints frequently. Open PRs directly against `main`.
- Within the user's authorization to integrate work, merge a completed PR only after both the
  VietSoft acceptance gates above and current-head CI pass. Use
  `gh pr merge --merge --match-head-commit <sha>`; never bypass checks or force-push main.
- `ci-gate` must pass: preflight, both native platforms and wasm. A skipped/cancelled check is not a pass.
- Keep the full `cargo xtask ci --no-skips` contract. Changes to CI must be validated with pinned
  actionlint and `python -m unittest discover -s tools/ci -p 'test_*.py'`.
- Windows previews come from successful main CI through the separate preview workflow.
- Versioned releases use `Release`: rehearse from main with `dry_run=true`, then push the
  matching SemVer tag. Promote the verified artifact when available; do not rebuild or overwrite
  a published version. See `docs/ci-cd.md` for retries and release commands.
- See `docs/ci-cd.md` for cache retention and the integration process. Do not label all MVP work
  complete when delivering an independently validated feature milestone.
