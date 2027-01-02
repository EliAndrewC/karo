The Rust workspace's build and lint settings are set by what each was measured to cost, and an exception is named

They stand in `rust/Cargo.toml`, in the lint table of a crate that keeps its own, and in `.cargo/config.toml`. A build setting is
changed on a timed trial of both sides, the compile and the run.

- `own_crates_unoptimized`: test builds (`[profile.dev]`) compile the workspace's own crates at opt-level 0 and outside libraries at 2.
  Named exceptions: the map crates `l7r_phases` and `l7r_building_maps` at 2, `minijinja` at 0, and at 0 each library that runs only while
  others compile (`serde_derive`, `syn`, `quote`, `proc-macro2`). A new crate is at 0 unless its tests are its own computing.
- `no_debug_info`: test builds carry no debug information, `debug = 0`.
- `tools_incremental`: the gate's and the guard's programs and the hamlet engine build in `[profile.tool]`, cargo's release profile with
  incremental compilation on and `minijinja` at 0. `[profile.release]` stays cargo's own; the hamlet's work-budget count alone uses it.
- `linked_by_lld`: every build links with the toolchain's `rust-lld`, its path named in the one `.cargo/config.toml` at the root.
- `one_feature_set`: a library is compiled with the same features whichever crate's test build asks for it. A crate names an outside
  library only as `{ workspace = true }`. A scan of `karo-gate check tree-scans` fails on a split and names the mend, and
  on code compiled only where `testkit` is off: a builder's own program has it on. The guard's shared crates tell a test from a
  program by what its `main` says first, and by no feature, so one build of them serves the guard and the gate. Apart on purpose: the
  outside libraries of `embed` and `building_maps`, not judged. The gate's (its programs' too) and the guard's are judged, each within its own
  family.
  Where work changes a `Cargo.toml` under `rust/`, `make builder-checks` asks it of our own crates before anything compiles
  (`karo-gate check feature-sets --delta`), and refuses the splits that change makes, not one that stood before it.
  A test run says `BUILT TWICE` where a crate's own build compiles again what its family's joined build had made, naming the library and
  the features that differ. It is a line, never a red.
- `unchanged_from_cache`: a library is compiled once for all trees. Promotion's builds go into one compiler cache (sccache, pinned), and after its
  green tests, before `develop` moves, it compiles the libraries they did not need. Each build in a tree a task holds, a builder's own tool and coverage's too, takes from the
  cache every crate the task did not change; the crates it changed, and those built on them, go past it. Promotion's second tree, where `develop` is asked a
  failed test, and validation's take every crate from it. Every compile of such a tree writes one path for the tree and its target directory, so that trees' libraries are the same.
  A library a task compiled for itself is given up, as a later run begins, once the task no longer changes it and promotion has noted that its text stands in the cache.
  It is kept to 20 GiB, over a day of what is stored, and drops first what was read longest ago.
  In such a tree a test program's name for the compiler is of its package, file and features alone, so a changed manifest leaves it its kept state.
  A crate outside its tests names no path of its own tree (`env!("CARGO_MANIFEST_DIR")` and its like), which would part it, and all built on it, tree by tree:
  a scan of `karo-gate check tree-scans` refuses one. The watchdog files a task where builders' trees were served under a quarter (a GUESS) of 100 or more asked in an hour,
  a batch under repair left out, which promotion has not yet put there. A package that compiles in a file the task changed is the task's own too, and
  the lowest one, `karo_project`, compiles in nothing that is edited for others: what the tools fall back on is in `.settings/project/built-in.toml`.
  A trial: kept only where over 19% of a day's compiles are served.
- `few_lints_allowed`: every crate denies clippy's `all` and `pedantic` sets, less the lints that `rust/Cargo.toml` allows by name: those that judge
  how code is written, a slower way whose gain is tiny among them, and four that do not fit this code (`similar_names`, `case_sensitive_file_extension_comparisons`,
  `missing_errors_doc`, `missing_panics_doc`). A lint that can catch a wrong result or an unused one stays denied, and so does every one of clippy's groups
  correctness, suspicious and perf: `unused_self`, `unnecessary_wraps`, `nonminimal_bool`, `must_use_candidate`, `float_cmp`, the `cast_` lints,
  `match_wildcard_for_single_variants`, `match_same_arms`, `match_on_vec_items`, `option_option`, `octal_escapes` and `maybe_infinite_iter`. So do
  our own `too_many_lines` and `allow_attributes_without_reason`. Any other exception is made at its site, with a reason. The guard's crates keep a
  lint table of their own, which must hold the workspace's words.

A split feature set and a broken lint are refused, and a linker path that is not the toolchain's. Cargo takes every other setting as
written: no check refuses a changed value or a lint table that differs. There is no escape: a split is mended in the manifest.
