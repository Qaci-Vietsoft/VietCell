param(
    [string]$OutputDirectory = 'plan/releases',
    [ValidateSet('dev', 'release')][string]$BuildProfile = 'dev',
    [string]$Version = '',
    [switch]$AllowDirty
)
$ErrorActionPreference = 'Stop'
$repoRoot = [System.IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
$utf8 = New-Object System.Text.UTF8Encoding($false)
Push-Location -LiteralPath $repoRoot
try {
    if ($BuildProfile -eq 'release' -and $Version -notmatch '^v(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)(-[0-9A-Za-z-]+(\.[0-9A-Za-z-]+)*)?$') {
        throw 'Release packaging requires a version tag such as v0.1.0 or v0.1.0-rc.1.'
    }
    if ($BuildProfile -eq 'dev' -and $Version) { throw 'Versioned releases require -BuildProfile release.' }
    $revision = (git rev-parse HEAD).Trim()
    if ($LASTEXITCODE -ne 0) { throw 'Cannot identify the source revision.' }
    $dirty = [bool](git status --porcelain)
    if ($LASTEXITCODE -ne 0) { throw 'Cannot check the working tree.' }
    if ($dirty -and -not $AllowDirty) { throw 'Commit source changes first, or use -AllowDirty for a local test package.' }
    $shortRevision = $revision.Substring(0, 7)
    $outputRoot = if ([System.IO.Path]::IsPathRooted($OutputDirectory)) {
        [System.IO.Path]::GetFullPath($OutputDirectory)
    } else { [System.IO.Path]::GetFullPath((Join-Path $repoRoot $OutputDirectory)) }
    [System.IO.Directory]::CreateDirectory($outputRoot) | Out-Null
    $staging = Join-Path $outputRoot ('stage-' + [guid]::NewGuid().ToString('N'))
    $packageRoot = Join-Path $staging 'VietCell'
    [System.IO.Directory]::CreateDirectory($packageRoot) | Out-Null
    foreach ($binary in @('vietcell.exe', 'vietcell-cli.exe')) {
        $binaryProfile = if ($BuildProfile -eq 'release') { 'release' } else { 'debug' }
        $source = Join-Path $repoRoot ("target/$binaryProfile/" + $binary)
        if (-not (Test-Path -LiteralPath $source -PathType Leaf)) { throw "Build the Windows binaries first: $binary is missing." }
        Copy-Item -LiteralPath $source -Destination (Join-Path $packageRoot $binary)
    }
    foreach ($file in @('ATTRIBUTION.md', 'Cargo.lock', 'licences.toml')) {
        Copy-Item -LiteralPath (Join-Path $repoRoot $file) -Destination $packageRoot
    }
    Copy-Item -LiteralPath (Join-Path $repoRoot 'third_party') -Destination $packageRoot -Recurse
    $fontNotices = Join-Path $packageRoot 'third_party/be-vietnam-pro'
    [System.IO.Directory]::CreateDirectory($fontNotices) | Out-Null
    Copy-Item -LiteralPath (Join-Path $repoRoot 'assets/fonts/OFL.txt') -Destination $fontNotices
    $readme = if ($BuildProfile -eq 'release') { 'docs/windows-release.md' } else { 'docs/windows-preview.md' }
    Copy-Item -LiteralPath (Join-Path $repoRoot $readme) -Destination (Join-Path $packageRoot 'README.md')
    Copy-Item -LiteralPath (Join-Path $repoRoot 'docs/demo-progress.md') -Destination $packageRoot
    Copy-Item -LiteralPath (Join-Path $repoRoot 'examples/demo-formulas.vcs') -Destination $packageRoot

    $start = New-Object System.Diagnostics.ProcessStartInfo
    $start.FileName = Join-Path $packageRoot 'vietcell-cli.exe'
    $start.Arguments = 'script --json'
    $start.WorkingDirectory = $packageRoot
    $start.UseShellExecute = $false
    $start.CreateNoWindow = $true
    $start.RedirectStandardInput = $true
    $start.RedirectStandardOutput = $true
    $start.RedirectStandardError = $true
    $start.StandardOutputEncoding = $utf8
    $start.StandardErrorEncoding = $utf8
    $demo = New-Object System.Diagnostics.Process
    $demo.StartInfo = $start
    try {
        if (-not $demo.Start()) { throw 'The CLI demo did not start.' }
        $stdout = $demo.StandardOutput.ReadToEndAsync()
        $stderr = $demo.StandardError.ReadToEndAsync()
        $scenario = $utf8.GetBytes([System.IO.File]::ReadAllText((Join-Path $repoRoot 'examples/demo-formulas.vcs'), $utf8))
        $demo.StandardInput.BaseStream.Write($scenario, 0, $scenario.Length)
        $demo.StandardInput.BaseStream.Flush()
        $demo.StandardInput.Close()
        if (-not $demo.WaitForExit(60000)) {
            $demo.Kill()
            throw 'The CLI demo exceeded 60 seconds.'
        }
        if ($demo.ExitCode -ne 0) { throw ('The CLI demo failed: ' + $stdout.Result + $stderr.Result) }
    } finally { $demo.Dispose() }
    $sample = Join-Path $packageRoot 'Demo.xlsx'
    if (-not (Test-Path -LiteralPath $sample -PathType Leaf)) { throw 'The demo workbook was not created.' }
    $buildInfo = [ordered]@{
        channel = $(if ($BuildProfile -eq 'release') { 'windows-release' } else { 'windows-preview' })
        commit = $revision
        dirty_worktree = $dirty
        build_profile = $(if ($BuildProfile -eq 'release') { 'release' } else { 'dev (workspace opt-level 1; dependencies opt-level 2)' })
        mvp_complete = $false
        demo_cli_scenario_passed = $true
        binaries = @{}
    }
    if ($BuildProfile -eq 'release') { $buildInfo.version = $Version }
    foreach ($binary in @('vietcell.exe', 'vietcell-cli.exe')) {
        $buildInfo.binaries[$binary] = (Get-FileHash -LiteralPath (Join-Path $packageRoot $binary) -Algorithm SHA256).Hash.ToLowerInvariant()
    }
    [System.IO.File]::WriteAllText((Join-Path $packageRoot 'BUILD-INFO.json'), ($buildInfo | ConvertTo-Json -Depth 4), $utf8)
    $suffix = if ($dirty) { '-worktree' } else { '' }
    $zipName = if ($BuildProfile -eq 'release') { "VietCell-$Version-Windows-x64$suffix.zip" } else { "VietCell-Windows-Preview-$shortRevision$suffix.zip" }
    $zipPath = Join-Path $outputRoot $zipName
    Compress-Archive -LiteralPath $packageRoot -DestinationPath $zipPath -Force
    $checksum = (Get-FileHash -LiteralPath $zipPath -Algorithm SHA256).Hash.ToLowerInvariant()
    [System.IO.File]::WriteAllText(($zipPath + '.sha256'), ($checksum + '  ' + [System.IO.Path]::GetFileName($zipPath) + "`n"), $utf8)
    Write-Output $zipPath
    Write-Output ($zipPath + '.sha256')
} finally { Pop-Location }
