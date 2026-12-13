# Integration workflow

- Use `upstream` for Qaci-Vietsoft/VietCell. Start small branches from current `upstream/main`.
- Commit and push reviewable checkpoints frequently. Open PRs directly against `main`.
- Within the user's authorization to integrate work, merge each completed PR after the current
  head passes CI. Use `gh pr merge --merge --match-head-commit <sha>`; never bypass checks or force-push main.
- `ci-gate` must pass: preflight, both native platforms and wasm. A skipped/cancelled check is not a pass.
- Keep the full `cargo xtask ci --no-skips` contract. Changes to CI must be validated with pinned
  actionlint and `python -m unittest discover -s tools/ci -p 'test_*.py'`.
- Windows previews come from successful main CI through the separate preview workflow.
- See `docs/ci-cd.md` for cache retention and the integration process. Do not label all MVP work
  complete when delivering an independently validated feature milestone.
