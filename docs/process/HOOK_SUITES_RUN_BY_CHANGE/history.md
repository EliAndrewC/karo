## What the push script decides is a verb of the gate, and the suite keeps the runs that only a run proves (2027-01-01, S3437, `long_suite_split`)

- **Weighed**: a further attempt after 535 T04 and 535 T18, not enough because left by plan (a step of a job cut into steps): T04 took out the cases a Rust test held already, T18 the launches of a push and not of a sync-in. **The cause**: the choices stood in the
  shell lines that call git, so a case reached one only by a whole push or sync. every case: 7 found by reading `scripts/sync-with-main.sh` whole for its branches, 7 mended, 0 filed.
- **Taken**: `karo-gate sync-plan` (`rust/gate/crates/cohort/src/sync_plan.rs`) answers the seven from facts the script hands it: what holds a push, its route and gates, what a stop does with the backup, what a sync-in takes,
  whether the main checkout moves, what a render's runner does next, and which commits a rewrite replaced. The script keeps git, make, the locks and the order. Its suite's sync-ins, pushes and stops fall from 71 to 48, each run taken out with its holder in `cases.tsv`; a sync-in starts the launcher once, as a push does.
  Where the gate gives no answer a push and a sync-in stop, a stop still pushes its backup, and the render's runner writes FAILED; a case holds that.
- **Rejected**: an answer guessed in the shell where a kept build is older than the script: it would be a second copy of each choice.
- **Rejected**: the merges, their drivers and take-tip moved too: git decides them, and only a run shows it.
- **Measurements**: `measurements/2027-01-01/s3437-sync-plan/results.md`.
- **Reopens**: a push or sync-in stops on `did not answer` more than an hour (a GUESS) after this has landed, or a fault gets through the script in a run that `cases.tsv` took out.

## `deps --check` no longer wants `affects.json` of the sync suite, which reads it no more (2027-01-01, F534.T24, `derivation_tested`)

- **Weighed**: a first attempt at this trouble, a file the check names after its suite stopped reading it; S1368 changed the floors, another trouble. **The cause**:
  535 T04 took out the one case of `test-sync-with-main.sh` that copied `.tooling/affects.json`, and the check runs at validation alone, which is off, so nobody was told.
- **Taken**: the name leaves `HELD_READS` in `deps/check.rs`; the derivation was right. That a copied file outside the index moves a key stays held by a test on a small tree.
- **Rejected**: another file in its place: the suite copies none from outside `scripts/` by that form now.
- **Reopens**: the sync suite copies a file of the real tree outside `scripts/` again.

## A guard whose cases are a Rust case table has no shell suite beside it (2027-01-01, S3436, `suite_on_no_roster_refused`)

- **Weighed**: a first attempt at this trouble, the same cases run twice in a promotion; 535 T15 moved cases to Rust and left these. **The cause**: 449 T050 kept a suite a guard so that `make hooks-test` still
  answered for it, each starting cargo for tests that the Rust check runs as well.
- **Taken**: the suites of `repo-safety`, `shell-check` and `source-block` and `guard-cases.sh` are gone. 134 sources of crates below the guard crate woke a suite and not that crate's tests, so the crate names them (`tests_of`) and promotion
  builds and tests it for them. Each table holds its own messages to their budget. The real starts are `test-guard-log.sh`'s.
- **Rejected**: the sources as declared reads: promotion asks those of the program built before the change, which holds the old code.
- **Rejected**: the tables moved into the guards' own crates: a private line of a shared module would still wake none.
- **Reopens**: a case table is red on `develop` after a promotion that passed it, or `guard-cases` stands in a promotion's log again.

## A suite past its bar is refused in the builder, and one edited after a stop is asked for at the hand-in (2027-01-01, 535 T08, `long_suite_refused`)

- **Weighed**: a further attempt after 535 T07, not enough because left by plan (a step of a job cut into steps): it named a slow suite and let it land. **The cause**: nothing stopped for a suite grown slow, and a resumed hand-in
  asked for crates alone, which no suite is in.
- **Taken**: past its bar alone, by the shorter of two runs, a suite makes `make builder-checks` red, so no green of its tree is kept. A resumed hand-in is refused for a suite owed by an edit since the stop with no green run since.
  A wait is measured by looks at the suite's processes (`karo_os::waited`): none at work, or a `sleep` or `timeout` of 1 s (a GUESS) or more that ran out beside others, while nothing above it started another. The load does not shorten it. `placed-cargo` and `static-run` get a line, and a listed time a quarter (a GUESS) more, since the load is known only so well.
- **Rejected**: one lone run before a refusal: `shell-check-hooks` took 5.8 s and then 0.4 s.
- **Rejected**: the wait worked out from processor seconds: a suite that runs things side by side hides a whole sleep so; one of 5 s passed.
- **Rejected**: only the time in which nothing at all was at work: a sleep beside another case's work is not seen.
- **Rejected**: the clock alone: 7,780 of 10,342 runs past a limit were of a suite that also ran within it.
- **Rejected**: the step left naming, for its 206 minutes a day: the GM ruled on 2027-01-01 that it stays, and a dear suite is made faster.
- **Measurements**: `measurements/2027-01-01/535-t08-refusal/results.md`.
- **Reopens**: over 2 suites refused and then within their bar on the same content by the look (a GUESS), or lines added to `tests/hooks/slow-suites.txt` with no reason a reader accepts.

## The third group's mapped cases are Rust tests, and two of its six changed suites come within their bars (2027-01-01, 535 T15, `long_suite_split`)

- **Weighed**: a further attempt after 535 T14, not enough because left by plan (a step of a job cut into steps): it mapped every case of the third group and moved none. **The cause**: a start of the guard, a shell and a `jq` or
  two for a case that turns on one decision.
- **Taken**: every group that `measurements/2027-01-01/535-t14-third-group/cases.tsv` marks `move` is out of `discard-hooks`, `measure-hooks`, `builder-brief-hooks`, `idle-tests-hooks`, `review-round-hooks` and
  `builder-confine-hooks`, with the Rust rows it names as lacking written first. Each line's count in `tests/hooks/expected-suites.tsv` is lowered. `discard-hooks` and `builder-confine-hooks` are off
  `tests/hooks/slow-suites.txt`; the other four have their reasons there. The case of `535 T40` in `test-builder-confine-hooks.sh`, added after the map, stays,
  and so do two of `measure-hooks` for the cadence window as shipped and one of `idle-tests-hooks` for the root of the real repository, which the Rust tests hand in themselves. By turns the six take
  9.7 processor seconds for 32.4, with 85 starts of the guard for 357. A fault planted for each of the 57 groups turned a test of its row red.
- **Rejected**: fewer real starts before `guard_named` than the map keeps: they are what proves the launcher.
- **Reopens**: a fault that a moved case would have caught gets past the Rust tests, or the six suites' middle green runs add up to more than 40 s (a GUESS; 22.3 by `make expected-suites` at this work, 2027-01-01).

## A push starts the gate's launcher for its first ask, and the program it names answers the rest (2027-01-01, 535 T18, `long_suite_split`)

- **Weighed**: a further attempt after 535 T32, not enough because left by plan (a step of a job cut into steps): it made a start of the launcher cheaper and left a push its fifteen. **The cause**: each question of the push's three scripts was
  a launch of its own, and each launch found anew which build answers the tree, which is the same for them all. every case: 28 found by `git grep -n 'karo-gate.sh' scripts/sync-with-main.sh scripts/gates/review-gate.sh scripts/gates/plan-gate.sh`, counting the asks a push makes, all but `push-checks`, 28 mended, 0 filed.
- **Taken**: `gate_ask` in `scripts/hooks/lib/gate-ask.sh`: the first ask has the launcher write down the program it ran (`named` in `scripts/gates/karo-gate.sh`), and each later one starts that program. 15 launches of a push are 3, and 5.6 processor seconds 1.6. Each question, its refusal and its words stand.
  A builder's tree names none, for there the build is chosen by the command's area; nor does the kept copy that serves another project, whose start is short. Each ask is a launch there, as before.
- **Rejected**: one verb that answers the review gate's questions together: the later ones turn on a redraw made between them, a project's own programs answer some, and it would leave the push's other asks as they were.
- **Rejected**: `push-checks` by the named program too: its launch is where a kept build older than the data it reads is told of.
- **Measurements**: `measurements/2027-01-01/535-t18-push-asks/results.md`.
- **Reopens**: a push is refused or let by on an answer that a launch would have given otherwise, or a command new to the gate turns promotion's suites red because the named program does not know it (`tools_left` passes such a launch over).

## The five dearest suites are accounted for again, and a project's run starts half the launchers (2027-01-01, 535 T25, `long_suite_split`)

- **Weighed**: a further attempt after 535 T10 and 535 T12, not enough because left by plan (a step of a job cut into steps): they named what these suites still spent and filed it here. **The cause**: one thing asked again for each file, each case or each step of a run, where one ask holds for all.
- **Taken**: `karo-gate.13` reads what the tools compile in by one pass over every program's list; `karo-gate.8` lays the build before each case from a copy; `project-tools` waits on the build's lock itself; `karo-gate.18` leaves out a walk of `/proc` that no answer there turns on.
  `scripts/gates/project-suites.sh` starts the gate's launcher once a run (`gate-ask.sh`), and `hookrun.sh --suite` asks the guard it has just named for the suite's key. Processor seconds, old to new: 75 to 68, 29 to 23, 37 to 33 (no gain shown), 23 to 13, and `project-suites` 26 to 14.
- **Rejected**: the builds' brokers left out of `karo-gate.18` too: no gain. Fewer looks by the builds that wait: no gain. A change of `review-gate`, `karo-gate.16` or `karo-gate.17`: what they start is what their cases ask about.
- **Measurements**: `measurements/2027-01-01/535-t25-five-dearest/results.md`.
- **Reopens**: a suite is stamped at a key the launcher would not have given, or the five changed suites' middle green runs add up to more than 260 s (a GUESS; 290 before).

## The code of other hooks that a suite starts is its own source (2027-01-01, S3317, `own_hook_at_tier`)

- **Weighed**: a further attempt after 467 T38 and 535 T02, not enough because a case was left: both asked what a suite's own guard reads, not what else the suite starts.
  **The cause**: as in the entry of `CHECK_RUN_AT_LATEST_STAGE` of the same day.
- **Taken**: `own/driven.rs`. The reasons, the figures and what was turned down stand in that entry.
- **Reopens**: what reopens that entry.

## What five suites spent for no named cause is starts dearer than reckoned, and a build's key reads few files (2027-01-01, 535 T43, `long_suite_split`)

- **Weighed**: a further attempt after 535 T25, not enough because left by plan (a step of a job cut into steps): its plan review filed what was not accounted for here. **The cause**: a start of a launcher with its build was reckoned at 0.3 processor seconds and takes 0.45 to 1.1, and each small program costs 4 to 16 ms on the loaded machine; beside them, programs started a file, a look or a case at a time.
- **Taken**: `tool_store_named` has `grep` pick the files that name a `*_tests` module before `awk` reads them, 0.93 to 0.04 s a key, for every launcher that builds. `scripts/gates/project-suites.sh` links a folder's files by one `ln`. `karo-gate.18` and `karo-gate.8` wait in the shell itself, `karo-gate.13` takes the key of its twenty looks once and reads its logs in the shell.
- **Rejected**: fewer starts in `karo-gate.13` and `karo-gate.8`: each is the question of a case, and what one costs is F535.T42's. `project-tools` in this task: what it repeats is in the refresh library, F535.T44.
- **Measurements**: `measurements/2027-01-01/535-t43-named/results.md`.
- **Reopens**: a build is left `unkept unkeyed` for a file named `*_tests.rs`, or the four changed suites' middle green runs add up to more than 200 s (a GUESS; 212 before).

## A launcher holds its detached build's lock as it returns, and a commit is asked once which crates it holds (2027-01-01, 535 T44, `long_suite_split`)

- **Weighed**: a further attempt after 535 T25 and r829, not enough because a case was left: 535 T25 had `test-project-tools.sh` wait on the lock after a 0.3 s pause, and r829 made the suite's wait scan for the build's processes, the launcher left as it was. **The cause**: `tools_side_start`
  returned before its detached `flock` had the lock, so at a load near 48 the wait found it free and seven cases went red.
- **Taken**: `tools_side_start` takes the lock itself and hands it to the build, so a wait on the lock is sound for every caller; r829's scan in the suite stays, for the other detached builds. A case asks that the lock is held as `check` returns. `tools_crates_ask` asks
  git once per look which crates a commit holds, `tools_side_owed` asks nothing of a kept build of that very commit, and the names are no longer piped to `sort -u`.
- **Rejected**: a longer pause: a guess at the load. The suite's scan alone: the next caller of a launcher would have the same race.
- **Measurements**: `measurements/2027-01-01/535-t44-late-build/results.md`.
- **Reopens**: a case of `test-project-tools.sh` red because a build had not begun.

## A suite asked by name runs its shards side by side, and a red shard names the run of it alone (2027-01-01, S3300, `suites_in_parallel`)

- **Weighed**: a first attempt at this trouble, beside 477 T182 which gave `hooks-test` its `SUITE=`: it ran `for j in $jobs` in `tests/hooks/hookrun.sh`, one
  shard after another. **The cause**: only the full run's recipe had the fan-out.
- **Taken**: the `--suite` arm starts up to `HOOKS_JOBS` shards (8 at most), longest first, as the full run does. `SUITE=<guard>.<k>` already ran
  one shard, and no message said so: a red shard now prints it.
- **Rejected**: the fan-out moved into one function for both: the full run's is in a recipe over many suites. A new variable for a shard: the
  `SUITE=<guard>.<k>` form exists.
- **Measurements**: `measurements/2027-01-01/s3300-shards/results.md`.
- **Reopens**: a shard red only beside its suite's other shards.

## A start of the gate's launcher that builds runs half the programs, and the launcher's rate is a reading (2027-01-01, 535 T42, `long_suite_split`)

- **Weighed**: a further attempt after 535 T32 and 535 T43, not enough because a case was left: 535 T32 traced a start that runs a kept build, and no one had listed what a start that builds runs. **The cause**: some fifty small programs round one build, each at 4 to 25 ms, where the shell knows the answer or one program answers for all.
- **Taken**: `build_id` asks git twice where it ran ten programs; `sources_moved` tells an ordinary edit by the two times its walk prints; `build_slot_tell` compares the listed sources itself; the store reads its key again only where `tool_store_unmoved` finds something it reads beside the sources written. 46 programs are 24, and 104 are 63 where the build is stored too. Every launcher that builds by these libraries has the gain, the guard's with them.
  `launcher` in `tests/hooks/expected-rates.tsv` is 0.059, read with the other rates, for a GUESS of 0.05.
- **Rejected**: the launcher's rate from a start in a fixture, 0.025: its program is a stand-in. A rate of its own for a start that builds, here: which cases need one is for the blind readers of `expected-suites.sh ask` to say.
- **Rejected**: the shell's comments or its reading of the launcher cut: without its comments it is read in 22 ms for 24.
- **Measurements**: `measurements/2027-01-01/535-t42-start-that-builds/results.md`.
- **Reopens**: a stored build is served that another toolchain or table of programs made, or a file put back is run unbuilt; or the middle green runs of `karo-gate.8`, `karo-gate.13`, `project-tools` and `review-gate` add up to more than 250 s (a GUESS; 269 before).

## A launcher's start that builds has two rates of its own in the expected times (2027-01-01, 535 T45, `long_suite_split`)

- **Weighed**: a further attempt after 535 T42, not enough because left by plan (a step of a job cut into steps): it measured a building start and left `expected-rates.tsv` with one `launcher` rate. **The cause**: the kinds were named
  for what is started, not for whether the start builds.
- **Taken**: `build` 0.17 and `stored-build` 0.50 processor seconds beside `launcher` 0.059, which is now said to run a kept build. Storing takes about three times building alone, so one rate would not serve both.
- **Rejected**: one rate for both: `karo-gate.8` builds and stores none, `karo-gate.13` stores.
- **Rejected**: lines of `expected-suites.tsv` mended by hand: whoever has seen a suite's time writes none of it (`expected-times.md`).
- **Measurements**: `measurements/2027-01-01/535-t45-build-rates/results.md`.
- **Reopens**: asked again, `karo-gate.8`, `karo-gate.13` and `project-tools` name neither new kind, or all three stay past their bars.

## The making of a scratch repository has its own rate, `repo`, apart from a copy (2027-01-01, S3618, `long_suite_split`)

- **Weighed**: a further attempt after S3610, not enough because a case was left: it timed the five rows again and left the words "or its making" on `copy`, which `rates.sh` of 535 T21 never timed (`measurements/2027-01-01/s3610-rates/read-by-another.md`). **The cause**: a row named two things and one was timed.
- **Taken**: `copy` names the copy alone, and a new row `repo` in `tests/hooks/expected-rates.tsv` holds the making at 0.028 s, 3.9 times the copy. The lines of `tests/hooks/expected-suites.tsv` keep their needs until they are estimated again, which starts agents: S3654.
- **Rejected**: `copy` raised to the making's time: every copy would loosen its suite's bar. The making counted as `git` calls: three calls are 0.012 s, under half of it.
  The making's seconds over its rate as the look's figure: 1.47 and 2.64 in two trials with the rate unchanged, as they follow how fast the machine runs at the time.
- **Measurements**: `measurements/2027-01-01/s3618-making/results.md`.
- **Reopens**: an estimate counts a making as `copy` or as `git` calls, or `look.sh` reads a making at over 1.5 times the copies its rate says.
