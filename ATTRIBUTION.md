# Attribution

Provenance for every asset and third-party dependency in VietCell. `cargo xtask assets`
checks this file against the assets directory and `cargo metadata`, and against the
permitted licences in `licences.toml`. A row here does not make a licence permitted: the
licence must be satisfiable from that list as well.

> **Keep this file current in the same change that adds the asset or dependency.** The check
> fails on an unrecorded entry, on a row for something that no longer exists, and on a
> recorded licence that no longer matches what the crate declares.

## Dependencies

Direct dependencies -- something in the workspace asks for these by name, so each states why
it is here.

| Crate | Licence | Why it is here |
|---|---|---|
| `chrono` | MIT OR Apache-2.0 | calendar arithmetic for date serials; the specification requires a date library rather than hand-rolled month and leap-year tables |
| `serde` | MIT OR Apache-2.0 | derives the deserializers for those two policy files |
| `serde_json` | MIT OR Apache-2.0 | reads cargo metadata output, which is how the checks see the real dependency graph |
| `toml` | MIT OR Apache-2.0 | reads layers.toml and licences.toml, the two declared policies the checks enforce |

Transitive dependencies -- these arrive as a consequence of the above. They are listed so
their licences are accounted for, and the check fails if one appears or disappears without
this file changing.

| Crate | Licence | Why it is here |
|---|---|---|
| `autocfg` | Apache-2.0 OR MIT | |
| `equivalent` | Apache-2.0 OR MIT | |
| `hashbrown` | MIT OR Apache-2.0 | |
| `indexmap` | Apache-2.0 OR MIT | |
| `itoa` | MIT OR Apache-2.0 | |
| `memchr` | Unlicense OR MIT | |
| `num-traits` | MIT OR Apache-2.0 | |
| `proc-macro2` | MIT OR Apache-2.0 | |
| `quote` | MIT OR Apache-2.0 | |
| `serde_core` | MIT OR Apache-2.0 | |
| `serde_derive` | MIT OR Apache-2.0 | |
| `serde_spanned` | MIT OR Apache-2.0 | |
| `syn` | MIT OR Apache-2.0 | |
| `toml_datetime` | MIT OR Apache-2.0 | |
| `toml_parser` | MIT OR Apache-2.0 | |
| `toml_writer` | MIT OR Apache-2.0 | |
| `unicode-ident` | (MIT OR Apache-2.0) AND Unicode-3.0 | |
| `winnow` | MIT | |
| `zmij` | MIT | |

## Assets

No assets yet. Icons, table styles, themes and sample workbooks are to be drawn or defined
in code rather than shipped as files, so this table is expected to stay short; a file that
does land under `assets/` needs a row naming where it came from and under what terms.

| File | Origin | Licence |
|---|---|---|

## Design reference facts

`docs/reference/vietsoft-design.json` records factual token values, app tint and file hashes
from the PIC-supplied VietSoft design package (`dev@a28296b`, synced 2026-12-09) and launcher
references. `docs/vietsoft-integration.md` records the inspected sources and evidence limits.
No upstream component code, binary, logo or font was copied into the application. The supplied
font has an OFL text; other asset redistribution terms must be recorded before those assets
are added. This reference review does not grant an asset licence or approve a release.
