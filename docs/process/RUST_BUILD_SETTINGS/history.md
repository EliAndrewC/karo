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

## A test program keeps its compiler's state when a manifest changes (2027-01-02, S3776, `unchanged_from_cache`)

- **Weighed**: a first attempt at this trouble. **The cause**: cargo names a crate by its dependencies' names too, so a changed `Cargo.toml` renames every crate above
  it, and the compiler finds none of the state it kept: 787 first compiles of a test program in three days, against 36 whose name stood.
- **Taken**: the wrapper gives a linked test program a name of its package, file and features. No crate is built on one, so nothing else sees it. Processor time of
  such a compile: 16 to 41% less where a manifest alone changed, 10 and 14% over two real moves.
- **Rejected**: incremental directories kept past 6 h: the sweep took few of them.
- **Rejected**: promotion's state copied into the tree: by what the compiler documents, not tried, the tree's path is a setting the state must match.
- **Rejected**: a fixed name for our libraries too, here: it saves more (22% on a real move), but changes the key of each in the shared cache for every tree: S3792.
- **Measurements**: `measurements/2027-01-02/standalone-s3776-moved-names/results.md`.
- **Reopens**: moved names at 125 or more of 100 of the same crates' other first compiles over a day, or a link healed, by its `look.js`.

## Validation's tree reads the shared cache too (2027-01-02, 534 T30, `unchanged_from_cache`)

- **Weighed**: a further attempt after 538 T41, not enough because a case was left: it let coverage take its libraries from the cache in the trees that have one, and validation's
  had none. **The cause**: the cache was given to builders' trees and promotion's, while validation was off. Libraries were 40% of the compiling of a first batch's coverage.
- **Taken**: the lane's tree is asked of the cache as promotion's second tree is, every crate, since what it checks has been promoted.
- **Rejected**: lint and coverage sharing what they compile: 11 of lint's 258 units were coverage's too, build scripts and macros.
- **Rejected**: lint's three places sharing through the cache: it is paid once in a tree, and cargo does not tell a dependency's check from a crate's own lint (F534.T45).
- **Measurements**: `specs/open/features/534-validation-back-on/measurements/2027-01-02/t30-coverage-build/results.md`.
- **Reopens**: a validation whose coverage build serves under 80 of 100 libraries (a GUESS), by `look.sh` there.
