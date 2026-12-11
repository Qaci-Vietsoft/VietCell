# Attribution

Provenance for every asset and third-party dependency in VietCell. `cargo xtask assets`
checks this file against the assets directory and `cargo metadata`, and against the
permitted licences in `licences.toml`. A row here does not make a licence permitted: the
licence must be satisfiable from that list as well.

> **Keep this file current in the same change that adds the asset or dependency.** The check
> fails on an unrecorded entry, on a row for something that no longer exists, and on a
> recorded licence that no longer matches what the crate declares.

## Dependencies

Scope is computed from the resolved graph, with shipping taking precedence over development.
Development includes repository tools and dev-dependencies. Build inputs are conservatively shipping.

Direct dependencies:

| Crate | Licence | Why it is here | Scope |
|---|---|---|---|
| `calamine` | MIT | bounded independent XLSX reader for values, formulas and basic cell styles | shipping |
| `chrono` | MIT OR Apache-2.0 | calendar arithmetic for date serials; the specification requires a date library rather than hand-rolled month and leap-year tables | shipping |
| `craft-ods` | MIT OR Apache-2.0 | bounded OpenDocument reader for typed values, repeated cells and formula caches | shipping |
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
| `quick-xml` | MIT | streaming XML checks and escaped package rewriting | shipping |
| `rfd` | MIT | native open and save path dialogs with an injectable test seam | shipping |
| `rust_xlsxwriter` | MIT OR Apache-2.0 | deterministic XLSX writer for commercial spreadsheet interchange | shipping |
| `serde` | MIT OR Apache-2.0 | derives the deserializers for those two policy files | shipping |
| `serde_json` | MIT OR Apache-2.0 | reads cargo metadata output, which is how the checks see the real dependency graph | shipping |
| `toml` | MIT OR Apache-2.0 | reads layers.toml and licences.toml, the two declared policies the checks enforce | shipping |
| `ttf-parser` | MIT OR Apache-2.0 | reads glyph coverage out of the bundled interface font, so `cargo xtask glyphs` can prove every character the fixtures use actually renders | development |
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
| `base64` | MIT OR Apache-2.0 |  | shipping |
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
| `calloop` | MIT |  | shipping |
| `calloop-wayland-source` | MIT |  | shipping |
| `cc` | MIT OR Apache-2.0 |  | shipping |
| `cfb` | MIT |  | shipping |
| `cfg-if` | MIT OR Apache-2.0 |  | shipping |
| `cfg_aliases` | MIT |  | shipping |
| `cgl` | MIT / Apache-2.0 |  | shipping |
| `cipher` | MIT OR Apache-2.0 |  | shipping |
| `clipboard-win` | BSL-1.0 |  | shipping |
| `cmov` | Apache-2.0 OR MIT |  | shipping |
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
| `cpubits` | MIT OR Apache-2.0 |  | shipping |
| `cpufeatures` | MIT OR Apache-2.0 |  | shipping |
| `craft-odf` | MIT OR Apache-2.0 |  | shipping |
| `craft-sheet` | MIT OR Apache-2.0 |  | shipping |
| `craft-xml` | MIT OR Apache-2.0 |  | shipping |
| `craft-zip` | MIT OR Apache-2.0 |  | shipping |
| `crc32fast` | MIT OR Apache-2.0 |  | shipping |
| `crossbeam-deque` | MIT OR Apache-2.0 |  | development |
| `crossbeam-epoch` | MIT OR Apache-2.0 |  | development |
| `crossbeam-utils` | MIT OR Apache-2.0 |  | shipping |
| `crunchy` | MIT |  | shipping |
| `crypto-common` | MIT OR Apache-2.0 |  | shipping |
| `csv-core` | Unlicense/MIT |  | shipping |
| `ctutils` | Apache-2.0 OR MIT |  | shipping |
| `cursor-icon` | MIT OR Apache-2.0 OR Zlib |  | shipping |
| `debug_unsafe` | MIT OR Apache-2.0 |  | shipping |
| `dify` | MIT |  | development |
| `digest` | MIT OR Apache-2.0 |  | shipping |
| `dispatch` | MIT |  | shipping |
| `dispatch2` | Zlib OR Apache-2.0 OR MIT |  | shipping |
| `dlib` | MIT |  | shipping |
| `document-features` | MIT OR Apache-2.0 |  | shipping |
| `downcast-rs` | MIT/Apache-2.0 |  | shipping |
| `dpi` | Apache-2.0 AND MIT |  | shipping |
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
| `find-msvc-tools` | MIT OR Apache-2.0 |  | shipping |
| `fixedbitset` | MIT OR Apache-2.0 |  | shipping |
| `flate2` | MIT OR Apache-2.0 |  | shipping |
| `fnv` | Apache-2.0 / MIT |  | shipping |
| `foldhash` | Zlib |  | shipping |
| `font-types` | MIT OR Apache-2.0 |  | shipping |
| `foreign-types` | MIT/Apache-2.0 |  | shipping |
| `foreign-types-macros` | MIT/Apache-2.0 |  | shipping |
| `foreign-types-shared` | MIT/Apache-2.0 |  | shipping |
| `futures-core` | MIT OR Apache-2.0 |  | shipping |
| `futures-io` | MIT OR Apache-2.0 |  | shipping |
| `futures-lite` | Apache-2.0 OR MIT |  | shipping |
| `futures-macro` | MIT OR Apache-2.0 |  | shipping |
| `futures-task` | MIT OR Apache-2.0 |  | shipping |
| `futures-util` | MIT OR Apache-2.0 |  | shipping |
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
| `half` | MIT OR Apache-2.0 |  | shipping |
| `harfrust` | MIT |  | shipping |
| `hashbrown` | MIT OR Apache-2.0 |  | shipping |
| `hermit-abi` | MIT OR Apache-2.0 |  | shipping |
| `hex` | MIT OR Apache-2.0 |  | shipping |
| `hmac` | MIT OR Apache-2.0 |  | shipping |
| `hybrid-array` | MIT OR Apache-2.0 |  | shipping |
| `iana-time-zone` | MIT OR Apache-2.0 |  | shipping |
| `iana-time-zone-haiku` | MIT OR Apache-2.0 |  | shipping |
| `image` | MIT OR Apache-2.0 |  | shipping |
| `indexmap` | Apache-2.0 OR MIT |  | shipping |
| `inout` | MIT OR Apache-2.0 |  | shipping |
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
| `litrs` | MIT OR Apache-2.0 |  | shipping |
| `lock_api` | MIT OR Apache-2.0 |  | shipping |
| `log` | MIT OR Apache-2.0 |  | shipping |
| `memchr` | Unlicense OR MIT |  | shipping |
| `memmap2` | MIT OR Apache-2.0 |  | shipping |
| `memoffset` | MIT |  | shipping |
| `miniz_oxide` | MIT OR Zlib OR Apache-2.0 |  | shipping |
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
| `orbclient` | MIT |  | shipping |
| `ordered-float` | MIT |  | shipping |
| `ordered-stream` | MIT OR Apache-2.0 |  | shipping |
| `os_pipe` | MIT |  | shipping |
| `parking` | Apache-2.0 OR MIT |  | shipping |
| `parking_lot` | MIT OR Apache-2.0 |  | shipping |
| `parking_lot_core` | MIT OR Apache-2.0 |  | shipping |
| `peniko` | Apache-2.0 OR MIT |  | shipping |
| `percent-encoding` | MIT OR Apache-2.0 |  | shipping |
| `petgraph` | MIT OR Apache-2.0 |  | shipping |
| `phf` | MIT |  | shipping |
| `phf_generator` | MIT |  | shipping |
| `phf_macros` | MIT |  | shipping |
| `phf_shared` | MIT |  | shipping |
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
| `presser` | MIT OR Apache-2.0 |  | shipping |
| `proc-macro-crate` | MIT OR Apache-2.0 |  | shipping |
| `proc-macro2` | MIT OR Apache-2.0 |  | shipping |
| `profiling` | MIT OR Apache-2.0 |  | shipping |
| `pxfm` | BSD-3-Clause OR Apache-2.0 |  | shipping |
| `quick-error` | MIT/Apache-2.0 |  | shipping |
| `quote` | MIT OR Apache-2.0 |  | shipping |
| `r-efi` | MIT OR Apache-2.0 OR LGPL-2.1-or-later |  | shipping |
| `rand` | MIT OR Apache-2.0 |  | shipping |
| `rand_core` | MIT OR Apache-2.0 |  | shipping |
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
| `rustc-hash` | Apache-2.0/MIT |  | shipping |
| `rustc_version` | MIT OR Apache-2.0 |  | shipping |
| `rustix` | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |  | shipping |
| `rustversion` | MIT OR Apache-2.0 |  | shipping |
| `ryu` | Apache-2.0 OR BSL-1.0 |  | shipping |
| `same-file` | Unlicense/MIT |  | shipping |
| `scoped-tls` | MIT/Apache-2.0 |  | shipping |
| `scopeguard` | MIT OR Apache-2.0 |  | shipping |
| `self_cell` | Apache-2.0 OR GPL-2.0-only |  | shipping |
| `semver` | MIT OR Apache-2.0 |  | shipping |
| `send_wrapper` | MIT/Apache-2.0 |  | shipping |
| `serde_core` | MIT OR Apache-2.0 |  | shipping |
| `serde_derive` | MIT OR Apache-2.0 |  | shipping |
| `serde_repr` | MIT OR Apache-2.0 |  | shipping |
| `serde_spanned` | MIT OR Apache-2.0 |  | shipping |
| `sha1` | MIT OR Apache-2.0 |  | shipping |
| `sha2` | MIT OR Apache-2.0 |  | shipping |
| `shlex` | MIT OR Apache-2.0 |  | shipping |
| `signal-hook-registry` | MIT OR Apache-2.0 |  | shipping |
| `simd-adler32` | MIT |  | shipping |
| `simd_cesu8` | Apache-2.0 OR MIT |  | shipping |
| `simdutf8` | MIT OR Apache-2.0 |  | shipping |
| `siphasher` | MIT OR Apache-2.0 |  | shipping |
| `skrifa` | MIT OR Apache-2.0 |  | shipping |
| `slab` | MIT |  | shipping |
| `slotmap` | Zlib |  | shipping |
| `smallvec` | MIT OR Apache-2.0 |  | shipping |
| `smithay-client-toolkit` | MIT |  | shipping |
| `smithay-clipboard` | MIT |  | shipping |
| `smol_str` | MIT OR Apache-2.0 |  | shipping |
| `spirv` | Apache-2.0 |  | shipping |
| `static_assertions` | MIT OR Apache-2.0 |  | shipping |
| `syn` | MIT OR Apache-2.0 |  | shipping |
| `tempfile` | MIT OR Apache-2.0 |  | shipping |
| `termcolor` | Unlicense OR MIT |  | shipping |
| `thiserror` | MIT OR Apache-2.0 |  | shipping |
| `thiserror-impl` | MIT OR Apache-2.0 |  | shipping |
| `tiff` | MIT |  | shipping |
| `tinyvec` | Zlib OR Apache-2.0 OR MIT |  | shipping |
| `tokio` | MIT |  | shipping |
| `toml_datetime` | MIT OR Apache-2.0 |  | shipping |
| `toml_edit` | MIT OR Apache-2.0 |  | shipping |
| `toml_parser` | MIT OR Apache-2.0 |  | shipping |
| `toml_writer` | MIT OR Apache-2.0 |  | shipping |
| `tracing` | MIT |  | shipping |
| `tracing-attributes` | MIT |  | shipping |
| `tracing-core` | MIT |  | shipping |
| `tree_magic_mini` | MIT |  | shipping |
| `type-map` | MIT/Apache-2.0 |  | shipping |
| `typed-path` | MIT OR Apache-2.0 |  | shipping |
| `typenum` | MIT OR Apache-2.0 |  | shipping |
| `uds_windows` | MIT |  | shipping |
| `unicode-general-category` | Apache-2.0 |  | shipping |
| `unicode-ident` | (MIT OR Apache-2.0) AND Unicode-3.0 |  | shipping |
| `unicode-normalization` | (MIT OR Apache-2.0) AND Unicode-3.0 |  | shipping |
| `unicode-properties` | (MIT OR Apache-2.0) AND Unicode-3.0 |  | shipping |
| `unicode-segmentation` | MIT OR Apache-2.0 |  | shipping |
| `unicode-width` | MIT OR Apache-2.0 |  | shipping |
| `uuid` | Apache-2.0 OR MIT |  | shipping |
| `vello_common` | Apache-2.0 OR MIT |  | shipping |
| `vello_cpu` | Apache-2.0 OR MIT |  | shipping |
| `version_check` | MIT/Apache-2.0 |  | shipping |
| `walkdir` | Unlicense/MIT |  | shipping |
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
| `wit-bindgen` | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |  | shipping |
| `wl-clipboard-rs` | MIT OR Apache-2.0 |  | shipping |
| `x11-dl` | MIT |  | shipping |
| `x11rb` | MIT OR Apache-2.0 |  | shipping |
| `x11rb-protocol` | MIT OR Apache-2.0 |  | shipping |
| `xcursor` | MIT |  | shipping |
| `xkbcommon-dl` | MIT |  | shipping |
| `xkeysym` | MIT OR Apache-2.0 OR Zlib |  | shipping |
| `xml-rs` | MIT |  | shipping |
| `zbus` | MIT |  | shipping |
| `zbus-lockstep` | MIT |  | shipping |
| `zbus-lockstep-macros` | MIT |  | shipping |
| `zbus_macros` | MIT |  | shipping |
| `zbus_names` | MIT |  | shipping |
| `zbus_xml` | MIT |  | shipping |
| `zcheapstr` | MIT |  | shipping |
| `zerocopy` | BSD-2-Clause OR Apache-2.0 OR MIT |  | shipping |
| `zerocopy-derive` | BSD-2-Clause OR Apache-2.0 OR MIT |  | shipping |
| `zeroize` | Apache-2.0 OR MIT |  | shipping |
| `zeroize_derive` | Apache-2.0 OR MIT |  | shipping |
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

`third_party/gridcraft/NOTICE-upstream` preserves the upstream notices, including the
CLDR-derived locale data and formula aliases used by the parser dependency. This full
upstream notice also describes material outside the selected backend; retaining it does
not mean those assets are bundled by VietCell. The backend's `ratex-*` MIT dependencies
contain generated KaTeX font metrics; the applicable KaTeX MIT notice is retained in
`third_party/ratex/LICENSE-KaTeX`. No KaTeX font file is copied into VietCell's assets.

## CI-only tooling

The workflow uses the official GitHub `actions/cache` v6.1.0 under MIT at
`55cc8345863c7cc4c66a329aec7e433d2d1c52a9` and `actions/upload-artifact` v7.0.2 under
MIT at `cf430e030ddbb5b0abf93d22962f4752f3646cd9`. Upstream release tags, exact commits,
action inputs and declared licences were checked through the GitHub API on 2026-12-10.
These are hosted CI tools, not libraries or source bundled into the Windows executable.
