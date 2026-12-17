# Run every VietCell test, then each QA suite on its own, logging under qa\results\.
# Usage (from the repository root):  powershell -File qa\run_all.ps1 [-Live]
param([switch]$Live)
$ErrorActionPreference = 'Continue'
Set-Location (Join-Path $PSScriptRoot '..')
$out = 'qa\results'
New-Item -ItemType Directory -Force $out | Out-Null

function Show-Summary($log) {
    $p = 0; $f = 0; $i = 0
    Get-Content $log | Where-Object { $_ -match '^test result' } | ForEach-Object {
        $w = $_ -split '\s+'
        $p += [int]$w[3]; $f += [int]$w[5]; $i += [int]$w[7]
    }
    "{0}: {1} passed, {2} failed, {3} ignored" -f (Split-Path $log -Leaf), $p, $f, $i
}

cargo test --workspace --no-fail-fast -- --test-threads=4 *> "$out\workspace.log"
Show-Summary "$out\workspace.log"

$suites = @(
    @('vietcell-engine', 'qa_differential'),
    @('vietcell-engine', 'qa_roundtrip'),
    @('vietcell-engine', 'qa_properties'),
    @('vietcell-engine', 'qa_fuzz'),
    @('vietcell-engine', 'qa_localization'),
    @('vietcell-engine', 'qa_assist'),
    @('vietcell-assist', 'qa_assist_http')
)
foreach ($s in $suites) {
    cargo test -p $s[0] --test $s[1] -- --test-threads=1 --nocapture *> "$out\$($s[1]).log"
    Show-Summary "$out\$($s[1]).log"
}
cargo test -p vietcell-ui --lib qa_ac *> "$out\qa_ac.log"
Show-Summary "$out\qa_ac.log"
cargo test -p vietcell-functions --lib lunar *> "$out\lunar.log"
Show-Summary "$out\lunar.log"

if ($Live) {
    if (-not $env:VIETCELL_LIVE_AI_KEY) { 'VIETCELL_LIVE_AI_KEY is not set'; exit 1 }
    cargo test -p vietcell-assist --test qa_assist_http -- --ignored --nocapture *> "$out\live_ai.log"
    Show-Summary "$out\live_ai.log"
} else {
    'live AI evaluation: NOT RUN (pass -Live with VIETCELL_LIVE_AI_KEY set)'
}
