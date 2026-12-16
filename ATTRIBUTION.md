# Attribution

Provenance for every asset and third-party dependency in VietCell. `cargo xtask assets`
checks this file against the assets directory and `cargo metadata`, and against the
permitted licences in `licences.toml`. A row here does not make a licence permitted: the
licence must be satisfiable from that list as well.

> **Keep this file current in the same change that adds the asset or dependency.** The check
> fails on an unrecorded entry, on a row for something that no longer exists, and on a
> recorded licence that no longer matches what the crate declares.

## Repository tooling

These tools run only in development/CI and are not bundled into the desktop application.
OpenSpec is pinned to 2.3.0 in `package.json`/`package-lock.json`; npm verifies the recorded
registry integrity and lifecycle scripts are disabled. It is MIT-licensed and comes from
[Fission-AI/OpenSpec](https://github.com/Fission-AI/OpenSpec). Its transitive npm package
identities and integrity records are in the lockfile, separate from the Cargo graph below.
Coverage uses the pinned [cargo-llvm-cov 0.9.1](https://github.com/taiki-e/cargo-llvm-cov),
installed with `cargo install --locked`; it is a measurement tool, not a shipping dependency.
The supplied organizational VietSoft knowledge base is preserved byte-for-byte under
`docs/quy-trinh/`, with source identities in `SOURCE.json`; it is project process documentation,
not part of the spreadsheet runtime or a claim of licensing external product assets.

## Dependencies

Scope is computed from the resolved graph, with shipping taking precedence over development.
Development includes repository tools and dev-dependencies. Build inputs are conservatively shipping.

Direct dependencies:

| Crate | Licence | Why it is here | Scope |
|---|---|---|---|
| `calamine` | MIT | bounded independent XLSX reader for values, formulas and basic cell styles | shipping |
| `chrono` | MIT OR Apache-2.0 | calendar arithmetic for date serials; the specification requires a date library rather than hand-rolled month and leap-year tables | shipping |
| `craft-cfb` | MIT OR Apache-2.0 | bounded compound-file directory inspection distinguishes XLS from encrypted packages by entries, not cell text | shipping |
| `craft-csv` | MIT OR Apache-2.0 | pinned quote-aware delimiter inference shared with GridCraft, bounded to 64K characters and 20 content records per candidate, and field quoting for the compatibility export API | shipping |
| `craft-ods` | MIT OR Apache-2.0 | bounded OpenDocument reader for typed values, repeated cells and formula caches | shipping |
| `craft-pdf` | MIT OR Apache-2.0 | Bounded classic PDF object writer shared with GridCraft, with no reader or filesystem features | shipping |
| `craft-print` | MIT OR Apache-2.0 | System printer discovery and PDF submission in desktop and CLI binaries; framework UI and PDFium download features disabled | shipping |
| `craft-xls` | MIT OR Apache-2.0 | pinned byte-oriented BIFF8 reader with record, cell and text budgets | shipping |
| `craft-xlsx` | MIT OR Apache-2.0 | pinned streaming XLSB reader shared with GridCraft; no application or filesystem dependency | shipping |
| `csv` | Unlicense/MIT | quoted delimited text reader and writer | shipping |
| `eframe` | MIT OR Apache-2.0 | egui's native shell: the window, the event loop and the accessibility bridge | shipping |
| `egui` | MIT OR Apache-2.0 | the interface toolkit; immediate-mode drawing suits a grid that virtualises a million rows, and change 17 records the comparison that chose it | shipping |
| `egui_kittest` | MIT OR Apache-2.0 | drives the interface headlessly in tests, so interface behaviour is checked without a person at the screen | development |
| `encoding_rs` | (Apache-2.0 OR MIT) AND BSD-3-Clause | UTF-8, UTF-16 and Windows-1258 decoding | shipping |
| `gridcraft-calc` | MIT OR Apache-2.0 | pinned MIT calculation and dynamic-array evaluator | shipping |
| `gridcraft-core` | MIT OR Apache-2.0 | typed calculation values for the backend adapter | shipping |
| `gridcraft-formula` | MIT OR Apache-2.0 | bounded parser, canonical printer and relative-reference adjustment | shipping |
| `gridcraft-functions` | MIT OR Apache-2.0 | worksheet function catalogue and implementations | shipping |
| `gridcraft-model` | MIT OR Apache-2.0 | isolated calculation workbook assembled from VietCell cells | shipping |
| `harfrust` | MIT | Shape embedded Vietnamese PDF glyph runs with exact advances and mark positioning | shipping |
| `hayro` | Apache-2.0 OR MIT | Independent PDF rasterizer used only in tests to validate embedded Vietnamese glyph output without host fonts | development |
| `image` | MIT OR Apache-2.0 | decodes PNG bytes for inserted pictures and image-based worksheet objects | shipping |
| `quick-xml` | MIT | streaming XML checks and escaped package rewriting | shipping |
| `rfd` | MIT | native open and save path dialogs with an injectable test seam | shipping |
| `rust_xlsxwriter` | MIT OR Apache-2.0 | deterministic XLSX writer for commercial spreadsheet interchange | shipping |
| `serde` | MIT OR Apache-2.0 | policy deserializers, style data and checked native recovery snapshot types | shipping |
| `serde_json` | MIT OR Apache-2.0 | cargo metadata checks and bounded native recovery snapshots | shipping |
| `sha2` | MIT OR Apache-2.0 | SHA-256 fixture integrity checks in IO dev tests; also resolved by pinned upstream shipping dependencies | shipping |
| `skrifa` | MIT OR Apache-2.0 | Read bundled font metrics and convert only used glyph outlines into PDF subsets | shipping |
| `toml` | MIT OR Apache-2.0 | reads layers.toml and licences.toml, the two declared policies the checks enforce | shipping |
| `ttf-parser` | MIT OR Apache-2.0 | reads glyph coverage out of the bundled interface font, so `cargo xtask glyphs` can prove every character the fixtures use actually renders | development |
| `unicode-normalization` | (MIT OR Apache-2.0) AND Unicode-3.0 | Normalize Windows-1258 Vietnamese combining sequences to NFC | shipping |
| `ureq` | MIT OR Apache-2.0 | `vietcell-assist`'s one permitted networking dependency, used to call the configured AI provider over HTTPS | shipping |
| `zip` | MIT | bounded package inspection and deterministic XML part rewriting | shipping |

Transitive dependencies:

| Crate | Licence | Why it is here | Scope |
|---|---|---|---|
| `accesskit` | MIT OR Apache-2.0 |  | shipping |
| `accesskit_atspi_common` | MIT OR Apache-2.0 |  | shipping |
| `accesskit_consumer` | MIT OR Apache-2.0 |  | shipping |
| `accesskit_ios` | MIT OR Apache-2.0 |  | shipping |
| `accesskit_macos` | MIT OR Apache-2.0 |  | shipping |
| `accesskit_unix` | MIT OR Apache-2.0 |  | shipping |
| `accesskit_windows` | MIT OR Apache-2.0 |  | shipping |
| `accesskit_winit` | Apache-2.0 |  | shipping |
| `adler2` | 0BSD OR MIT OR Apache-2.0 |  | shipping |
| `aes` | MIT OR Apache-2.0 |  | shipping |
| `ahash` | MIT OR Apache-2.0 |  | shipping |
| `aho-corasick` | Unlicense OR MIT |  | shipping |
| `allocator-api2` | MIT OR Apache-2.0 |  | shipping |
| `android-activity` | MIT OR Apache-2.0 |  | shipping |
| `android-properties` | MIT |  | shipping |
| `android_system_properties` | MIT OR Apache-2.0 |  | shipping |
| `anyhow` | MIT OR Apache-2.0 |  | development |
| `arboard` | MIT OR Apache-2.0 |  | shipping |
| `arrayvec` | MIT OR Apache-2.0 |  | shipping |
| `as-raw-xcb-connection` | MIT OR Apache-2.0 |  | shipping |
| `ash` | MIT OR Apache-2.0 |  | shipping |
| `async-broadcast` | MIT OR Apache-2.0 |  | shipping |
| `async-channel` | Apache-2.0 OR MIT |  | shipping |
| `async-executor` | Apache-2.0 OR MIT |  | shipping |
| `async-io` | Apache-2.0 OR MIT |  | shipping |
| `async-lock` | Apache-2.0 OR MIT |  | shipping |
| `async-process` | Apache-2.0 OR MIT |  | shipping |
| `async-recursion` | MIT OR Apache-2.0 |  | shipping |
| `async-signal` | Apache-2.0 OR MIT |  | shipping |
| `async-task` | Apache-2.0 OR MIT |  | shipping |
| `async-trait` | MIT OR Apache-2.0 |  | shipping |
| `atoi_simd` | MIT OR Apache-2.0 |  | shipping |
| `atomic-waker` | Apache-2.0 OR MIT |  | shipping |
| `atspi` | Apache-2.0 OR MIT |  | shipping |
| `atspi-common` | Apache-2.0 OR MIT |  | shipping |
| `atspi-proxies` | Apache-2.0 OR MIT |  | shipping |
| `autocfg` | Apache-2.0 OR MIT |  | shipping |
| `aws-lc-rs` | ISC AND (Apache-2.0 OR ISC) |  | shipping |
| `aws-lc-sys` | ISC AND (Apache-2.0 OR ISC) AND Apache-2.0 AND MIT AND BSD-3-Clause AND (Apache-2.0 OR ISC OR MIT) AND (Apache-2.0 OR ISC OR MIT-0) |  | shipping |
| `base64` | MIT OR Apache-2.0 |  | shipping |
| `base64ct` | Apache-2.0 OR MIT |  | shipping |
| `bit-set` | Apache-2.0 OR MIT |  | shipping |
| `bit-vec` | Apache-2.0 OR MIT |  | shipping |
| `bitflags` | MIT/Apache-2.0 |  | shipping |
| `block-buffer` | MIT OR Apache-2.0 |  | shipping |
| `block2` | MIT |  | shipping |
| `blocking` | Apache-2.0 OR MIT |  | shipping |
| `bumpalo` | MIT OR Apache-2.0 |  | shipping |
| `bytemuck` | Zlib OR Apache-2.0 OR MIT |  | shipping |
| `bytemuck_derive` | Zlib OR Apache-2.0 OR MIT |  | shipping |
| `byteorder` | Unlicense OR MIT |  | shipping |
| `byteorder-lite` | Unlicense OR MIT |  | shipping |
| `bytes` | MIT |  | shipping |
| `calendrical_calculations` | Apache-2.0 |  | shipping |
| `calloop` | MIT |  | shipping |
| `calloop-wayland-source` | MIT |  | shipping |
| `cc` | MIT OR Apache-2.0 |  | shipping |
| `cfb` | MIT |  | shipping |
| `cfg-if` | MIT OR Apache-2.0 |  | shipping |
| `cfg_aliases` | MIT |  | shipping |
| `cgl` | MIT / Apache-2.0 |  | shipping |
| `chacha20` | MIT OR Apache-2.0 |  | shipping |
| `cipher` | MIT OR Apache-2.0 |  | shipping |
| `clipboard-win` | BSL-1.0 |  | shipping |
| `cmake` | MIT OR Apache-2.0 |  | shipping |
| `cmov` | Apache-2.0 OR MIT |  | shipping |
| `cmpv2` | Apache-2.0 OR MIT |  | shipping |
| `cms` | Apache-2.0 OR MIT |  | shipping |
| `cobs` | MIT OR Apache-2.0 |  | shipping |
| `codepage` | Apache-2.0 OR MIT |  | shipping |
| `codespan-reporting` | Apache-2.0 |  | shipping |
| `color` | Apache-2.0 OR MIT |  | shipping |
| `colored` | MPL-2.0 |  | development |
| `combine` | MIT |  | shipping |
| `concurrent-queue` | Apache-2.0 OR MIT |  | shipping |
| `const-oid` | Apache-2.0 OR MIT |  | shipping |
| `constant_time_eq` | CC0-1.0 OR MIT-0 OR Apache-2.0 |  | shipping |
| `core-foundation` | MIT OR Apache-2.0 |  | shipping |
| `core-foundation-sys` | MIT OR Apache-2.0 |  | shipping |
| `core-graphics` | MIT OR Apache-2.0 |  | shipping |
| `core-graphics-types` | MIT OR Apache-2.0 |  | shipping |
| `core_maths` | MIT |  | shipping |
| `cpubits` | MIT OR Apache-2.0 |  | shipping |
| `cpufeatures` | MIT OR Apache-2.0 |  | shipping |
| `craft-drawingml` | MIT OR Apache-2.0 |  | shipping |
| `craft-host` | MIT OR Apache-2.0 |  | shipping |
| `craft-i18n` | MIT OR Apache-2.0 |  | shipping |
| `craft-odf` | MIT OR Apache-2.0 |  | shipping |
| `craft-opc` | MIT OR Apache-2.0 |  | shipping |
| `craft-sheet` | MIT OR Apache-2.0 |  | shipping |
| `craft-winprint-gdi` | MIT OR Apache-2.0 |  | shipping |
| `craft-xml` | MIT OR Apache-2.0 |  | shipping |
| `craft-zip` | MIT OR Apache-2.0 |  | shipping |
| `crc32fast` | MIT OR Apache-2.0 |  | shipping |
| `crmf` | Apache-2.0 OR MIT |  | shipping |
| `crossbeam-deque` | MIT OR Apache-2.0 |  | development |
| `crossbeam-epoch` | MIT OR Apache-2.0 |  | development |
| `crossbeam-utils` | MIT OR Apache-2.0 |  | shipping |
| `crunchy` | MIT |  | shipping |
| `crypto-common` | MIT OR Apache-2.0 |  | shipping |
| `csv-core` | Unlicense/MIT |  | shipping |
| `ctutils` | Apache-2.0 OR MIT |  | shipping |
| `cursor-icon` | MIT OR Apache-2.0 OR Zlib |  | shipping |
| `debug_unsafe` | MIT OR Apache-2.0 |  | shipping |
| `der` | Apache-2.0 OR MIT |  | shipping |
| `der_derive` | Apache-2.0 OR MIT |  | shipping |
| `dify` | MIT |  | development |
| `digest` | MIT OR Apache-2.0 |  | shipping |
| `dispatch` | MIT |  | shipping |
| `dispatch2` | Zlib OR Apache-2.0 OR MIT |  | shipping |
| `displaydoc` | MIT OR Apache-2.0 |  | shipping |
| `dlib` | MIT |  | shipping |
| `document-features` | MIT OR Apache-2.0 |  | shipping |
| `downcast-rs` | MIT/Apache-2.0 |  | shipping |
| `dpi` | Apache-2.0 AND MIT |  | shipping |
| `dunce` | CC0-1.0 OR MIT-0 OR Apache-2.0 |  | shipping |
| `ecolor` | MIT OR Apache-2.0 |  | shipping |
| `egui-wgpu` | MIT OR Apache-2.0 |  | shipping |
| `egui-winit` | MIT OR Apache-2.0 |  | shipping |
| `egui_glow` | MIT OR Apache-2.0 |  | shipping |
| `either` | MIT OR Apache-2.0 |  | shipping |
| `emath` | MIT OR Apache-2.0 |  | shipping |
| `endi` | MIT |  | shipping |
| `enumflags2` | MIT OR Apache-2.0 |  | shipping |
| `enumflags2_derive` | MIT OR Apache-2.0 |  | shipping |
| `epaint` | MIT OR Apache-2.0 |  | shipping |
| `equivalent` | Apache-2.0 OR MIT |  | shipping |
| `errno` | MIT OR Apache-2.0 |  | shipping |
| `error-code` | BSL-1.0 |  | shipping |
| `euclid` | MIT OR Apache-2.0 |  | shipping |
| `event-listener` | Apache-2.0 OR MIT |  | shipping |
| `event-listener-strategy` | Apache-2.0 OR MIT |  | shipping |
| `fancy-regex` | MIT |  | shipping |
| `fast-float2` | MIT OR Apache-2.0 |  | shipping |
| `fastrand` | Apache-2.0 OR MIT |  | shipping |
| `fax` | MIT |  | shipping |
| `fdeflate` | MIT OR Apache-2.0 |  | shipping |
| `fearless_simd` | Apache-2.0 OR MIT |  | shipping |
| `filetime` | MIT/Apache-2.0 |  | shipping |
| `find-msvc-tools` | MIT OR Apache-2.0 |  | shipping |
| `fixed_decimal` | Unicode-3.0 |  | shipping |
| `fixedbitset` | MIT OR Apache-2.0 |  | shipping |
| `flagset` | Apache-2.0 |  | shipping |
| `flate2` | MIT OR Apache-2.0 |  | shipping |
| `fmt-derive` | MIT OR Apache-2.0 |  | shipping |
| `fmt-derive-proc` | MIT OR Apache-2.0 |  | shipping |
| `fnv` | Apache-2.0 / MIT |  | shipping |
| `foldhash` | Zlib |  | shipping |
| `font-types` | MIT OR Apache-2.0 |  | shipping |
| `foreign-types` | MIT/Apache-2.0 |  | shipping |
| `foreign-types-macros` | MIT/Apache-2.0 |  | shipping |
| `foreign-types-shared` | MIT/Apache-2.0 |  | shipping |
| `form_urlencoded` | MIT OR Apache-2.0 |  | shipping |
| `futures-channel` | MIT OR Apache-2.0 |  | shipping |
| `futures-core` | MIT OR Apache-2.0 |  | shipping |
| `futures-io` | MIT OR Apache-2.0 |  | shipping |
| `futures-lite` | Apache-2.0 OR MIT |  | shipping |
| `futures-macro` | MIT OR Apache-2.0 |  | shipping |
| `futures-sink` | MIT OR Apache-2.0 |  | shipping |
| `futures-task` | MIT OR Apache-2.0 |  | shipping |
| `futures-util` | MIT OR Apache-2.0 |  | shipping |
| `generic-array` | MIT |  | shipping |
| `gethostname` | Apache-2.0 |  | shipping |
| `getopts` | MIT OR Apache-2.0 |  | development |
| `getrandom` | MIT OR Apache-2.0 |  | shipping |
| `gl_generator` | Apache-2.0 |  | shipping |
| `glifo` | Apache-2.0 OR MIT |  | shipping |
| `glow` | MIT OR Apache-2.0 OR Zlib |  | shipping |
| `glutin` | Apache-2.0 |  | shipping |
| `glutin-winit` | MIT |  | shipping |
| `glutin_egl_sys` | Apache-2.0 |  | shipping |
| `glutin_glx_sys` | Apache-2.0 |  | shipping |
| `glutin_wgl_sys` | Apache-2.0 |  | shipping |
| `gpu-allocator` | MIT OR Apache-2.0 |  | shipping |
| `gridcraft-math` | MIT OR Apache-2.0 |  | shipping |
| `gridcraft-numfmt` | MIT OR Apache-2.0 |  | shipping |
| `guillotiere` | MIT/Apache-2.0 |  | shipping |
| `h2` | MIT |  | shipping |
| `half` | MIT OR Apache-2.0 |  | shipping |
| `hashbrown` | MIT OR Apache-2.0 |  | shipping |
| `hayro-ccitt` | Apache-2.0 OR MIT |  | development |
| `hayro-cmap` | Apache-2.0 OR MIT |  | development |
| `hayro-interpret` | Apache-2.0 OR MIT |  | development |
| `hayro-jbig2` | Apache-2.0 OR MIT |  | development |
| `hayro-jpeg2000` | Apache-2.0 OR MIT |  | development |
| `hayro-postscript` | Apache-2.0 OR MIT |  | development |
| `hayro-syntax` | Apache-2.0 OR MIT |  | development |
| `heck` | MIT OR Apache-2.0 |  | shipping |
| `hermit-abi` | MIT OR Apache-2.0 |  | shipping |
| `hex` | MIT OR Apache-2.0 |  | shipping |
| `hmac` | MIT OR Apache-2.0 |  | shipping |
| `http` | MIT OR Apache-2.0 |  | shipping |
| `http-body` | MIT |  | shipping |
| `http-body-util` | MIT |  | shipping |
| `httparse` | MIT OR Apache-2.0 |  | shipping |
| `hybrid-array` | MIT OR Apache-2.0 |  | shipping |
| `hyper` | MIT |  | shipping |
| `hyper-rustls` | Apache-2.0 OR ISC OR MIT |  | shipping |
| `hyper-util` | MIT |  | shipping |
| `iana-time-zone` | MIT OR Apache-2.0 |  | shipping |
| `iana-time-zone-haiku` | MIT OR Apache-2.0 |  | shipping |
| `icu_calendar` | Unicode-3.0 |  | shipping |
| `icu_collections` | Unicode-3.0 |  | shipping |
| `icu_datetime` | Unicode-3.0 |  | shipping |
| `icu_decimal` | Unicode-3.0 |  | shipping |
| `icu_locale_core` | Unicode-3.0 |  | shipping |
| `icu_locale_fallback` | Unicode-3.0 |  | shipping |
| `icu_locale_fallback_data` | Unicode-3.0 |  | shipping |
| `icu_normalizer` | Unicode-3.0 |  | shipping |
| `icu_normalizer_data` | Unicode-3.0 |  | shipping |
| `icu_pattern` | Unicode-3.0 |  | shipping |
| `icu_plurals` | Unicode-3.0 |  | shipping |
| `icu_properties` | Unicode-3.0 |  | shipping |
| `icu_properties_data` | Unicode-3.0 |  | shipping |
| `icu_provider` | Unicode-3.0 |  | shipping |
| `icu_provider_adapters` | Unicode-3.0 |  | shipping |
| `icu_provider_blob` | Unicode-3.0 |  | shipping |
| `icu_time` | Unicode-3.0 |  | shipping |
| `idna` | MIT OR Apache-2.0 |  | shipping |
| `idna_adapter` | Apache-2.0 OR MIT |  | shipping |
| `indexmap` | Apache-2.0 OR MIT |  | shipping |
| `inout` | MIT OR Apache-2.0 |  | shipping |
| `ipnet` | MIT OR Apache-2.0 |  | shipping |
| `is-docker` | MIT |  | development |
| `is-wsl` | MIT |  | development |
| `itertools` | MIT OR Apache-2.0 |  | shipping |
| `itoa` | MIT OR Apache-2.0 |  | shipping |
| `jni` | MIT OR Apache-2.0 |  | shipping |
| `jni-macros` | MIT OR Apache-2.0 |  | shipping |
| `jni-sys` | MIT OR Apache-2.0 |  | shipping |
| `jni-sys-macros` | MIT OR Apache-2.0 |  | shipping |
| `jobserver` | MIT OR Apache-2.0 |  | shipping |
| `js-sys` | MIT OR Apache-2.0 |  | shipping |
| `khronos-egl` | MIT/Apache-2.0 |  | shipping |
| `khronos_api` | Apache-2.0 |  | shipping |
| `kittest` | MIT OR Apache-2.0 |  | development |
| `kurbo` | Apache-2.0 OR MIT |  | shipping |
| `lazy_static` | MIT OR Apache-2.0 |  | development |
| `libc` | MIT OR Apache-2.0 |  | shipping |
| `libloading` | ISC |  | shipping |
| `libm` | MIT |  | shipping |
| `libredox` | MIT |  | shipping |
| `linebender_resource_handle` | Apache-2.0 OR MIT |  | shipping |
| `linux-raw-sys` | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |  | shipping |
| `litemap` | Unicode-3.0 |  | shipping |
| `litrs` | MIT OR Apache-2.0 |  | shipping |
| `lock_api` | MIT OR Apache-2.0 |  | shipping |
| `log` | MIT OR Apache-2.0 |  | shipping |
| `lru-slab` | MIT OR Apache-2.0 OR Zlib |  | shipping |
| `md-5` | MIT OR Apache-2.0 |  | shipping |
| `memchr` | Unlicense OR MIT |  | shipping |
| `memmap2` | MIT OR Apache-2.0 |  | shipping |
| `memoffset` | MIT |  | shipping |
| `mime` | MIT OR Apache-2.0 |  | shipping |
| `miniz_oxide` | MIT OR Zlib OR Apache-2.0 |  | shipping |
| `mio` | MIT |  | shipping |
| `moxcms` | BSD-3-Clause OR Apache-2.0 |  | shipping |
| `naga` | MIT OR Apache-2.0 |  | shipping |
| `naga-types` | MIT OR Apache-2.0 |  | shipping |
| `ndk` | MIT OR Apache-2.0 |  | shipping |
| `ndk-context` | MIT OR Apache-2.0 |  | shipping |
| `ndk-sys` | MIT OR Apache-2.0 |  | shipping |
| `nix` | MIT |  | shipping |
| `nohash-hasher` | Apache-2.0 OR MIT |  | shipping |
| `nom` | MIT |  | shipping |
| `num-traits` | MIT OR Apache-2.0 |  | shipping |
| `num_enum` | BSD-3-Clause OR MIT OR Apache-2.0 |  | shipping |
| `num_enum_derive` | BSD-3-Clause OR MIT OR Apache-2.0 |  | shipping |
| `objc-sys` | MIT |  | shipping |
| `objc2` | MIT |  | shipping |
| `objc2-app-kit@0.2.2` | MIT |  | shipping |
| `objc2-app-kit@0.3.2` | Zlib OR Apache-2.0 OR MIT |  | shipping |
| `objc2-cloud-kit` | MIT |  | shipping |
| `objc2-contacts` | MIT |  | shipping |
| `objc2-core-data` | MIT |  | shipping |
| `objc2-core-foundation` | Zlib OR Apache-2.0 OR MIT |  | shipping |
| `objc2-core-graphics` | Zlib OR Apache-2.0 OR MIT |  | shipping |
| `objc2-core-image` | MIT |  | shipping |
| `objc2-core-location` | MIT |  | shipping |
| `objc2-encode` | MIT |  | shipping |
| `objc2-foundation` | MIT |  | shipping |
| `objc2-io-surface` | Zlib OR Apache-2.0 OR MIT |  | shipping |
| `objc2-link-presentation` | MIT |  | shipping |
| `objc2-metal@0.2.2` | MIT |  | shipping |
| `objc2-metal@0.3.2` | Zlib OR Apache-2.0 OR MIT |  | shipping |
| `objc2-quartz-core@0.2.2` | MIT |  | shipping |
| `objc2-quartz-core@0.3.2` | Zlib OR Apache-2.0 OR MIT |  | shipping |
| `objc2-symbols` | MIT |  | shipping |
| `objc2-ui-kit@0.2.2` | MIT |  | shipping |
| `objc2-ui-kit@0.3.2` | Zlib OR Apache-2.0 OR MIT |  | shipping |
| `objc2-uniform-type-identifiers@0.2.2` | MIT |  | shipping |
| `objc2-uniform-type-identifiers@0.3.2` | Zlib OR Apache-2.0 OR MIT |  | shipping |
| `objc2-user-notifications` | MIT |  | shipping |
| `once_cell` | MIT OR Apache-2.0 |  | shipping |
| `open` | MIT |  | development |
| `openssl-probe` | MIT OR Apache-2.0 |  | shipping |
| `orbclient` | MIT |  | shipping |
| `ordered-float` | MIT |  | shipping |
| `ordered-stream` | MIT OR Apache-2.0 |  | shipping |
| `os_pipe` | MIT |  | shipping |
| `parking` | Apache-2.0 OR MIT |  | shipping |
| `parking_lot` | MIT OR Apache-2.0 |  | shipping |
| `parking_lot_core` | MIT OR Apache-2.0 |  | shipping |
| `pem` | MIT |  | shipping |
| `pem-rfc7468` | Apache-2.0 OR MIT |  | shipping |
| `peniko` | Apache-2.0 OR MIT |  | shipping |
| `percent-encoding` | MIT OR Apache-2.0 |  | shipping |
| `petgraph` | MIT OR Apache-2.0 |  | shipping |
| `phf` | MIT |  | shipping |
| `phf_generator` | MIT |  | shipping |
| `phf_macros` | MIT |  | shipping |
| `phf_shared` | MIT |  | shipping |
| `pic-scale` | BSD-3-Clause OR Apache-2.0 |  | development |
| `pin-project` | Apache-2.0 OR MIT |  | shipping |
| `pin-project-internal` | Apache-2.0 OR MIT |  | shipping |
| `pin-project-lite` | Apache-2.0 OR MIT |  | shipping |
| `piper` | MIT OR Apache-2.0 |  | shipping |
| `pkg-config` | MIT OR Apache-2.0 |  | shipping |
| `plain` | MIT/Apache-2.0 |  | shipping |
| `png` | MIT OR Apache-2.0 |  | shipping |
| `polling` | Apache-2.0 OR MIT |  | shipping |
| `pollster` | MIT OR Apache-2.0 |  | shipping |
| `polycool` | MIT OR Apache-2.0 |  | shipping |
| `portable-atomic` | Apache-2.0 OR MIT |  | shipping |
| `portable-atomic-util` | Apache-2.0 OR MIT |  | shipping |
| `postcard` | MIT OR Apache-2.0 |  | shipping |
| `potential_utf` | Unicode-3.0 |  | shipping |
| `presser` | MIT OR Apache-2.0 |  | shipping |
| `proc-macro-crate` | MIT OR Apache-2.0 |  | shipping |
| `proc-macro-error` | MIT OR Apache-2.0 |  | shipping |
| `proc-macro-error-attr` | MIT OR Apache-2.0 |  | shipping |
| `proc-macro2` | MIT OR Apache-2.0 |  | shipping |
| `profiling` | MIT OR Apache-2.0 |  | shipping |
| `pxfm` | BSD-3-Clause OR Apache-2.0 |  | shipping |
| `quick-error` | MIT/Apache-2.0 |  | shipping |
| `quinn` | MIT OR Apache-2.0 |  | shipping |
| `quinn-proto` | MIT OR Apache-2.0 |  | shipping |
| `quinn-udp` | MIT OR Apache-2.0 |  | shipping |
| `quote` | MIT OR Apache-2.0 |  | shipping |
| `r-efi` | MIT OR Apache-2.0 OR LGPL-2.1-or-later |  | shipping |
| `rand` | MIT OR Apache-2.0 |  | shipping |
| `rand_core` | MIT OR Apache-2.0 |  | shipping |
| `rand_pcg` | MIT OR Apache-2.0 |  | shipping |
| `range-alloc` | MIT OR Apache-2.0 |  | shipping |
| `ratex-font` | MIT |  | shipping |
| `ratex-layout` | MIT |  | shipping |
| `ratex-lexer` | MIT |  | shipping |
| `ratex-parser` | MIT |  | shipping |
| `ratex-types` | MIT |  | shipping |
| `raw-window-handle` | MIT OR Apache-2.0 OR Zlib |  | shipping |
| `raw-window-metal` | MIT OR Apache-2.0 |  | shipping |
| `rayon` | MIT OR Apache-2.0 |  | development |
| `rayon-core` | MIT OR Apache-2.0 |  | development |
| `read-fonts` | MIT OR Apache-2.0 |  | shipping |
| `redox_syscall` | MIT |  | shipping |
| `regex` | MIT OR Apache-2.0 |  | shipping |
| `regex-automata` | MIT OR Apache-2.0 |  | shipping |
| `regex-lite` | MIT OR Apache-2.0 |  | shipping |
| `regex-syntax` | MIT OR Apache-2.0 |  | shipping |
| `renderdoc-sys` | MIT OR Apache-2.0 |  | shipping |
| `reqwest` | MIT OR Apache-2.0 |  | shipping |
| `ring` | Apache-2.0 AND ISC |  | shipping |
| `roxmltree` | MIT OR Apache-2.0 |  | shipping |
| `rustc-hash` | Apache-2.0/MIT |  | shipping |
| `rustc_version` | MIT OR Apache-2.0 |  | shipping |
| `rustix` | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |  | shipping |
| `rustls` | Apache-2.0 OR ISC OR MIT |  | shipping |
| `rustls-native-certs` | Apache-2.0 OR ISC OR MIT |  | shipping |
| `rustls-pki-types` | MIT OR Apache-2.0 |  | shipping |
| `rustls-platform-verifier` | MIT OR Apache-2.0 |  | shipping |
| `rustls-platform-verifier-android` | MIT OR Apache-2.0 |  | shipping |
| `rustls-webpki` | ISC |  | shipping |
| `rustversion` | MIT OR Apache-2.0 |  | shipping |
| `ryu` | Apache-2.0 OR BSL-1.0 |  | shipping |
| `ryu-js` | Apache-2.0 OR BSL-1.0 |  | shipping |
| `same-file` | Unlicense/MIT |  | shipping |
| `schannel` | MIT |  | shipping |
| `scoped-tls` | MIT/Apache-2.0 |  | shipping |
| `scopeguard` | MIT OR Apache-2.0 |  | shipping |
| `security-framework` | MIT OR Apache-2.0 |  | shipping |
| `security-framework-sys` | MIT OR Apache-2.0 |  | shipping |
| `self_cell` | Apache-2.0 OR GPL-2.0-only |  | shipping |
| `semver` | MIT OR Apache-2.0 |  | shipping |
| `send_wrapper` | MIT/Apache-2.0 |  | shipping |
| `serde_core` | MIT OR Apache-2.0 |  | shipping |
| `serde_derive` | MIT OR Apache-2.0 |  | shipping |
| `serde_json_canonicalizer` | MIT |  | shipping |
| `serde_repr` | MIT OR Apache-2.0 |  | shipping |
| `serde_spanned` | MIT OR Apache-2.0 |  | shipping |
| `serde_urlencoded` | MIT/Apache-2.0 |  | shipping |
| `sha1` | MIT OR Apache-2.0 |  | shipping |
| `shlex` | MIT OR Apache-2.0 |  | shipping |
| `signal-hook-registry` | MIT OR Apache-2.0 |  | shipping |
| `signature` | Apache-2.0 OR MIT |  | shipping |
| `sigstore-bundle` | Apache-2.0 |  | shipping |
| `sigstore-crypto` | Apache-2.0 |  | shipping |
| `sigstore-merkle` | Apache-2.0 |  | shipping |
| `sigstore-rekor` | Apache-2.0 |  | shipping |
| `sigstore-trust-root` | Apache-2.0 |  | shipping |
| `sigstore-tsa` | Apache-2.0 |  | shipping |
| `sigstore-types` | Apache-2.0 |  | shipping |
| `sigstore-verify` | Apache-2.0 |  | shipping |
| `simd-adler32` | MIT |  | shipping |
| `simd_cesu8` | Apache-2.0 OR MIT |  | shipping |
| `simdutf8` | MIT OR Apache-2.0 |  | shipping |
| `siphasher` | MIT OR Apache-2.0 |  | shipping |
| `slab` | MIT |  | shipping |
| `slotmap` | Zlib |  | shipping |
| `smallvec` | MIT OR Apache-2.0 |  | shipping |
| `smithay-client-toolkit` | MIT |  | shipping |
| `smithay-clipboard` | MIT |  | shipping |
| `smol_str` | MIT OR Apache-2.0 |  | shipping |
| `socket2` | MIT OR Apache-2.0 |  | shipping |
| `spirv` | Apache-2.0 |  | shipping |
| `spki` | Apache-2.0 OR MIT |  | shipping |
| `stable_deref_trait` | MIT OR Apache-2.0 |  | shipping |
| `static_assertions` | MIT OR Apache-2.0 |  | shipping |
| `strum` | MIT |  | shipping |
| `strum_macros` | MIT |  | shipping |
| `subtle` | BSD-3-Clause |  | shipping |
| `syn` | MIT OR Apache-2.0 |  | shipping |
| `sync_wrapper` | Apache-2.0 |  | shipping |
| `synstructure` | MIT |  | shipping |
| `sys-locale` | MIT OR Apache-2.0 |  | shipping |
| `system-configuration` | MIT OR Apache-2.0 |  | shipping |
| `system-configuration-sys` | MIT OR Apache-2.0 |  | shipping |
| `tar` | MIT OR Apache-2.0 |  | shipping |
| `tempfile` | MIT OR Apache-2.0 |  | shipping |
| `termcolor` | Unlicense OR MIT |  | shipping |
| `thiserror` | MIT OR Apache-2.0 |  | shipping |
| `thiserror-impl` | MIT OR Apache-2.0 |  | shipping |
| `tiff` | MIT |  | shipping |
| `tinystr` | Unicode-3.0 |  | shipping |
| `tinyvec` | Zlib OR Apache-2.0 OR MIT |  | shipping |
| `tls_codec` | Apache-2.0 OR MIT |  | shipping |
| `tls_codec_derive` | Apache-2.0 OR MIT |  | shipping |
| `tokio` | MIT |  | shipping |
| `tokio-rustls` | MIT OR Apache-2.0 |  | shipping |
| `tokio-util` | MIT |  | shipping |
| `toml_datetime` | MIT OR Apache-2.0 |  | shipping |
| `toml_edit` | MIT OR Apache-2.0 |  | shipping |
| `toml_parser` | MIT OR Apache-2.0 |  | shipping |
| `toml_writer` | MIT OR Apache-2.0 |  | shipping |
| `tower` | MIT |  | shipping |
| `tower-http` | MIT |  | shipping |
| `tower-layer` | MIT |  | shipping |
| `tower-service` | MIT |  | shipping |
| `tracing` | MIT |  | shipping |
| `tracing-attributes` | MIT |  | shipping |
| `tracing-core` | MIT |  | shipping |
| `tree_magic_mini` | MIT |  | shipping |
| `try-lock` | MIT |  | shipping |
| `type-map` | MIT/Apache-2.0 |  | shipping |
| `typed-path` | MIT OR Apache-2.0 |  | shipping |
| `typenum` | MIT OR Apache-2.0 |  | shipping |
| `uds_windows` | MIT |  | shipping |
| `unicode-bidi` | MIT OR Apache-2.0 |  | shipping |
| `unicode-general-category` | Apache-2.0 |  | shipping |
| `unicode-ident` | (MIT OR Apache-2.0) AND Unicode-3.0 |  | shipping |
| `unicode-properties` | (MIT OR Apache-2.0) AND Unicode-3.0 |  | shipping |
| `unicode-segmentation` | MIT OR Apache-2.0 |  | shipping |
| `unicode-width` | MIT OR Apache-2.0 |  | shipping |
| `untrusted` | ISC |  | shipping |
| `url` | MIT OR Apache-2.0 |  | shipping |
| `utf16_iter` | Apache-2.0 OR MIT |  | shipping |
| `utf8_iter` | Apache-2.0 OR MIT |  | shipping |
| `utf_types` | Apache-2.0 OR MIT |  | shipping |
| `uuid` | Apache-2.0 OR MIT |  | shipping |
| `vello_common` | Apache-2.0 OR MIT |  | shipping |
| `vello_cpu` | Apache-2.0 OR MIT |  | shipping |
| `version_check` | MIT/Apache-2.0 |  | shipping |
| `walkdir` | Unlicense/MIT |  | shipping |
| `want` | MIT |  | shipping |
| `wasi` | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |  | shipping |
| `wasip2` | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |  | shipping |
| `wasm-bindgen` | MIT OR Apache-2.0 |  | shipping |
| `wasm-bindgen-futures` | MIT OR Apache-2.0 |  | shipping |
| `wasm-bindgen-macro` | MIT OR Apache-2.0 |  | shipping |
| `wasm-bindgen-macro-support` | MIT OR Apache-2.0 |  | shipping |
| `wasm-bindgen-shared` | MIT OR Apache-2.0 |  | shipping |
| `wayland-backend` | MIT |  | shipping |
| `wayland-client` | MIT |  | shipping |
| `wayland-csd-frame` | MIT |  | shipping |
| `wayland-cursor` | MIT |  | shipping |
| `wayland-protocols` | MIT |  | shipping |
| `wayland-protocols-experimental` | MIT |  | shipping |
| `wayland-protocols-misc` | MIT |  | shipping |
| `wayland-protocols-plasma` | MIT |  | shipping |
| `wayland-protocols-wlr` | MIT |  | shipping |
| `wayland-scanner` | MIT |  | shipping |
| `wayland-sys` | MIT |  | shipping |
| `web-sys` | MIT OR Apache-2.0 |  | shipping |
| `web-time` | MIT OR Apache-2.0 |  | shipping |
| `webpki-root-certs` | CDLA-Permissive-2.0 |  | shipping |
| `webpki-roots` | CDLA-Permissive-2.0 |  | shipping |
| `weezl` | MIT OR Apache-2.0 |  | shipping |
| `wgpu` | MIT OR Apache-2.0 |  | shipping |
| `wgpu-core` | MIT OR Apache-2.0 |  | shipping |
| `wgpu-core-deps-apple` | MIT OR Apache-2.0 |  | shipping |
| `wgpu-core-deps-emscripten` | MIT OR Apache-2.0 |  | shipping |
| `wgpu-core-deps-wasm` | MIT OR Apache-2.0 |  | shipping |
| `wgpu-core-deps-windows-linux-android` | MIT OR Apache-2.0 |  | shipping |
| `wgpu-hal` | MIT OR Apache-2.0 |  | shipping |
| `wgpu-naga-bridge` | MIT OR Apache-2.0 |  | shipping |
| `wgpu-types` | MIT OR Apache-2.0 |  | shipping |
| `winapi-util` | Unlicense OR MIT |  | shipping |
| `windows` | MIT OR Apache-2.0 |  | shipping |
| `windows-collections` | MIT OR Apache-2.0 |  | shipping |
| `windows-core` | MIT OR Apache-2.0 |  | shipping |
| `windows-future` | MIT OR Apache-2.0 |  | shipping |
| `windows-implement` | MIT OR Apache-2.0 |  | shipping |
| `windows-interface` | MIT OR Apache-2.0 |  | shipping |
| `windows-link` | MIT OR Apache-2.0 |  | shipping |
| `windows-numerics` | MIT OR Apache-2.0 |  | shipping |
| `windows-registry` | MIT OR Apache-2.0 |  | shipping |
| `windows-result` | MIT OR Apache-2.0 |  | shipping |
| `windows-strings` | MIT OR Apache-2.0 |  | shipping |
| `windows-sys` | MIT OR Apache-2.0 |  | shipping |
| `windows-targets` | MIT OR Apache-2.0 |  | shipping |
| `windows-threading` | MIT OR Apache-2.0 |  | shipping |
| `windows_aarch64_gnullvm` | MIT OR Apache-2.0 |  | shipping |
| `windows_aarch64_msvc` | MIT OR Apache-2.0 |  | shipping |
| `windows_i686_gnu` | MIT OR Apache-2.0 |  | shipping |
| `windows_i686_gnullvm` | MIT OR Apache-2.0 |  | shipping |
| `windows_i686_msvc` | MIT OR Apache-2.0 |  | shipping |
| `windows_x86_64_gnu` | MIT OR Apache-2.0 |  | shipping |
| `windows_x86_64_gnullvm` | MIT OR Apache-2.0 |  | shipping |
| `windows_x86_64_msvc` | MIT OR Apache-2.0 |  | shipping |
| `winit` | Apache-2.0 |  | shipping |
| `winnow` | MIT |  | shipping |
| `winprint` | BSD-3-Clause |  | shipping |
| `winsafe` | MIT |  | shipping |
| `wit-bindgen` | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |  | shipping |
| `wl-clipboard-rs` | MIT OR Apache-2.0 |  | shipping |
| `write16` | Apache-2.0 OR MIT |  | shipping |
| `writeable` | Unicode-3.0 |  | shipping |
| `x11-dl` | MIT |  | shipping |
| `x11rb` | MIT OR Apache-2.0 |  | shipping |
| `x11rb-protocol` | MIT OR Apache-2.0 |  | shipping |
| `x509-cert` | Apache-2.0 OR MIT |  | shipping |
| `x509-tsp` | Apache-2.0 OR MIT |  | shipping |
| `xattr` | MIT OR Apache-2.0 |  | shipping |
| `xcursor` | MIT |  | shipping |
| `xkbcommon-dl` | MIT |  | shipping |
| `xkeysym` | MIT OR Apache-2.0 OR Zlib |  | shipping |
| `xml` | MIT |  | shipping |
| `xml-rs` | MIT |  | shipping |
| `yoke` | Unicode-3.0 |  | shipping |
| `yoke-derive` | Unicode-3.0 |  | shipping |
| `zbus` | MIT |  | shipping |
| `zbus-lockstep` | MIT |  | shipping |
| `zbus-lockstep-macros` | MIT |  | shipping |
| `zbus_macros` | MIT |  | shipping |
| `zbus_names` | MIT |  | shipping |
| `zbus_xml` | MIT |  | shipping |
| `zcheapstr` | MIT |  | shipping |
| `zerocopy` | BSD-2-Clause OR Apache-2.0 OR MIT |  | shipping |
| `zerocopy-derive` | BSD-2-Clause OR Apache-2.0 OR MIT |  | shipping |
| `zerofrom` | Unicode-3.0 |  | shipping |
| `zerofrom-derive` | Unicode-3.0 |  | shipping |
| `zeroize` | Apache-2.0 OR MIT |  | shipping |
| `zeroize_derive` | Apache-2.0 OR MIT |  | shipping |
| `zerotrie` | Unicode-3.0 |  | shipping |
| `zerovec` | Unicode-3.0 |  | shipping |
| `zerovec-derive` | Unicode-3.0 |  | shipping |
| `zlib-rs` | Zlib |  | shipping |
| `zmij` | MIT |  | shipping |
| `zopfli` | Apache-2.0 |  | shipping |
| `zune-core` | MIT OR Apache-2.0 OR Zlib |  | shipping |
| `zune-jpeg` | MIT OR Apache-2.0 OR Zlib |  | shipping |
| `zvariant` | MIT |  | shipping |
| `zvariant_derive` | MIT |  | shipping |
| `zvariant_utils` | MIT |  | shipping |

## Assets

Interface fonts are unmodified Be Vietnam Pro from google/fonts commit
`beb9d301cb48781efa4443109be639bd0615ab8c`. Copyright 2021 The Be Vietnam Pro
Project Authors (https://github.com/bettergui/BeVietnamPro). The full OFL text is
redistributed alongside the font; it may not be sold by itself and derivative naming
must follow the reserved-name conditions, if any. No font was modified or renamed.

| File | Origin | Licence |
|---|---|---|
| `assets/fonts/BeVietnamPro-Regular.ttf` | https://github.com/google/fonts/blob/beb9d301cb48781efa4443109be639bd0615ab8c/ofl/bevietnampro/BeVietnamPro-Regular.ttf | OFL-1.1 |
| `assets/fonts/BeVietnamPro-SemiBold.ttf` | same pinned Google Fonts directory, unmodified Semibold | OFL-1.1 |
| `assets/fonts/OFL.txt` | same pinned Google Fonts directory, complete licence and copyright | OFL-1.1 |

## Design reference facts

`docs/reference/vietsoft-design.json` records factual token values, app tint and file hashes
from the PIC-supplied VietSoft design package (`dev@a28296b`, synced 2026-12-09) and launcher
references. `docs/vietsoft-integration.md` records the inspected sources and evidence limits.
No upstream component code, binary, logo or font was copied into the application. The supplied
font has an OFL text; other asset redistribution terms must be recorded before those assets
are added. This reference review does not grant an asset licence or approve a release.

## Toolkit reference

GridCraft (https://github.com/storytold/gridcraft, MIT OR Apache-2.0) informed the
choice of published egui-family crates in the initial integration. The later reuse below
was explicitly requested by the operator. The shipping ODS and calculation dependencies
are recorded below; GridCraft's application, brand assets and updater are not imported.

## Reused GridCraft source

Copyright (c) 2026 ArtCraft Team and the GridCraft contributors. Code is reused from
https://github.com/storytold/gridcraft/tree/0f2589bfef85b5a6abb4feef6ec3ce2831215e40
under the MIT option of its MIT OR Apache-2.0 licence. The complete MIT permission and
copyright notice is redistributed in `third_party/gridcraft/LICENSE-MIT`; original source
hashes and adaptations are recorded in `third_party/gridcraft/sources.json`.

| VietCell source | GridCraft source | Reuse and adaptation |
|---|---|---|
| `crates/ui/src/gridcraft/icons.rs` | `crates/ui-egui/src/icons.rs` | code-drawn icon renderer; font aliases and colours use VietCell tokens; Greek glyphs are geometry; insertable icon gallery omitted |
| `crates/ui/src/gridcraft/widgets.rs` | `crates/ui-egui/src/widgets.rs` | five ribbon button/layout functions; translated labels supplied by VietCell |
| `crates/ui/src/gridcraft/ribbon.rs` | `crates/ui-egui/src/ribbon.rs` and ribbon modules | tab/card/scroll layout and grouping, adapted to registered VietCell commands and parameter dialogs |
| `crates/core/src/style.rs` | `crates/model/src/style.rs` | shared style vocabulary and style interning, adapted to VietCell's core constants and retained-size accounting |
| `crates/io/src/ods.rs` | `crates/xlsx/src/ods.rs` | exact mimetype check, value conversion and typed cell formats adapted to the VietCell byte codec |
| `crates/ui/src/gridcraft/widgets.rs` (symbol choices) | `crates/ui-egui/src/ribbon/insert.rs` | gallery adapted to an editable Vietnamese symbol dialog |
| `crates/engine/src/cmd/names.rs` | `crates/engine/src/cmd/formulas.rs` | selected name/R1C1 validation adapted to typed parameters and VietCell session commands |
| `crates/model/src/lines.rs` | `crates/model/src/sheet.rs` and `crates/model/src/features/print.rs` | **design only, no code copied**: sparse per-line metadata in a `BTreeMap` with an optional size and a hidden flag, and the distinction between a row a filter hid and one a person hid. VietCell records the reason on the line as an enum instead of recovering it from a filter's range, so a hand hide inside a filtered block survives the filter being cleared |
| `crates/engine/src/xlsx_formula.rs` | `crates/xlsx/src/fmla.rs` and `tables.rs` | selected LET/LAMBDA parameter and XLSX function/operator spelling; upstream app and Google Sheets wrapper handling omitted |
| `crates/io/src/notes.rs` | `crates/xlsx/src/sheet_write/parts.rs` | classic-note VML shapes and relative anchors adapted to VietCell note data; worksheet relationships remain byte-oriented |
| `crates/io/src/legacy_styles.rs` | `crates/xlsx/src/xls.rs` | font, alignment, fill, protection and border conversion adapted to VietCell core style types under MIT |
| `crates/io/tests/foreign.rs` | `crates/xlsx/src/tests/xlsb_tests.rs` | original record and ZIP fixture builders adapted to Vietnamese sparse-data, formula, date-system and corruption tests under MIT |
| `crates/core/src/paper.rs` (re-exported by model) | `crates/model/src/paper.rs`, `crates/xlsx/src/tables.rs` | paper names, dimensions, aliases and XLSX ids under MIT |
| `crates/model/src/lines/index.rs` | `crates/model/src/sheet.rs` | MIT sparse axis prefix sums and logarithmic visible-line lookup, adapted to VietCell hidden reasons and bounded indices |
| `crates/engine/src/cmd/file.rs` | `crates/engine/src/io.rs` | atomic staging/sync design and best-effort Unix directory sync under MIT; VietCell uses unique sibling names, byte verification and transactional command state |
| `crates/engine/src/cmd/file/open_state.rs`, file command integration and tests | `crates/engine/src/cmd/file.rs`, read-only tests in `crates/engine/src/tests.rs` | MIT existing-document activation and read-only source/save-as design adapted to canonical paths, imported-source identity and nonblocking OS lock probes; no password or upstream session implementation copied |
| `crates/io/fuzz/` | `crates/engine/tests/it/command_sequence_fuzz.rs` | design review only: reproducible seed/budget/replay controls; the package mutator and original hostile corpus are local implementations |
| `crates/io/src/text/parse.rs`, `crates/io/tests/delimited.rs` | `crates/xlsx/src/csv.rs`, `crates/xlsx/src/tests/csv_tests.rs` | codec integration and quoting/date-order test design reviewed under MIT; delimiter inference calls pinned craft-csv with a local bounded coherence check for quoted-separator misdetection, while strict preflight and original Vietnamese/hostile cases remain VietCell code |
| `crates/io/src/text/write.rs`, `write_encoding.rs` | `crates/xlsx/src/csv.rs`, craft-libs `crates/csv/src/lib.rs` | MIT lazy cell formatting and quoting design adapted to a bounded byte-only writer; compatibility quoting calls pinned craft-csv. Vietnamese encoders reuse the separately recorded mapping tables, validate complete-field round trips and refuse substitution |
| `crates/core/src/print.rs` (re-exported by model) | `crates/model/src/features/print.rs` | per-sheet settings adapted to the shared byte-codec vocabulary, multiple print areas and Vietnamese locale defaults under MIT |
| `crates/engine/src/printing.rs`, `crates/io/src/layout.rs` | `crates/engine/src/cmd/print/layout.rs`, `crates/xlsx/src/tables.rs` | axis banding, print-fit design, area splitting and column unit conversion adapted to VietCell addresses and byte-only codecs under MIT |
| `crates/pdf/src/font.rs`, `outline.rs` | `crates/pdf/src/arabic.rs` | shaping, cluster mapping, outline-to-PDF pen and Type3 subset serialization generalized to VietCell's bundled Vietnamese faces under MIT; no host-font discovery is copied |

The compatibility theme is VietCell code. No GridCraft brand assets, application icon,
fonts or update service is copied. The ODS reader depends on the MIT-licensed craft-ods
from [craft-libs revision 8fa4db6](https://github.com/storytold/craft-libs/tree/8fa4db64a9bb943520259ea95331a303ba788f21).
Its MIT notice is in `third_party/craft-libs/LICENSE-MIT`. Workbook and session state
remain VietCell types; borrowed controls dispatch `Session::execute`.

## Reused calculation backend

The five direct `gridcraft-*` dependencies above and their `gridcraft-math` and
`gridcraft-numfmt` dependencies are pinned to the same revision
`0f2589bfef85b5a6abb4feef6ec3ce2831215e40` under the MIT option. `Cargo.lock` records
the complete resolved dependency graph. VietCell adapts the parser, function registry,
reference adjuster and evaluator through `crates/engine/src/calculation.rs`. Its model,
commands, history and interface remain VietCell code. GridCraft UI, file services,
automation, updater and branding are not dependencies of this calculation integration.

CSV formula opt-in calls the lexer/parser and canonical printer through this adapter. The import
does not call the evaluator or resolve links; eligibility, limits and translated reporting are
VietCell code.

`third_party/gridcraft/NOTICE-upstream` preserves the upstream notices, including the
CLDR-derived locale data and formula aliases used by the parser dependency. This full
upstream notice also describes material outside the selected backend; retaining it does
not mean those assets are bundled by VietCell. The backend's `ratex-*` MIT dependencies
contain generated KaTeX font metrics; the applicable KaTeX MIT notice is retained in
`third_party/ratex/LICENSE-KaTeX`. No KaTeX font file is copied into VietCell's assets.

## Native printing backend

The binary-layer adapter in `apps/native_print.rs` calls `craft-print` from the same pinned
craft-libs revision used by GridCraft. UI/framework features and the optional PDFium download
feature are disabled. The engine holds only a plain-data printing trait; native spooler and
driver dependencies remain in the desktop and CLI applications. The crate's CUPS and Windows
spoolers are used without copying their implementation.

Windows printing uses the BSD-3-Clause `winprint` fork at revision
`8ae097ef941b432b0e7671b1ec3a506800e65e57` and MIT-option `craft-winprint-gdi` at revision
`64e7afd4d1483512385012c340ecaaaf0f3beb7f`. Full notices and pinned hashes are preserved in
`third_party/winprint/`. Both come from [storytold/winprint.rs](https://github.com/storytold/winprint.rs).

The spooler's Windows build dependencies bring `webpki-root-certs` 1.0.12, Mozilla CA data under
[CDLA-Permissive-2.0](https://cdla.dev/permissive-2-0/). Its data-sharing condition requires the
agreement with shared data; the complete agreement and package/source hashes are retained in
`third_party/webpki-root-certs/` and included in preview packages. This permissive data licence
adds no source-disclosure or share-alike requirement. The licence policy explicitly permits it
for this notice-preserving use. Build inputs are conservatively classified as shipping in the
dependency table even though the optional PDFium downloader is disabled.

## Reused Vietnamese encoding tables

The 134 TCVN3 and 134 VNI mappings in `crates/io/src/text/tables/mod.rs` are adapted from
[anhskohbo/u-convert](https://github.com/anhskohbo/u-convert) at revision
`1197533f72ac6ecf152548e637c6693eba664eb6`, MIT, Copyright (c) 2014 Nguyễn Văn Ánh.
`crates/io/src/text/tables/sources.json` records the original source hash and table counts.
The complete notice is retained in `third_party/u-convert/LICENSE` and included in Windows
preview packages. Only the mapping data is reused; byte conversion, detection estimates and
VietCell command/UI integration are implemented here.

## CI-only tooling

The workflow uses the official GitHub `actions/cache` v6.1.0 under MIT at
`55cc8345863c7cc4c66a329aec7e433d2d1c52a9` and `actions/upload-artifact` v7.0.2 under
MIT at `cf430e030ddbb5b0abf93d22962f4752f3646cd9`. Upstream release tags, exact commits,
action inputs and declared licences were checked through the GitHub API on 2026-12-10.
These are hosted CI tools, not libraries or source bundled into the Windows executable.

### Recovery recording reference

Recovery scheduling was reviewed against GridCraft `crates/ui-egui/src/app/files.rs`,
`clock.rs` and `tests/it/autosave_persist.rs` at the pinned MIT revision above.
VietCell retains its command boundary and uses separate per-user recovery records,
checked native snapshots and instance leases; automatic recovery never overwrites
the source workbook. The inspected source hashes are in `third_party/gridcraft/sources.json`.
### Home and Data dialog reference

The Find/Replace, Sort and Data forms in GridCraft's `crates/ui-egui/src/dialogs/`
were reviewed at the pinned MIT revision. VietCell reuses its existing ported ribbon widgets
and retains its own schema-derived forms and command parameters. The one-time initial field
focus follows GridCraft's Find form; dialog error/partial-outcome handling remains VietCell code.
Canonical source hashes are recorded in `third_party/gridcraft/sources.json`.

### Row and column formatting reference

GridCraft engine `cmd/format/sizes.rs` at the pinned MIT revision was inspected for
range targets, size units and zero/hide behavior. VietCell uses its own locale-aware
registered commands and reason-aware sparse axes with bounded multi-area edits.
The source hash is retained in `third_party/gridcraft/sources.json`; existing notices apply.

### Grid pointer interaction reference

GridCraft `crates/ui-egui/src/grid/interact.rs` and its fill/selection UI tests at the pinned
MIT revision were inspected for header boundary hit testing, fill-handle gestures,
double-click and edge scrolling. VietCell adapts these interaction patterns to its own
cached geometry, registered commands and Vietnamese interface. It previews resize and fill
without editing the workbook, then commits once on release. The inspected source hashes are
recorded in `third_party/gridcraft/sources.json`; the existing MIT notice applies.
