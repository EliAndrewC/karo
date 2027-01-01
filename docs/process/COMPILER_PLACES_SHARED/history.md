## 2026-12-31: the lint one crate after another met again, and left for the GM (534 T04)

- **Weighed**: the lint's width, 0 since the trial of 2026-12-06 because coverage was the longer step in 14 of 15 runs. In validation's practice run lint was the
  longer in all three legs: 1,618 s against 530, 1,046 against 289, 738 against 233.
- **Taken**: nothing yet. What is mended after the practice run is the GM's to choose (534 FR-013), and three passes at once were no faster in that trial.
- **Measurements**: `specs/open/features/534-validation-back-on/measurements/2026-12-31/t04-practice-run/results.md`, with `steps.tsv` beside it.
- **Reopens**: the talk with the GM, or a lint still the longer step once its 49 red crates are green.

## 2026-12-31: a build that has grown gives places back (S2124)

- **Weighed**: a further attempt after 494 T22, 499 T54, 501 T18, 511 T81, S1716 and S1862, not enough because a case was left: they chose who takes
  a place that comes free, or how many there are, and none made one come free. Builds waited minutes for a first place at 13 places. Of the 68 waits of 60 s or more on 2026-12-31, 48 stood for half their length
  or more beside another tree's build of over 60 CPU seconds. In the longest looked at, no common place came free until the end.
- **Rejected**: more places: 8, 10, 12 and 13 were each tried and the waits stayed, since a wide build grows by the added ones too.
- **Rejected**: a place no build grows by, as the critical ones: it stands idle whenever nobody waits, and serves one waiter.
- **Rejected**: the byte returned on cargo's own fifo by the wrapper: cargo, which reads there for its next crate, takes it at once.
- **Rejected**: critical builds left out: promotion's checks stood beside three of the five longest waits.
- **Rejected**: the cached builds and the refresh alone, which have a wrapper already: a coverage build took all the places and gave none.
- **Taken**: `grown_place_given_back`, in the checks' broker and the shell's, by a wrapper every build that only compiles has.
- **Measurements**: `docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-31/standalone-s2124-grown-places/results.md`.
- **Reopens**: over a day on tools that hold this, more than 15 waits of 60 s beside a wide build (a GUESS), or promotion's builds taking over
  0.45 s for each CPU second at the median (a GUESS; 0.2 to 0.37 a day before).

## The joined builds placed here (2026-12-25, 528 T34)

- **Weighed**: which decision owns `builds_joined_by_family`: this one, `CHECKS_RERUN_ONLY_WHAT_CHANGED`, or
  `ONE_RUN_IN_A_TARGET_DIRECTORY`, in whose group the survey had put it.
- **Rejected**: `CHECKS_RERUN_ONLY_WHAT_CHANGED`: it says which crates are asked again, not how those asked are built.
- **Rejected**: `ONE_RUN_IN_A_TARGET_DIRECTORY`: it keeps two runs apart, and this joins one run's own builds.
- **Taken**: this ident, by the second question of the checklist: what is joined is weighed against the short builds' lane and the wait for
  a place, so a change to either weighs it again. No behavior changed.
- **Reopens**: a joined build found in the code that the rule does not cover.

## 2026-12-25: the shares and the wide slots are settings (499 T83)

- **Weighed**: the critical builds' places, the short builds' and the wide slots as constants beside a count that is a setting, or as settings
  laid the same way.
- **Taken**: `critical-places`, `short-places` and `build-wide`, in `critical_first`, `short_builds_apart` and `limit_lowers_places`, each
  still 2, each in a file beside the tokens as `compiler-places` is. Answers RN-062 with `limit_lowers_places`.
  Answers RN-208 with `short_builds_apart`.
- **Rejected**: each build reading the record itself: a tool kept from another tree knows its tokens' directory and no repository.
- **Reopens**: a share is set that leaves the long builds no place of their own but the last.

## 2026-12-25: a critical build leaves the next one a place (S1716)

- **Weighed**: a batch that stood 258 s behind develop's tool refresh, which had started on place 0 and grown by all the rest. Of a day's 90 waits
  of promotion's checks, 74 fell beside a refresh, 72.6 of 83.0 minutes.
- **Rejected**: a third critical place: it takes one more from the ordinary builds all day, for a third critical build seldom there.
- **Rejected**: the refresh made an ordinary build: promotion and validation wait on it.
- **Rejected**: the lending of place 1 ended: the GM agreed to it, and it was the refresh that held the rest. Both things said to reopen it were
  met, though: a batch waited beside a borrower, for at most 45.2 of the day's minutes, and the day's waits rose from 58.7 minutes to 83.0.
- **Rejected**: the place past the count alone, the refresh growing as before: it is left empty when memory is short.
- **Taken**: `critical_first`, no build growing by the two places; and `idle_critical_place_lent`, a lent place 1 back before other builds'
  wants once a critical build stands on place 0; and `extra_short_place`, a critical build's first too, for the batch that finds both held.
  Answers RN-208 with `extra_short_place`.
- **Measurements**: `docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-25/standalone-s1716-critical-places/results.md`. The cost, a refresh on seven places and not
  eight, is reckoned at 7 minutes a day at most.
- **Reopens**: a day in which promotion's checks still wait 40 minutes or more for a place (GUESS, half of this day's), looked at on
  2026-12-27; or refreshes taking a seventh longer.

## 2026-12-25: a critical run's lints keep their place (S1781)

- **Weighed**: validation's lint ended after the coverage beside it in 49 of 74 landing runs of 2026-12-18 to 12-22, and there up to 35% of
  its seconds, 5,547 of 16,016, went to 368 waits for a place that it had just given back.
- **Rejected**: one strict clippy call a crate family, as the lint fix makes, which the task line suggested: with one place held for both it
  took 143 and 164 s where a crate at a time took 115 and 130, and with most crates red 293 against 172 (one run each, on an
  earlier form of the tried build).
- **Rejected**: an ordinary run's lints on one place too: they stand in the short builds' lane, two wide, and would keep others out of it.
- **Taken**: `one_wait_a_run`, over a critical run's lints too. At the most it gives back 18 minutes a day of validation.
- **Measurements**: `docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-25/standalone-s1781-joined-strict-lint/results.md`.
- **Reopens**: over validation's first 20 runs once it is back on (a GUESS), the lint still ending after the coverage by a mean 5 minutes or
  more (a GUESS; it was 5.4), or promotion's checks waiting longer for a place while a lint holds one.

## 2026-12-26: a waiter reads the count of places again (S1862)

- **Weighed**: a waiting build kept the count it began with and stood in line only with builds of the same count. On 2026-12-24 one begun at 4
  places waited 2,170 s while the count stood at 8, 5 and 8, and 16 later builds were served first. The count was set 16 times that week.
- **Rejected**: the count left out of the line's name, all else as it was: a tree's kept tools name it still, so old and new tools would stand
  in two lines until the last kept tool is replaced.
- **Rejected**: running builds reading it again too: they wait for no first place, and give back what they hold as they end.
- **Taken**: `longest_waiter_first`, a waiter's settings read at each look, its ticket moved to the new count's line
  with its first start kept.
- **Measurements**: `docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-26/standalone-s1276-arrival-order-after/results.md`.
- **Reopens**: a waiter passed by a build begun after it under another count, both on tools that hold this.

## 2026-12-26: a started build's wait for a further place is logged (529 T10)

- **Weighed**: the slot-wait minutes as they stand, which are the wait for a first place alone, against the time a running build had no
  further place to take. A sheet that judges the count of places is to say how long builders are held up on the compiler.
- **Rejected**: what a build truly waited: cargo does not say when it wants a place, and only an offer it leaves unread shows that it does not.
- **Taken**: `further_wait_logged`, one line a build in the file of the holds.
- **Reopens**: the figure read as a wait and a count moved on it, or the line's writing seen to slow a build.

## 2026-12-26: a free slot's last signer is no holder (S1680)

- **Weighed**: a call past the ceiling waits while a holder is a live compile, told by the words in the slot's file. A slot let go keeps its
  last signer's words, so one that compiled elsewhere kept a call from running without a slot while a build waited ahead.
- **Rejected**: the words wiped as a slot is let go: a holder that is killed wipes nothing.
- **Taken**: `slots_hold_nothing_back`, as it stands: the words are read of a held slot alone, by the checks and the shell's tool builds both.
- **Reopens**: a call that waits past the ceiling with every slot it looks at free.

## 2026-12-27: the lending of place 1 judged again, and kept (S1721)

- **Weighed**: `idle_critical_place_lent` kept or ended, since both things said to reopen it were met before S1716; and whether a wait of
  promotion's checks should name who holds places 0 and 1 (S130).
- **Rejected**: the lending ended: promotion's checks waited 0 minutes for a place on 12-26 and on 12-27, against 83.0 in the day before
  S1716, with place 1 lent 44 times in the last 14 hours of 12-27.
- **Rejected**: the holders named on the wait's line: there is no wait left to explain.
- **Taken**: `idle_critical_place_lent`, as it stands.
- **Measurements**: `docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-27/standalone-s1721-critical-places-after/results.md`.
- **Reopens**: a day in which promotion's checks wait 40 minutes or more for a place (GUESS, as S1716's). S130's naming is then wanted first.

## 2026-12-27: the CPU at 15 read, and not settled (S1954)

- **Weighed**: `builders_yield_cpu` kept at 15, or put back to 10.
- **Rejected**: 10, for now: 7.0 hours at 15 with 12 builders at work cannot tell the two apart. Promotion's compiles moved -1.0% beside the
  builders', anywhere from -15.7% to +22.0%.
- **Taken**: `builders_yield_cpu`, as it stands: 15, still on trial.
- **Measurements**: `docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-27/standalone-s1954-niceness-15/results.md`.
- **Reopens**: S2243's turns of 10 and 15, read by S2245 at about 40 hours each: 10 where the builders' seconds rise by more than
  promotion's fall.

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
