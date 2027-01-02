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

## A sync-in's take, its state's restore and its merge drivers ask the program its first ask named (2027-01-01, S3709, `long_suite_split`)

- **Weighed**: a further attempt after S3437 and 535 T18, not enough because left by plan (a step of a job cut into steps): they had the push, its gates and the sync script itself ask one named program, and left what the script starts. **The cause**: `gate-ask.sh` could
  only be sourced, which neither git's merge drivers nor `take-tip.sh`'s Python can do. every case: 8 found by `look.py` of the measurement, which counts the asks a sync-in's three scripts write as a launch, 8 mended, 0 filed; the token's ask of a push in the background is no sync-in's, and is one launch there.
- **Taken**: `gate-ask.sh` is run as well as sourced. A sync-in starts the launcher once for 3 times, or for 6 over an uncommitted `tasks.md`; a push that merges one, 3 times for 4. A plain sync-in takes 1.35 processor seconds for 1.84.
  `state-sync.sh` no longer asks for the coordinator's tree where the settings name the branch, and `take-tip.sh --owed` starts no Python in a tree with nothing uncommitted.
  The drivers run the `gate-ask.sh` beside the script: an older one in the tree, run, exits 0 with nothing done, which git takes for a merge.
- **Rejected**: the program named in a builder's own tree, or by a hook's ask that takes a build as it stands: the next ask may be owed another build. In the suites one is named there already.
- **Measurements**: `measurements/2027-01-01/s3709-one-launch/results.md`.
- **Reopens**: a merge keeps one side of a file that its driver was to merge, or a sync-in starts the launcher more than once in a tree whose launcher names its program.

## A builder runs the suites that say they test a file it changed (2027-01-01, S3704, `long_suite_refused`)

- **Weighed**: a further attempt after 535 T07, not enough because a case was left: it found a suite's own files by the suite's name, and a shard `karo-gate.<k>` or `one-build` carries no name of what it tests. **The cause**: what a suite
  tests stood in its opening comment, which no tool read. every case: 12 found by `look.py` of the measurement, promotions red since 2026-12-29 by a suite that names a changed file, 12 mended, 0 filed.
- **Taken**: a file of `scripts/` named by its path in a suite's opening comment owes that suite, and a line `# Reads every file of:` names whole folders, for `one-build` and `makefile-layout`. It is the GM's "testing it on our stuff"; the
  suites that only run over a shared file stay promotion's, as he ruled the same day.
- **Rejected**: every suite that sources or starts a shared file: completeness, by that ruling.
- **Rejected**: the shards that name a shared file's changed functions: a case seldom names the function it reaches. `karo-gate.20` names `tools_side_build`, and T44 changed what calls it.
- **Rejected**: `makefile-layout` owed by every makefile: 222 works for 43 in 4 days, and all it would have met more were four promotions red in twenty places each.
- **Rejected**: `one-build` owed by Rust too: 1,902 works a week for 571, and no such line has reached a promotion from Rust.
- **Rejected**: `karo-gate.sh` owing the suites that name it, for what 535 T07 measured.
- **Measurements**: `measurements/2027-01-01/s3704-named-files/results.md`.
- **Reopens**: a promotion red by a suite whose subject a change touched and whose opening comment does not name it.

## A green run of a suite that left a command unrun in promotion keeps no time and no stamp (2027-01-01, S3720, `long_suite_split`)

- **Weighed**: a further attempt after S3437, not enough because a case was left: S3437 had `test-sync-with-main.sh` exit 0 with nothing tested and said nothing was kept as green, while `tests/hooks/hookrun.sh` kept its time. **The cause**: the runner took every exit 0 for a run of the suite.
- **Taken**: `hookrun.sh` treats a green log holding a launcher's `not run in promotion` line at the start of a line as it treats S3116's left guard: line said, job `ok`, no time, no stamp. It covers the partial skip of `test-guard-log.sh` too.
- **Rejected**: a fix in each suite (its own exit code): the next suite with an early exit would be timed again.
- **Measurements**: `measurements/2027-01-01/s3720-unrun-times/results.md`.
- **Reopens**: a suite is never stamped or timed because a passing run prints that line at the start of a line, or `sync-with-main` is again within its bar on a time of a few seconds.

## A case tries both halves of what lets a guard go without a suite (2027-01-01, S3718, `suite_on_no_roster_refused`)

- **Weighed**: a further attempt after S3436, not enough because a case was left: no test showed that `rust_cases` refuses a guard with only
  a case table or only a real start. **The cause**: S3436's builder stood at its context cap (S3718).
- **Taken**: one check in `tests/hooks/test-parts.3.sh` asks `rust_cases` of three guards in a fixture root; no suite run is started for it.
- **Rejected**: a whole `make hooks-test` run in the fixture per guard: the function alone decides, and a run costs seconds.
- **Reopens**: `rust_cases` lets a guard with one half alone through while the check is green.

## The make files' suite runs its cases in parallel parts (2027-01-01, S3678, `long_suite_refused`)

- **Weighed**: a first attempt at this suite's time; 535 T08 made the refusal, and S2433 gave the suite its line in `tests/hooks/slow-suites.txt`. **The cause**: its cases ran one after another, each starting make over the real recipes.
- **Taken**: each case builds its own world and `tests/hooks/parts.sh` deals them into 8 parts; every check stays. Its line in `tests/hooks/slow-suites.txt` drops from 23.3 s to 9.7 s; the expected time's bar, 1.7 s, is S3748's.
- **Rejected**: fewer starts of make with the decisions in a Rust test: it drops real runs of the recipes, which running side by side does not.
- **Rejected**: mending `tests/hooks/parts.sh` here for a suite with no `WEIGHT`: shared by every dealt suite, filed as S3746.
- **Measurements**: `measurements/2027-01-01/s3678-makefile-layout/results.md`.
- **Reopens**: `make builder-checks` refusing the suite past its listed time.

## The record of the GM's ruling names S2462 and why S3368 took the run out, and two pages say the rule (2027-01-01, S3661, `long_suite_refused`)

- **Weighed**: a further attempt after 592a9b74a92e, 535 T07, S3368, S3407 and 535 T08, not enough because a case was left: the ruling's entry left out S2462 and said that each attempt fell to its cost, and two pages still told S2462's choice.
  **The cause**: S2462's entry stands in `GUARD_MESSAGE_TERSE` and names neither this rule nor a task that an entry here has in its heading, so `make rule-history` does not print it. every case: 3 found by `git grep -n S2462 -- docs`, 3 mended, 0 filed.
- **Taken**: the entry of the ruling (`history/06.md`) corrected where it stands; `builder-brief.md` and `process-decisions/part-2.md` say that the builder runs its changed guard's own suite. The tool's gap is S3749.
- **Rejected**: a correcting entry alone, the wrong one left: whoever reads the first would still take S3368 for a matter of cost.
- **Reopens**: a page found that still leaves a changed guard's own suite to promotion.

## What a builder's change owes is decided in Rust on values, and a suite run by itself keeps its own parts (2027-01-01, S3748, `long_suite_refused`)

- **Weighed**: a further attempt after S3678, not enough because left by plan (a step of a job cut into steps): it ran the cases side by side and left the starts of make to this task. **The cause**: the recipe of `make builder-checks` decided in shell which checks a change
  owes and whose red counts, so each path rule cost the suite a run of make; and `hookrun.sh` held a suite run by itself to 2 parts while its expected time is divided by its 8. every case: 2 found by `make suite-lines SUITE=makefile-layout` and the two ways a suite's parts are set, 2 mended, 0 filed.
- **Taken**: `rust base --asks` answers with the base, the checks owed and those whose code the answering build lacks (`rust/gate/crates/rustc/src/rustc/start/asks.rs`), tested on values. A build from before the question has every check asked and each red counted, and so has one whose table is older than the tree's or its base's, which would else leave a check out unsaid (found by the plan review). The suite
  keeps one real run for each thing the recipe does with the answer, 184 checks to 140; its line leaves `tests/hooks/slow-suites.txt`, and its lines in `tests/hooks/expected-suites.tsv` are estimated anew.
- **Taken**: `hookrun.sh --suite` gives a suite run by itself as many parts as there are cores, 8 at most. Suites that `make builder-checks` runs at once share the cores (`rust/guard/src/suite_tools/suites.rs`), since many suites of eight parts each have filled the containers' shared memory (`tests/hooks/parts.sh`).
- **Taken**: what S3678 turned down, fewer starts of make since it drops real runs of the recipes: eight faults planted in the recipe one at a time, and four at once, each turned the cut suite red. What it still takes above its work is S3760's.
- **Rejected**: a line in `tests/hooks/slow-suites.txt` at the new time: it would be held to no bar of its own work.
- **Measurements**: `measurements/2027-01-01/s3748-decisions-in-rust/results.md`.
- **Reopens**: `make builder-checks` refusing the suite with no case added to it, since it stands at 1.4 to 1.5 s of 2.55; or a check the recipe asks by a name with no row in Rust.

## A suite with no WEIGHT has its cases dealt, and a run that dealt fewer cases than it names is red (2027-01-01, S3746, `suites_in_parallel`)

- **Weighed**: a first attempt at this trouble. **The cause**: `run_parts` in `tests/hooks/parts.sh` read `WEIGHT[$c]` of a suite that
  declares none: under `set -u` the case's name is read as arithmetic, the dealing's process substitution ends, and nothing counted the
  cases dealt.
- **Taken**: `run_parts` declares an empty associative `WEIGHT` where the suite has none, and counts red an empty `CASES` and a dealing
  short of them: the second holds for any other way the dealing ends early.
- **Rejected**: a `WEIGHT` declared in each suite, as S3678 did in its own: the next suite meets it again.
- **Measurements**: `measurements/2027-01-01/s3746-no-weight/results.md`.
- **Reopens**: a suite that runs no case and exits green.
