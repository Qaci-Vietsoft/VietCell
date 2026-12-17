#!/usr/bin/env bash
# Run every VietCell test, then each QA suite on its own, logging under qa/results/.
# Usage: qa/run_all.sh            (from the repository root)
#        VIETCELL_LIVE_AI_KEY=... qa/run_all.sh --live   (also runs the live AI evaluation)
set -u
cd "$(dirname "$0")/.."
out=qa/results
mkdir -p "$out"

echo "== workspace (all crates, no fail-fast) =="
cargo test --workspace --no-fail-fast -- --test-threads=4 >"$out/workspace.log" 2>&1
grep -E "^test result" "$out/workspace.log" |
  awk '{p+=$4; f+=$6; i+=$8} END {printf "workspace: %d passed, %d failed, %d ignored\n", p, f, i}'

suites=(
  "vietcell-engine qa_differential"
  "vietcell-engine qa_roundtrip"
  "vietcell-engine qa_properties"
  "vietcell-engine qa_fuzz"
  "vietcell-engine qa_localization"
  "vietcell-engine qa_assist"
  "vietcell-assist qa_assist_http"
)
for entry in "${suites[@]}"; do
  set -- $entry
  echo "== $1 / $2 =="
  cargo test -p "$1" --test "$2" -- --test-threads=1 --nocapture >"$out/$2.log" 2>&1
  grep -E "^test result" "$out/$2.log" || echo "$2: did not run (see $out/$2.log)"
done

echo "== autocomplete unit tests =="
cargo test -p vietcell-ui --lib qa_ac >"$out/qa_ac.log" 2>&1
grep -E "^test result" "$out/qa_ac.log"

echo "== lunar calendar unit tests =="
cargo test -p vietcell-functions --lib lunar >"$out/lunar.log" 2>&1
grep -E "^test result" "$out/lunar.log"

if [ "${1:-}" = "--live" ]; then
  echo "== live AI evaluation (uses VIETCELL_LIVE_AI_KEY, sends requests to the provider) =="
  cargo test -p vietcell-assist --test qa_assist_http -- --ignored --nocapture >"$out/live_ai.log" 2>&1
  grep -E "^test result|LIVE" "$out/live_ai.log"
else
  echo "live AI evaluation: NOT RUN (pass --live with VIETCELL_LIVE_AI_KEY set)"
fi
