## 2027-01-01: lint three at once for a batch of 24 crates or more (534 T21)

- **Weighed**: a further attempt after 468 T225, 468 T231 and S1781, not enough because the width was one for every batch: 468 T231 (2026-12-06) set it 0 when coverage
  was the longer step and three at once no faster on 2 to 7 crates. Since, lint is the longer step of validation by 3.1 to 3.6 times on 52 crates (534 T04).
- **Rejected**: width 3 for every batch: on 8 crates it was no faster and took twice the processor seconds.
- **Rejected**: one cargo call for a family's crates: tried in S1781, no faster and slower where most are red.
- **Taken**: `WIDTH` 3 where `MANY`, 24 crates (a GUESS between 9 and 23), or more are owed; `KARO_LINT_WIDE` set still holds for any count. Middle of three
  runs on 24 crates: 295 s against 453, for 1.8 times the processor seconds.
- **Measurements**: `specs/open/features/534-validation-back-on/measurements/2027-01-01/t21-lint-width/results.md`; the look's count,
  `measurements/2027-01-01/standalone-t21-534-lint-width/look.py`.
- **Reopens**: a validation whose lint of 24 crates or more is no shorter than coverage's multiple of it was (1,618 s on 52, 534 T04, by `make static`'s own lines), or
  whose wide slot other builds are seen to wait behind.

## A cheaper compile is seen by a tool, and the event for it goes (2026-12-28, S2518)

- **Weighed**: a further attempt after 530 T13, not enough because nothing enforced the rule: its event waited for whoever landed the change, and no figure was
  measured. The event kept beside the tool, or taken out.
- **Taken**: out of `ident.json`. The answers that set the places are kept with the compile minutes they held under, and `make settled` calls them owed again
  once those have doubled or halved (`SETTING_CHANGED_WITHOUT_TASK.result_stands_while_near`). RN-224's ruling stands and is held there.
- **Rejected**: both kept: each such landing would ask for a trial, whether or not compiles moved.
- **Reopens**: a landing that made compiles much cheaper, by any count, with the answer still called SETTLED.

## 2026-12-29: twelve places were refused on load alone (S2891)

- **Weighed**: the refusal of twelve (the entry of 2026-12-21 to 2026-12-24 above) against what it rests on: load 44 on 22 cores and compiles about
  twice as long. Load counts what waits on the disk too, so it does not show the processor short. The GM, 2026-12-29: "if our checklist is wrong
  because it is considering load instead of CPU, then the fix is to file a documentation task to fix the checklist".
- **Rejected**: the stall of that day read now: the kept samples begin on 2026-12-22.
- **Taken**: `one_pool`, eight as it stands. The sheets and the setting's text read the processor by its stall, speed and power limit, and say of
  twelve that it was taken back on load alone.
- **Reopens**: a count of places, or a word on one, resting on load again.

## A red joined build goes on past the crate that does not compile (2026-12-31, S3409, `builds_joined_by_family`)

- **Weighed**: a first attempt at this trouble: after a red joined build the other crates were built one at a time, 35 of them in 341 s on
  2026-12-31, the error untold meanwhile. **The cause**: cargo stops at the first failure, and `cargo test` has no `--keep-going`.
- **Taken**: `cargo build --tests --profile test --keep-going`, which has it and makes the same files. A red joined build, of tests
  or of coverage, tells its errors at once and then makes that call; the coverage reads from cargo's messages which crates failed. A link
  that failed on a killed build's mixed state is no crate's error: the crate is asked alone, which heals it.
- **Rejected**: that call in place of the first: the error would wait for every other crate, and the coverage would link the programs' tests
  too on each green run, `cargo build` having no word for the libraries' tests alone.
- **Rejected**: the group asked again without the crate that failed: one more round for each crate that fails.
- **Measurements**: `measurements/2026-12-31/standalone-s3409-past-red/results.md`.
- **Reopens**: a crate compiled again by its own ask after a green joined build, or a cargo whose `test` takes `--keep-going`.

## The side build of the shared tools gives places back too (2026-12-31, S3418, `grown_place_given_back`)

- **Weighed**: a further attempt after S2124, not enough because a case was left: `tools_side_compile` passes cargo no wrapper. **The cause**:
  `tools_cargo_build` clears `RUSTC_WRAPPER` and takes one from its caller's `yields` alone, which only `tools_compile` sets.
- **Taken**: `tools_cargo_build` takes `BUILD_SLOT_WAY` where its caller's `yields` is empty, so any caller with no wrapper of its own has it.
- **Rejected**: set in `tools_side_compile` only: the next caller of `tools_cargo_build` would be left out the same way.
- **Rejected**: the crate split's build (`crate_split/build.rs`) given it: it times passes of `cargo test --no-run`, and a wrapper that waits would
  change what is measured.
- **Reopens**: a side build that fails on the wrapper, read by `wrapper-fails.sh` of the S3418 trigger.

## A cargo in a script or a scratch copy joins the pool (2027-01-01, S3448, `every_cargo_joins`)

- **Weighed**: a further attempt after 497 T54 and 527 T75, not enough because a case was left: the first had the launchers' cargos join, the
  second refuses a cargo that is typed, and neither reaches one inside a script or in a replay's run, which has every hook off. On 2026-12-31 a script in `/tmp` built a scratch copy so, and on 2027-01-01 19 compilers ran at 10 places, 7
  of them in replay copies. **The cause**: only the project's launchers join, and nothing stood between another caller and cargo. Three rustc went on
  after the TERM because it went to cargo alone; no compiler cache was in it, `command -v sccache` finding none.
- **Taken**: a `cargo` of ours first on the `PATH` of each session the lane starts and of a replay's runs, and `make scratch-build`, which a refusal
  names. It takes a place, runs cargo in a process group of its own and ends the group however either of them ends.
- **Rejected**: the guard reading each script that a command runs: it misses a script made by another, a function and a program's own call, and
  a replay's every command.
- **Rejected**: the account's own `~/.cargo/bin/cargo` replaced: a fault in it stops every build of the machine, and rustup writes it again.
- **Measurements**: `measurements/2027-01-01/standalone-s3448-scratch-builds/outside.py`: 12 scratch builds outside the places in the day before.
- **Reopens**: a rustc with no parent, or more compilers than places with a cargo by its plain name among their parents.

## A cargo that the placed one never sees takes its places compile by compile (2027-01-01, S3489, `every_cargo_joins`)

- **Weighed**: a further attempt after S3448, not enough because a case was left: its `cargo` is met by name on the `PATH`, and 3 of the 12
  scratch builds seen outside the places in the day before called cargo by its full path or from a crate's test. **The cause**: the place was
  taken where cargo is found, which the caller chooses, and never where a compile begins.
- **Taken**: `scripts/gates/rustc-placed.sh`, named to cargo by `CARGO_BUILD_RUSTC_WRAPPER` in each session the lane starts, a replay's runs and
  every crate's tests. Cargo reads that by whatever name it was called, and rebuilds nothing for it. A compile on the pool's own jobserver, or
  under a build with its place, goes straight on. Any other takes a place of its own, one crate at a time in a build, a test's in the short lane.
- **Rejected**: the account's own `~/.cargo/bin/cargo` replaced, as S3448 found: a fault in it stops every build of the machine.
- **Rejected**: `RUSTC_WRAPPER` itself: a tool build that finds one is no longer kept (`tool-store.sh`), and crates' tests read it as theirs.
- **Rejected**: each compile in line for itself, with no lock on its build directory: one such build would stand there as a dozen.
- **Rejected**: a script that gives cargo a `RUSTC_WRAPPER` of its own brought in too, as S2124's trial does, two of those three builds: it
  times a pool of its own, which a place would spoil, and cargo lets that variable stand over ours.
- **Measurements**: `measurements/2027-01-01/standalone-s3489-wrapper/wrapper.py`: the compiles that took a place so, none before it.
- **Reopens**: a scratch build seen outside the places whose cargo was given no `RUSTC_WRAPPER`.

## The sampler reads a cached build's pool from its cargo (2027-01-01, S3488, `every_cargo_joins`)

- **Weighed**: a further attempt after 499 T53, which had the sampler name who compiles outside the places, not enough because a plain bug: it
  named 19 of the project's own builds in the day before, each in the pool. **The cause**: sccache takes `CARGO_MAKEFLAGS` from the compiler it starts,
  and the sampler asked the compiler alone. Tried by hand with a compiler that notes its environment: `MAKEFLAGS` came through, `CARGO_MAKEFLAGS` did not.
  The wrapper's `UNKEYED`, which the task blamed, does not name it.
- **Taken**: a rustc that names no jobserver is read by the nearest cargo above it, by the variables that cargo itself reads, the first set alone.
- **Rejected**: the rustc's own `MAKEFLAGS`: a cargo with a pool of its own, started under one of ours, hands that on and would pass as in the pool.
- **Rejected**: every build in the project's own target directories passed over: a stray in one would never be named.
- **Measurements**: `measurements/2027-01-01/standalone-s3488-cached-builds/named.py`: 19 such builds; with the other strays taken off, no row had more than
  11 compilers at 10 places (the ninth place's one over), so they held their places.
- **Reopens**: a project build of two or more compilers named with no jobserver, or rows two past the count that name no build.

## A lint fix joins its fix passes alone, and each crate is linted strictly once (2027-01-01, 534 T19, `builds_joined_by_family`)

- **Weighed**: a further attempt after 497 T98, not enough because a case was left: it joined the fix, the format and the strict lint to end
  a slow lint fix over many crates, and a red crate is linted again in its own turn, a failed check never being cached. 23 of the 27
  joined calls from 2026-12-25 on ended red. **The cause**: the joined strict lint judges no crate, so each crate's own lint must run too.
- **Taken**: the joined call fixes and formats; each crate's turn runs the one strict lint. The setups are asked about unused imports only
  where that lint names one.
- **Rejected**: each crate judged from the joined lint's messages: a crate built on a red one is not checked there at all, and S1781 found
  one call for a family's strict passes no faster than a crate at a time.
- **Measurements**: `measurements/2027-01-01/T19-joined-strict/looks.py`: 27 joined calls, 23 red, a median 99.7 s a crate.
- **Reopens**: a lint fix over mostly green crates taking longer a crate than with the joined strict lint.

## A crate built on a library that did not compile is not built (2027-01-01, S3275, `builds_joined_by_family`)

- **Weighed**: a further attempt after S3409, not enough because a case was left: it told the error early and built the rest, and each crate
  above the broken one was still asked alone and rebuilt, 22 red builds over 11 crates in 532 T52 (2026-12-31). **The cause**: a run kept
  nothing of which library cargo had failed on, so each crate's ask found it again.
- **Taken**: `waiting.rs` keeps the names of the `(lib)` failures cargo prints, and a crate whose build compiles one is red, told as waiting
  on it, with no build. The broken crate keeps its own build line, by which the lane names it. Crates are asked after those below them.
- **Rejected**: the crates told apart by which of them has no test binary after the build that goes on: it says nothing where nothing was
  joined, and a killed compiler reads the same.
- **Rejected**: a `(lib test)` failure counted too: no crate above is broken by another's tests.
- **Measurements**: `measurements/2027-01-01/standalone-s3275-waiting/waiting.py`: 61 red builds of a crate above a red one from 2026-12-31.
- **Reopens**: a crate told waiting that compiles once the library does not change, or a red build of a crate above a red one in the same run.

## A crate built on a library that does not compile is not linted either (2027-01-01, S3693, `builds_joined_by_family`)

- **Weighed**: a further attempt after S3275, not enough because a case was left: the lint, which asked each crate above the broken library
  and said its error once a crate and a pass. **The cause**: cargo's `could not compile` reads the same of a library clippy only denied a
  lint in, so the names S3275 keeps could not be used there.
- **Taken**: a lint's first pass is read: another crate's library it names is broken, since a dependency is compiled and never linted; the
  crate's own only where every error is the compiler's own (`error[E...]`). The crates above are red, told as waiting, with no pass run,
  whichever of its three ways the lint goes, and are asked after those below them.
- **Taken**: a crate linted beside its broken library (three passes go at once in a large batch) is judged after the last crate, and told as
  waiting where the error was told. The kept red lint names the library, so a rerun waits too.
- **Rejected**: each crate held until the first passes below it ended: places idle on every green batch, for a fault seen in one run.
- **Rejected**: any red library counted: a crate red by a lint alone would hide the faults of every crate above it for a round.
- **Rejected**: the later passes read too: a library broken under every feature alone stops no crate built without them.
- **Rejected**: the lint fix (`lint/fix.rs`) told so too: it writes as it goes, so a library broken at one crate's turn may compile at the next
  (S3698).
- **Measurements**: `measurements/2027-01-01/standalone-s3693-lint-waiting/waiting.py`: from 2026-12-10 5 red lints of a crate above a red one, 101 s, all
  in one `make land` of 2026-12-16; from 2026-12-31 none. The order over 89 crates took 8.2 s with each manifest read a crate at a
  time and 0.12 s with each read once, in a test build, 2027-01-01.
- **Reopens**: a crate told waiting whose lint passes once the library does not change, or a red lint of a crate above a red one in the same run
  that names no lint.

## A crate built on a library that does not compile is not lint-fixed either (2027-01-01, S3698, `builds_joined_by_family`)

- **Weighed**: a further attempt after S3693, not enough because a case was left: the lint fix, which still ran a fix pass over each crate
  above the broken library and said its error again. **The cause**: it writes as it goes, so a library broken at one crate's turn may
  compile at a later one, and the names S3693 keeps stood for a whole run.
- **Taken**: a name is forgotten as its library's own turn begins, which finds it again where it is still so, and where a fix or a rewrite
  that broke the library is put back. The first fix pass is read as a lint's first pass is, and the strict lint marks it already.
- **Taken**: a waiting crate is red, told as waiting, with no pass run, left out of its family's joined pass, and asked after those below
  it. Its verdict line says `waits`, so a count finds it.
- **Rejected**: the red crates of a repair no longer fixed first: a crate red there comes before a library that the gate did not find red, and
  tells its error once more in the rare case that it is broken since.
- **Rejected**: the names kept from one call to the next, for the lane, which asks a crate a call: its 134 logs hold no such case.
- **Measurements**: `measurements/2027-01-01/standalone-s3698-lint-fix-waiting/waiting.py`: 2 lint fixes red by another crate's library from
  2026-12-10, none in the lane's logs; one is real, and one a session's listing of several runs put together.
- **Reopens**: a crate told waiting by a lint fix whose library compiles, or a lint fix in the lane's logs red by another crate's library.

## 2027-01-01: the fixer's lint goes one crate after another, and is left for the GM (534 T25)

- **Weighed**: the strict lint of `lint --fix`, one crate at a time since 534 T19. In validation's second practice run it took at most 48 minutes
  over 66 crates, after a joined pass of 36 over the gate's 58. The guard's joined pass failed (exit 101, its cause not known), so 19 of its crates were each fixed and
  linted alone, 37 minutes. The static lint, three at once (534 T21), did 89 crates in 33 minutes.
- **Taken**: nothing yet. What is mended after the practice run is the GM's to choose (534 FR-013).
- **Measurements**: `specs/open/features/534-validation-back-on/measurements/2027-01-01/t25-practice-run/results.md`, with `steps.tsv` beside it.
- **Reopens**: the talk with the GM.

## A started build's line says when it was short of a place, not only how long (2027-01-01, S2659, `further_wait_logged`)

- **Weighed**: a further attempt after 529 T10, not enough because a case was left: its line gives one sum at the build's end, so how many builds were short at the same moment cannot be worked out.
  The GM, 2026-12-28, asked for the queue of builds that "do end up waiting for one to compile some of our crates". **The cause**: the stretches were added up as they ended and not kept.
- **Taken**: each stretch of a second or more kept and written on that same line, `at`; no further write. `make build-lengths` counts the builds short at once.
- **Rejected**: a line as each shortage begins and ends: a write at each, for what one line at the end holds as well. A build that is killed writes none, as before.
- **Rejected**: how many places one build could have used: cargo does not say, and only an offer it leaves unread shows that it wants none.
- **Measurements**: `docs/process/SETTING_CHANGED_WITHOUT_TASK/measurements/2027-01-01/s2659-build-lengths/results.md`.
- **Reopens**: a line past 2,000 bytes, or the line's writing seen to slow a build.

## A lowered memory limit holds for the builds already running (2027-01-02, S2244, `limit_lowers_places`)

- **Weighed**: a further attempt after 489 T76, not enough because a case was left: a lowered count held for a build that starts, and a
  build under way kept all it had grown by to its end. **The cause**: cargo gives no place back while it has a crate ready.
- **Taken**: S2124's way of giving a place back between two crates, asked for while any place past the lowered count is held, and no growth
  meanwhile. The tool builds' broker, which read the count once at its start, reads it once a second.
- **Rejected**: only the places numbered past the count given back: 7 compiles ran for 20 s, since others' first places stood past it.
- **Rejected**: a build's first place given back too: the build would stand still with its work half done.
- **Measurements**: `measurements/2027-01-01/s2244-four-places/results.md`: five builds, 8 compiles for 28 s after the limit fell, and 4 within 2 s now;
  by the Rust broker 5, one a build, from 10 s on.
- **Reopens**: over 5 compilers in more than 5% of the samples taken a minute or more into a lowered limit (`look.py` there), or a build seen to
  stand still under one.
