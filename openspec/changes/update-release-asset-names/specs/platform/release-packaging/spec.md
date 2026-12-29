## ADDED Requirements

### Requirement: Versioned releases publish one ZIP per default platform with a fixed name

A versioned GitHub Release MUST contain, for each default platform `windows-x64`,
`macos-arm64` and `linux-x64`, an archive named `vietcell-<version>-<platform>.zip` and its
checksum `vietcell-<version>-<platform>.zip.sha256`, plus one manifest
`vietcell-<version>-manifest.json`. `<version>` MUST be the release tag without its leading
`v`. Names MUST be lowercase. The release MUST NOT be published until every required asset
is uploaded and verified.

#### Scenario: Stable tag produces the three default archives

- **WHEN** tag `v1.2.0` is released
- **THEN** the release contains `vietcell-1.2.0-windows-x64.zip`,
  `vietcell-1.2.0-macos-arm64.zip` and `vietcell-1.2.0-linux-x64.zip`, each with a matching
  `.sha256` file, and `vietcell-1.2.0-manifest.json`

#### Scenario: Prerelease suffix stays in the version

- **WHEN** tag `v0.1.0-rc.1` is released
- **THEN** the Windows archive is named `vietcell-0.1.0-rc.1-windows-x64.zip`

#### Scenario: A missing platform blocks publication

- **WHEN** any one of the three platform archives is missing or fails verification
- **THEN** no manifest is written and the release is not published

### Requirement: Release archives are built from committed source and are runnable

Each release archive MUST be built with the Cargo `release` profile from a clean, committed
source revision; packaging MUST refuse a dirty working tree for the release profile. Each
archive MUST contain the desktop and CLI binaries for its platform (`.exe` on Windows), the
notices and README, and record its platform in `BUILD-INFO.json`. On Linux and macOS the
binaries MUST keep their executable permission inside the ZIP.

#### Scenario: Dirty tree is refused for a release package

- **WHEN** release packaging runs with uncommitted changes, even with `-AllowDirty`
- **THEN** packaging fails and no archive is produced

#### Scenario: Unix binaries stay executable

- **WHEN** the `linux-x64` or `macos-arm64` archive is verified
- **THEN** `vietcell` and `vietcell-cli` carry an executable mode, otherwise verification fails
