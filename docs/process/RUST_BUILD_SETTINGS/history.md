## A library compiled over kept state stays as it is (2026-12-26, S2067)

- **Weighed**: why promotion compiled 799 crates again at a text it had built before. It read no cache till S1947; since then 11 libraries were truly missed in
  four hours, 1.1 minutes. The compiler's kept state (`-C incremental`) writes one text in more than one file, and those bytes are in the key of all built on it.
- **Rejected**: the wrapper taking `-C incremental` out where the cache is asked. The libraries then came back the same 3 times of 3, against 1 of 3, but a rebuild took
  77 s of processor time against 9 s.
- **Taken**: `unchanged_from_cache` stands as it is.
- **Measurements**: `measurements/2026-12-26/standalone-s2067-kept-state/results.md`.
- **Reopens**: promotion missing at a text it had stored itself for more than 10 minutes in a day (a GUESS), or a compiler that writes the same bytes over its kept state.

## A tree gives up its own copy of a library the cache has (2026-12-27, S2118)

- **Weighed**: a further attempt after 451 T316, S1516, S1527, S1572, S1947, S2033, S2045 and S2067, not enough because none looked at a tree that an earlier task had used: S2033 saw 16
  libraries missed under another key and did not find what differed, and S2067 found that kept state writes one text in more than one file but looked at promotion's misses
  alone, 1.1 minutes in four hours. In the builders' trees that cause cost 682 s in 16.5 hours, since a task's own copy stayed there for every task after it.
- **Rejected**: a task's own crates compiled without kept state, so that their bytes are the cache's: 77 s of processor time a rebuild against 9 s (S2067).
- **Rejected**: every library the task does not change given up as a task begins, noted or not: one the cache has not is then compiled again, with all built on it.
- **Rejected**: promotion's files copied into the tree: `BUILDER_TREES_FROM_POOL` turned that down (S1516), and the cache serves the same bytes.
- **Taken**: `unchanged_from_cache`: promotion's fill notes the text of each library that stands in the cache, and as a task's run begins a library compiled past the cache that
  the task does not change is taken away where such a note stands. Each is given up once.
- **Measurements**: `measurements/2026-12-27/standalone-s2118-own-copies/results.md`.
- **Reopens**: 60 s or more a day on a noted copy, by its `replay.js`, or `moved-s` higher than before it.

## The guard's crates stay unoptimized, read over 36 hours (2026-12-27, S1917)

- **Weighed**: the eight crates back at 2, if their suites lost more processor time than their builds saved.
- **Rejected**: 2: builds from nothing saved some 315 minutes of processor time in 36.5 hours; the suites cost 7 more, 139 by the dearest trial.
  The guard is 4 to 6% of the pool trees' compile seconds, where it was 21%.
- **Taken**: `own_crates_unoptimized` stands as it is.
- **Measurements**: `measurements/2026-12-27/standalone-s1917-guard-at-0/results.md`.
- **Reopens**: guard crates compiled from nothing less than once in nine suite runs (once in 3.2 now), or a guard suite over twice its time at 2.

## The shared compiler cache's trial is closed: it stays (2026-12-27, S1811)

- **Weighed**: the cache kept, or taken out with its fill at 19% or less served, by a day of real builds after the first fill.
- **Taken**: `unchanged_from_cache` stands as it is. 78% of the unchanged libraries tasks asked for were served, 5,407 of 6,928. Promotion's slowest tenth is from 10.5
  minutes with the fill, 10.7 before it.
- **Measurements**: `measurements/2026-12-27/standalone-s1811-share-served/results.md`.
- **Reopens**: 19% or less served over a day, by its `served.py`.

## Promotion notes every library that stands, by its own file (2026-12-27, S2215)

- **Weighed**: a further attempt after S1947, S1259, S2045 and S2118, not enough because their tests' cargo named a library otherwise than the real one, and
  only a filling run kept the book: 35 to 66 of 108 libraries stood for hours.
- **Taken**: `unchanged_from_cache`: a library stands by the wrapper's mark, not by a book only a filling run wrote, and is named by its file in `deps`, not by
  cargo's link: 13 of 108 were noted, and 505 of 555 own copies in builders' trees never given up.
- **Rejected**: a build of `staging` for the cache, which S2034 found to cost four times its gain.
- **Measurements**: `measurements/2026-12-27/standalone-s2215-fill-short/results.md`.
- **Reopens**: 50 own copies or more never noted, by its `copies.py`.

## A crate compiles in the lock's entries it uses, not the lock (2026-12-27, S2217)

- **Weighed**: a first attempt at this cause; S2118 mended another part of `moved-s` and named the lock's share as due. The lock kept compiled in; left out
  of the plan index's stamp; or only `fancy_regex`'s entries compiled in, from a file.
- **Rejected**: the lock kept: `l7r_gate_plan` read seven packages of it, yet each change of it built that crate and those on it again, past the cache:
  14 builds from 2026-12-26, 1,361 compiler seconds.
- **Rejected**: left out of the stamp: a new regex engine could digest otherwise and read an index the old one wrote.
- **Taken**: `unchanged_from_cache` stands; `digests/pinned.txt` holds the entries, and a test that reads the lock as it runs holds the file to it.
- **Rejected**: a scan that refuses a lock compiled in: that was the one place.
- **Measurements**: `measurements/2026-12-27/standalone-s2217-lock/results.md`.
- **Reopens**: a build of code that has this in which cargo names the lock as why a crate is compiled, by its `lock.js`.

## Promotion's second tree reads the cache (2026-12-27, S2216)

- **Weighed**: a further attempt after S1947, not enough because the rule was too loose: it names promotion's builds and a task's, and the second tree, which came
  later (525 T05), is neither. It compiled 117 libraries again that promotion had just put in the cache, 332 of its first build's 560 compile seconds.
- **Weighed**: its own crates left out of the cache, as a task's are, or none. Asked at `staging`'s tip, all that `staging` holds and `develop` does not would count as its own.
- **Rejected**: the second tree filling the cache as the first does: one fill before `develop` moves is enough.
- **Taken**: `unchanged_from_cache`: every crate it builds is asked of the cache. Its test programs are still compiled, 228 of those seconds: the cache keeps none.
- **Measurements**: `measurements/2026-12-27/standalone-s2216-second-tree/results.md`.
- **Reopens**: under 80% (a GUESS) of the libraries it asks for served over a day, by its `units.py`.

## The compile-time libraries unoptimized (2026-12-29, S2715)

- **Weighed**: `serde_derive`, `syn`, `quote` and `proc-macro2` at 0 or at 2; or a new tree given the compiled macro another way. A first attempt at this: 502 T02 put
  `minijinja` at 0 for its own compile, and the shared cache (S1572, S1947) left out what it cannot keep.
- **Rejected**: 2: `serde` from nothing takes 170 s of processor against 40, and a crate of 19 derives is checked after an edit in 1.95 s
  against 1.97, which cannot be told apart. No test runs these four.
- **Rejected**: the macro copied into new trees: sccache keeps no procedural macro, so it would be a second cache of ours, for the 20 s that are left.
- **Rejected**: `build-override`, one setting for all such libraries: cargo puts `"*"` above it. Each is named.
- **Rejected**: a check that names a new such library: there is one macro in the lock, and `optimized-s` of `make pace-report` shows the next.
- **Taken**: 0, in `own_crates_unoptimized`. Every crate that stands on `serde` is compiled again once.
- **Measurements**: `measurements/2026-12-29/standalone-s2715-macro-at-0/results.md`.
- **Reopens**: a second procedural macro in `rust/Cargo.lock`, or `optimized-s` still over 3 a task.

## No crate names its tree's path, and a fall in the share served is filed (2026-12-29, S2984)

- **Weighed**: a further attempt after S1572, S2033 and S2215, not enough because nothing enforced that a shared crate asks for no path of its tree, and nothing told of
  a fall: S2837 compiled one into `karo_project`, the lowest, and the share served went from 95% to 2% for six hours.
- **Taken**: `unchanged_from_cache`: the test that asks hands over its directory; the scan `tree-paths` refuses the like; the watchdog files a task under 25% served of 100 or
  more asked in an hour (GUESSES).
- **Rejected**: the check made on the compiler's `.d` files: a builder's run of a crate's own tests need not build its library.
- **Rejected**: a bar of 33% served: two more false hours in three days.
- **Measurements**: `measurements/2026-12-29/standalone-s2984-tree-path/results.md`.
- **Reopens**: under 60% served over a day, by its `share.js`.

## The lints that judge only style are allowed, by name (2026-12-31, S3321, `few_lints_allowed`)

- **Weighed**: a further attempt after 477 T680, not enough because a case was left: it allowed the two kinds its four days of leftovers showed.
  **The cause**: both of clippy's sets were denied whole (449 T001), with no lint asked what fault it would catch. Weighed: 29 kinds that
  the first lint of 534 T04 named, allowed or mended. Sixteen kinds more, not named for the GM, are S3329's.
- **Taken**: the 29 allowed in the workspace's table and the guard's 24, by the GM's word of 2026-12-31. They were 1,970 of 3,618 findings since 2026-12-24.
- **Rejected**: `pedantic` no longer denied: it holds `float_cmp`, the `cast_` lints and others that can show a wrong result.
- **Rejected**: `unused_self`, `unnecessary_wraps` and `nonminimal_bool` allowed too: the GM kept them, each a possible sign of a step forgotten.
- **Rejected**: the sites' `#[expect(...)]` of these lints taken out: none fails, since the attribute turns its lint on at the site.
- **Measurements**: `measurements/2026-12-31/s3321-style-lints/results.md`.
- **Reopens**: a wrong result, or a slowness someone felt, that one of the 29 would have named.

## Sixteen more lints that judge only style are allowed, those with a machine fix too (2026-12-31, S3329, `few_lints_allowed`)

- **Weighed**: a further attempt after S3321, not enough because a case was left: it allowed the 29 kinds its task named, and sixteen more were in the week's
  logs. **The cause**: both of clippy's sets were denied whole (449 T001), with no lint asked what fault it would catch. Weighed: each of the sixteen, allowed or kept.
- **Taken**: all sixteen allowed, in the workspace's table and the guard's 24, by the GM's general word of 2026-12-31 on lints of style. He was not asked of
  them by name. None is in clippy's correctness, suspicious or perf group, and none names a wrong or an unused result.
- **Rejected**: the fifteen that `clippy --fix` mends kept, as costing no builder: each still makes a batch red and a fix run, for code that works.
- **Rejected**: `wrong_self_convention` kept, as the one a builder must mend: it judges a method's name.
- **Measurements**: `measurements/2026-12-31/s3329-sixteen-lints/results.md`.
- **Reopens**: a wrong result that one of the sixteen would have named, or the GM's word on one of them.

## The guard crates' lint findings are mended at their sites, by the rules that stay (2026-12-31, S3327, `few_lints_allowed`)

- **Weighed**: a first attempt at mending these findings: S3321 left them by plan. **The cause**: validation is switched off, so no lint
  runs on a change (F534.T04).
- **Taken**: `make lint-fix` over the crates of `rust/guard`, the rest mended by hand, each read first as a possible bug; a function over
  100 lines split by its steps; an exception at its site with its reason.
- **Rejected**: more kinds allowed: the GM kept these (S3321).
- **Measurements**: `measurements/2026-12-31/s3327-guard-lints/results.md`.
- **Reopens**: a wrong result that a mend here brought, such as a split function doing its steps otherwise.

## The gate crates' findings are mended by hand in part, the rest filed (2026-12-31, S3326, `few_lints_allowed`)

- **Weighed**: a further attempt after S3321, not enough because left by plan (a step of a job cut into steps): S3321 allowed the style lints and
  left the findings of the kept ones to S3326 (`rust/gate`) and S3327 (`rust/guard`). **The cause**: no lint ran on the builders' work while
  validation was off, so findings of kept lints gathered.
- **Taken**: `make lint-fix` one crate a call, then by hand, each read first as a possible bug; a function over 100 lines split by its steps;
  an exception at its site with its reason. What was not mended or not linted is S3357.
- **Rejected**: an `allow` over a crate: it hides the finding.
- **Measurements**: `measurements/2026-12-31/s3326-gate-lint/results.md`.
- **Reopens**: a wrong result that a mend here brought, such as a split test that no longer asserts what it did.

## The lowest package compiles in only what the tools fall back on, and a batch under repair is no alarm (2027-01-01, S3259, `unchanged_from_cache`)

- **Weighed**: a further attempt after S2984, not enough because a case was left: it looked for a tree's path in what `karo_project` compiles in, and not for
  files that change. Since 532 T48 and S3267 that package held all of `names.toml` and `push.toml`. **The cause**: whatever stands in the lowest package is compiled
  again by every tree, and nothing weighed what was put there: 67 builds and 1,249 libraries in two days.
- **Taken**: the names a project may leave out stand in `built-in.toml`, held to `names.toml` by a test that asks where each new list belongs; the push rows are
  compiled in by the push; a package that takes in a changed file is the task's own; runs that name no task are left out of the watchdog's finding.
- **Rejected**: a fallback read as the tool runs: a project without the key has no file to read it from.
- **Rejected**: the same values taken out of `names.toml`: shell scripts read that file alone.
- **Measurements**: `measurements/2027-01-01/standalone-s3259-names-compiled-in/results.md`.
- **Reopens**: `built-in.toml` edited more than twice in a week, or under 60% served over a day, by `look.sh` there.

## The rest of the gate crates' findings are mended at their sites (2027-01-01, S3357, `few_lints_allowed`)

- **Weighed**: a further attempt after S3326, not enough because left by plan (a step of a job cut into steps): it mended part of `rust/gate` and filed the rest.
  **The cause**: no lint ran on the builders' work while validation was off, so findings of kept lints gathered: about 200 in 31 crates, 35 of them functions
  over 100 lines.
- **Taken**: one `make lint-fix` over every gate crate, each finding read first as a possible bug; a long function split by its steps, each piece at 70 lines or
  fewer; an exception at its site with its reason.
- **Rejected**: an `allow` over a crate: it hides the finding.
- **Measurements**: `measurements/2027-01-01/standalone-s3357-gate-lint/results.md`.
- **Reopens**: a wrong result that a mend here brought, such as a split function doing its steps otherwise.

## A coverage build asks the shared cache too (2027-01-01, 538 T41, `unchanged_from_cache`)

- **Weighed**: a further attempt after S1527, S1947 and S2118, not enough because a case was left: each took the builds of tests and tools, and none
  looked at coverage's, of whose 1,070 crates on 2027-01-01 the cache served none. **The cause**: they were compiled with other flags.
- **Taken**: coverage instruments test programs alone, and its libraries are asked of the cache, and given up for the cache's copy, as the ordinary ones are.
- **Measurements**: `docs/process/COVERAGE_FLOOR_FULL/measurements/2027-01-01/538-t41-first-build/results.md`.
- **Reopens**: a coverage build served under 60 of 100 (a GUESS) of the libraries it has no build of.

## `make promotion-fix` fills the compiler cache before it moves `develop` (2027-01-01, S3585, `unchanged_from_cache`)

- **Weighed**: a further attempt after S1947, not enough because a case was left: the fill ran on `--own` runs of promotion's tree alone, and
  `make promotion-fix` checks and moves `develop` from its builder's tree. **The cause**: a tree a task holds compiles its own crates past the cache.
  Builders' trees compiled again up to 24,474 s of such libraries in 45 hours, after 38 of 50 moves.
- **Taken**: before the swap `promotion-fix` brings promotion's tree to the commit and runs `make rust-fill` there, which tests nothing and fills; that
  tree takes no snapshot while the repair is open. A failed fill holds nothing.
- **Rejected**: the repair tree's builds made to store what they compile: its target directory holds its libraries already, so cargo asks for no compile.
- **Rejected**: the runner filling after the move: trees take `develop` before it is done.
- **Rejected**: anything for the short fills: 38 of 143 were short, and 0 of 27 after 2027-01-01T18:30Z.
- **Measurements**: `measurements/2027-01-01/standalone-s3585-unfilled-moves/results.md`.
- **Reopens**: a promotion-fix move whose `run` line holds no `rust-fill` of exit 0, more than one in ten.

## `make develop-fix` moves `develop` with no fill of the compiler cache (2027-01-01, S3758, `unchanged_from_cache`)

- **Weighed**: a further attempt after S3585, not enough because a case was left: it filled before `make promotion-fix`'s move and did not look at
  `make develop-fix`, whose scratch tree stores nothing either. **The cause**: a tree that is not promotion's compiles past the cache.
- **Taken**: no fill. 2 moves since 2026-11-28, and neither had a library of its scratch tree's compiled again before promotion's next fill, which ended
  under 2 minutes later with 88 of 88 standing. A fill would hold the fix off `develop`, the runner stopped, a median 148 s.
- **Rejected**: `rust-fill` in promotion's tree while the runner is paused, as `filled` does: it delays the one move that is urgent, to save nothing seen.
- **Measurements**: `measurements/2027-01-01/standalone-s3758-develop-fix-fill/results.md`.
- **Reopens**: over 600 s a day (a GUESS) of library compiles in builders' trees after `develop-fix` moves, by its `count.js`.

## `make promotion-fix` is given promotion's tree, and fills once for each green (2027-01-01, S3765, `unchanged_from_cache`)

- **Weighed**: a further attempt after S3585, not enough because a plain bug: `lane/src/lane/promotion_fix.rs` went on handing the command a stand-in that
  refuses any tree, so 0 of 3 moves filled, and S3585's test handed in a tree of its own. **The cause**: the command was tested apart from its wiring.
- **Taken**: the wiring brings promotion's tree as the runner's does, and a test runs the command through it. A swap lost to a filing makes no second
  fill, since `develop` moves within 48% of the spans a fill takes and there are three tries.
- **Taken**: S3585's look is taken out for this one's: it had the sides of its lines turned round, and counted moves from before this mend.
- **Rejected**: a repair held until its fill is green: a library missing from the cache costs a compile, a held repair costs every promotion.
- **Measurements**: `measurements/2027-01-01/standalone-s3765-fill-wired/results.md`.
- **Reopens**: two or more moves with no fill of exit 0, or a fill over 10 minutes (a GUESS), by its `look.sh`.
