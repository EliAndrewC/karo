## What a suite should take is summed over its cases by readers who were shown no time (2026-12-31, 535 T21, `long_suite_split`)

- **Weighed**: a further attempt after 535 T07, not enough because the rule was too loose: it held every suite to one number, which the GM refused that day: "That kind of target should come from
  a first-principles "what is being tested" estimate on a per-test basis". **The cause**: no suite's own need was on record. every case: 1 found by `grep -rn suite-bar-s`, 0 mended, 1 filed as S3407.
- **Taken**: `make expected-suites`. `step-sentence` writes what a suite's cases test, `step-estimate` counts what each must do, and a program multiplies by one table of rates. 94 of 94 suites have a sum; 64 are past
  their own bar, where a flat 5 s named 47, four of them wrongly. The groups of F535.T10 to T15 and the slow list are made from it.
- **Rejected**: an estimate by the builder who speeds a suite up, who has just seen its time; one of the six sizes of `expected-times.md` for a whole suite, each too wide to hold it to.
- **Rejected**: two agents of their own: the two that estimate steps read and reckon the same way, and a part in each file serves.
- **Rejected**: the sums kept in the file: a count raised by hand would leave the old sum beside it.
- **Measurements**: `measurements/2026-12-31/535-t21-expected/results.md`.
- **Reopens**: a suite said to be past its bar turns out, read by hand, to need the time it takes; or a new suite lands with no expected time.

## A guard's suite starts the launcher for its first cases and the guard itself for the rest (2026-12-31, 535 T10, `long_suite_split`)

- **Weighed**: a further attempt after 535 T09, not enough because left by plan (a step of a job cut into steps): it made a start of the launcher cheaper and left one at every case. **The cause**: a start is 0.29
  processor seconds where the guard is 0.007, and the four guard suites of the first group make some 60 to 150 of them; in the others a wait that runs out, a process for each file, a build no case asks.
- **Taken**: `guard_named`: the launcher asked once which program runs, after a suite's first cases, which stay real starts of it. `test-review-gate.sh` does so for each word it asks.
  Nine suites went from 291 processor seconds to 200, and `cases.tsv` decides every group of cases of the ten for F535.T11. Of the 200, 151 are in five suites whose cases mostly stay: starts of the gate's
  launcher (F535.T20), the review gate's asks (F535.T18) and what F535.T25 takes.
- **Rejected**: the shim keeping the answer for every suite unasked: a suite that tests the launcher, or moves its target, would test another program than it says, and forty suites would change unread. They are F535.T24's.
- **Rejected**: fewer builds in `karo-gate.20`: its refreshes are what it tests.
- **Measurements**: `measurements/2026-12-31/535-t10-first-group/results.md`.
- **Reopens**: a fault of the launcher, or of a guard under it, gets past the first cases of a suite that calls `guard_named`; or the ten suites' middle green runs add up to more than 870 s (a GUESS).

## The second group's guard suites ask the guard itself too, and a run that only waits goes beside the others (2027-01-01, 535 T12, `long_suite_split`)

- **Weighed**: a further attempt after 535 T10, not enough because left by plan (a step of a job cut into steps): it did the first group. **The cause**: the same start of the launcher at each case, in five of these
  suites; a corpus of 173 commands judged by 173 starts; and waits run out one after another, or for 3 s where the build's own line says at once that it waits.
- **Taken**: `guard_named` in the five; the corpus a Rust test; `parts.2`'s four runs that wait out a bound started together, each bound as long as it was; `karo-gate.18` ends a count when the build is seen waiting.
  The eight suites changed went from 134 processor seconds to 68 and from 161 s waited to 84. `cases.tsv` decides every group of cases of the nine for F535.T13.
- **Rejected**: shorter bounds in `parts.2`: a bound of 1 s turns red under load.
- **Rejected**: fewer refreshes in `karo-gate.16`, traced whole: each is what a case asks.
- **Measurements**: `measurements/2027-01-01/535-t12-second-group/results.md`.
- **Reopens**: a fault of the launcher, or of a guard under it, gets past the first cases of these suites; or the nine suites' middle green runs add up to more than 350 s (a GUESS).

## The second group's mapped cases are Rust tests, and its suites keep what only a run proves (2027-01-01, 535 T13, `long_suite_split`)

- **Weighed**: a further attempt after 535 T12, not enough because left by plan (a step of a job cut into steps): it mapped the cases in `cases.tsv` and moved none. **The cause**: each case of a decision started a shell, the guard and `jq`.
- **Taken**: every row marked `move` is out of `coordinator-hooks`, `guard-file-hooks`, `main-tree-hooks` and `no-poll-hooks`; the Rust rows they lacked are added; the suites still past their bar, and the five others, have their reason in `tests/hooks/slow-suites.txt`.
- **Rejected**: taking out the full-chain cases of `coordinator-hooks`: 535 T12's map marks them `stays`.
- **Measurements**: `measurements/2027-01-01/535-t13-second-group-cut/results.md`.
- **Reopens**: a fault that a moved case would have caught gets past the Rust tests, or the four suites' middle green runs add up to more than 12 s (a GUESS).

## A builder meets the refusal of a suite on no roster in `make builder-checks`, not first at promotion (2027-01-01, S3498, `suite_on_no_roster_refused`)

- **Weighed**: a further attempt after 496 T31, not enough because a case was left: the refusal ran in `make hooks-test` alone, which no
  builder runs, so S3448's `test-placed-cargo.sh` passed its hand-in and reddened check-5146. **The cause**: a scan that compiles nothing
  was asked at the landing tier only; `check pipe-race` was the same (r812, r813).
- **Taken**: `make builder-checks` asks `make hooks-orphans` and `check pipe-race` where a file under `tests/` or `scripts/` changed; the
  roster is written once, in `HOOKS_ROSTER_PATHS`.
- **Rejected**: asking only where a `tests/hooks/test-*.sh` is added: a name taken off the roster orphans a suite too, and the ask is
  under a second.
- **Rejected**: expanding the roster in the recipe of `builder-checks`: the builder-step reader takes every script path there for a step.
- **Taken**: a `pipe-race` red is shown and not counted where the tree or its base changed `pipe_race.rs`, as for the other quick checks: the
  build that answers may lack the mend, and the roster's red still counts.
- **Taken**: `check pipe-race` reads files git does not track yet: asked in the builder's tree it passed a pipe in a new, unadded suite (a run of
  2027-01-01).
- **Rejected**: `check tool-signals` and `check rust-tooling`, the other two scans of `make hooks-test` alone, asked here too: 1.4 to 4.6 s and
  1.7 to 3.2 s a run, for one red promotion each in the week to 2027-01-01 (check-5083, check-5131) that was theirs; S3530 weighs a narrower ask.
- **Measurements**: `measurements/2027-01-01/s3498-scans-at-hand-in/results.md`.
- **Reopens**: a promotion red by `suite-on-no-roster` or `pipe-race` for a change whose builder ran `make builder-checks`, or two red in a week by either scan left out.

## A promotion started again keeps the suites that had passed (2027-01-01, S3465, `pass_outlives_its_run`)

- **Weighed**: a first attempt at this trouble; 535 T03 (`green_kept_by_content`) mended a mark wrongly made, not what a right one drops. **The cause**: on
  `develop`'s older tools `hookrun.sh` kept no green at all, for its key did not name the tools, and a split suite was stamped only once all its
  shards had passed. check-5138, killed at 02:40Z, had passed 24 jobs, and check-5139 ran all 24 again over the same code.
- **Taken**: each job's pass is kept as it ends, by the suite's key, the programs that ran it and the tree.
- **Rejected**: the suite stamped on older tools: every other run reads that stamp, and it says nothing of the tools.
- **Rejected**: a pass shared between trees: a red seen only in the tier was hidden so (477 T84).
- **Rejected**: the kept passes dropped when a run ends: a red promotion run again over the same code would repeat them too.
- **Measurements**: `measurements/2027-01-01/s3465-passes-kept/results.md`.
- **Reopens**: a suite that stood on its pass and is red at validation on the same content and tools.

## The first group's mapped cases are Rust tests or asks of the deciding function, and every suite of it stays past its bar (2027-01-01, 535 T11, `long_suite_split`)

- **Weighed**: a further attempt after 535 T10, not enough because left by plan (a step of a job cut into steps): it mapped the cases in `cases.tsv` and moved none. **The cause**: a case of a decision started a shell, the guard and `jq`, or a build for a key.
- **Taken**: every row marked `move` is out of its suite; the Rust rows that were lacking are added; `karo-gate.13` asks the store's key and `karo-gate.8` the manifest reader. Each of the ten suites has its reason in `tests/hooks/slow-suites.txt`.
- **Rejected**: taking out the sections of `test-escalation-hooks.sh` that the map does not name: `cases.tsv` settles nothing for them.
- **Measurements**: `measurements/2027-01-01/535-t11-first-group-cut/results.md`.
- **Reopens**: a fault that a moved case would have caught gets past the tests, or the four guard suites' middle green runs add up to more than 78 s (a GUESS; 78.5 before, 69.6 after).

## Whoever takes a case out of a guard suite lowers the suite's count, and the plan of 535 names all its open work (2027-01-01, 535 T31, `long_suite_split`)

- **Weighed**: a first attempt at this trouble. **The cause**: 535 T21 said how a count is raised and not how it comes down, so 535 T11 and 535 T13 left ten suites with counts too high and bars too loose; and tasks filed
  by builders got no line in the plan.
- **Taken**: the words "A case taken out" in plan D7 of 535; the order of the work made again from 535 T21's sums. The 27 suites past their bars that no task takes, 1.3 h a day together, get no group of their own: S3458 names them to the GM.
- **Rejected**: two more groups for the 27: they would pass the 9 points for the least time a point.
- **Reopens**: a suite loses cases and keeps its count; or the feature ends with points to spare for a fourth group.

## The launcher's three dearest suites build no kept copy, and ask no build, for a case that turns on one decision (2027-01-01, 535 T22, `long_suite_split`)

- **Weighed**: a further attempt after S3276 and 535 T09, not enough because a case was left: S3276 cut launches of `.5` and `.6` and left the refreshes and the builds round one token decision, and T09 made a start cheaper, not fewer. **The cause**: a case of what a tree does beside a kept build first had one built, and a case of one token decision ran a whole build to ask it.
- **Taken**: `laid` lays a kept build as a refresh leaves it, and 11 refreshes of 36 stay in `karo-gate.6`; `token_of` asks the pool's own functions in `.5` and `.25`; tables are asked of the functions that hold them. Nine planted faults turned the moved cases red.
- **Rejected**: more shards: they move the work and take none out.
- **Rejected**: holding the three to their bars: the cases left each start, build or refresh something real. F535.T34 takes the number of starts and builds, F535.T32 the price of a start, and `tests/hooks/slow-suites.txt` says so at each.
- **Measurements**: `measurements/2027-01-01/535-t22-karo-gate/results.md`.
- **Reopens**: a fault of a kept build's form, or of a token decision, gets past the three suites, or their middle green runs add up to more than 300 s (a GUESS; 394 in the seven hours before).

## One landing serves every case it can, and the recipe of `hooks-test` looks its names up by the shell itself (2027-01-01, 535 T23, `long_suite_split`)

- **Weighed**: a further attempt after 535 T05 and 535 T06, not enough because the rule was too loose: they worked to one flat number, and by what their cases must do the three suites stood 6 to 9 times above. **The cause**: each question was asked by a
  whole landing, `make` or launch, and each of those started a program for what the shell can do itself.
- **Taken**: `land-tooling` lands files of different cases together, and a case that lands nothing leaves its fixture to the next; `land-tooling.sh` and the recipe start no `awk`, `cat`, `basename` or `tee` for their own small
  tables; `parts.3` reads a copy of the Makefile beside a launcher that does nothing, after its first run. No check is out. `parts.3` and `karo-guard` stay past their bars, with their reasons in `tests/hooks/slow-suites.txt`.
- **Rejected**: running cases side by side: a suite's expected time is divided by its parts, so it would hide the work and not take it away.
- **Rejected**: shorter waits in `karo-guard`: each shows that something does not happen past a limit, and a shorter one turns red under load.
- **Measurements**: `measurements/2027-01-01/535-t23-three-suites/results.md`.
- **Reopens**: a fault of a landing gets past a case that now shares its landing, or the middle green runs of `parts.3` and `land-tooling` add up to more than 200 s (a GUESS; 262 before).

## The other 35 guard suites ask the guard itself after their first cases (2027-01-01, 535 T24, `long_suite_split`)

- **Weighed**: a further attempt after 535 T10 and 535 T12, not enough because left by plan (a step of a job cut into steps): they gave `guard_named` to nine suites and left the rest to this task. **The cause**: the start of the
  launcher at every case, some 0.29 processor seconds where the guard is 0.007. every case: 35 found by `look.py`, 35 mended, 0 filed.
- **Taken**: `guard_named` in the 35, after the first cases of each, which stay real starts of the launcher; in `batching-hooks`, whose cases run in parts, the first turn starts it. The 35 went from 665 processor seconds to 223
  under `make suite-lines`, and no case is taken out.
- **Rejected**: a check that refuses a suite without `guard_named`: `look.py` counts them at the look, and a new suite's cost is asked by `make expected-suites`.
- **Rejected**: `guard_named` in `scratch-sweep-hooks` and the four suites of `guard-cases.sh`: the first tries the launcher, the four start it once or never.
- **Measurements**: `measurements/2027-01-01/535-t24-other-suites/results.md`.
- **Reopens**: a fault of the launcher, or of a guard under it, gets past the first cases of these suites; or the 35 suites' middle green runs add up to more than 350 s (a GUESS; 588 before).

## karo-gate.6 asks the library which build a tree runs, and starts the launcher where the launcher is the question (2027-01-01, 535 T34, `long_suite_split`)

- **Weighed**: a further attempt after 535 T22, not enough because left by plan (a step of a job cut into steps): it took out refreshes and left the starts. **The cause**: a case of which build a tree runs started the launcher to ask one function of `tool-source.sh`, and often started it again for its line.
- **Taken**: `role`, `nearest`, `matches` and `mine` in the suite ask `tools_which`, `tools_kept_any`, `tools_same` and `tools_command_same`; one start answers for its output, its line and its code. Starts through `lgate` went from 152 to 78. Seven planted faults turned moved cases red, one of them seen by no case before.
- **Rejected**: one start a section: the stamps, the setting and the order of the launcher's own asks are in no function, and only a start shows them.
- **Rejected**: the slot builds of `karo-gate.5` in this work: no function names the slot a build takes. F535.T36 takes them.
- **Measurements**: `measurements/2027-01-01/535-t34-karo-gate-starts/results.md`.
- **Reopens**: a fault in the order in which the launcher asks these functions gets past `karo-gate.6`, or the suite's places that start it pass 125 (a GUESS; 117 now, 190 before).

## What `make hooks-test` decides stands in functions that its suite asks with no make (2027-01-01, 535 T35, `long_suite_split`)

- **Weighed**: a further attempt after 535 T23, not enough because a case was left: it made each run of the recipe cheaper and left the sixty runs. **The cause**: the recipe's decisions stood in its text alone, so the only way to ask one was to run it.
- **Taken**: `tests/hooks/hooks-pick.sh` holds them (`tier_pick`, `suite_way`, `stamp_for`), the recipe calls them, and `parts.3` asks them on stamps it lays itself: 41 runs of make where 72 stood, one of each kind. A suite with no key gets one of its run's own, where all shared one.
- **Rejected**: the same functions in Rust: promotion compiles no tool, so the recipe would ask older tools a question they do not know.
- **Rejected**: the runs of `make done` beside the others: it hides work and takes none away (535 T23).
- **Measurements**: `measurements/2027-01-01/535-t35-recipe-functions/results.md`.
- **Reopens**: a fault of a pick or a stamp gets past `parts.3`, or its middle green run is above 110 s (a GUESS; 187 before).

## A launcher's start reads only the shell and the settings it asks something of (2027-01-01, 535 T32, `long_suite_split`)

- **Weighed**: a further attempt after 535 T09, not enough because a case was left: it cut the four dearest lines and traced no whole start. **The cause**: the launcher read a library whole for a function or two of it, and every table of a settings file for one.
- **Taken**: `tools_half` reads `tool-refresh.sh` and `tool-command.sh` when a start first asks one of their functions; `tables_once` puts together the one table asked for; a start makes no folder that stands and asks git for no branch.
  The gate's start costs 13 to 24 in a hundred less, the guard's, whose libraries are the same, 21 to 29. The 224 ms were mostly the machine's: one start cost 47 and 168 ms within minutes.
- **Rejected**: a built program that chooses the build: some 11 ms at most, and its fix would reach a session by a build where a script's reaches it by a file.
- **Rejected**: both halves left to any caller's first ask: a refresh outlives the folder its copy stands in, so it reads them at once.
- **Measurements**: `measurements/2027-01-01/535-t32-start/results.md`.
- **Reopens**: a launcher stops on a function it does not find, or a start costs over 8.5 times its program (a GUESS; 9.4 before).

## Every section of the first group's guard suites has its row, and ten of the twelve left unmapped are Rust tests (2027-01-01, 535 T30, `long_suite_split`)

- **Weighed**: a further attempt after 535 T11, not enough because a case was left: 535 T10's `cases.tsv` named no row for six sections of `test-escalation-hooks.sh` and one of `test-make-only-hooks.sh`, so T11 left them. **The cause**: each of their cases started a shell, the guard and `jq` for a decision that Rust tests mostly held already. every case: 7 found by a grep of the two suites' section titles, 7 mended, 0 filed.
- **Taken**: a map of the seven sections; 18 cases out; three Rust tests written or widened where the suite alone asked a thing; and the suites' counts in `tests/hooks/expected-suites.tsv` lowered by as many.
- **Rejected**: taking out all twelve rows: `owed-done` by its shim name and the form of a wake's `systemMessage` are proved only by a run.
- **Rejected**: calling either suite within its bar: both are still past it, and the timed runs do not tell the gain from the machine's load.
- **Measurements**: `measurements/2027-01-01/535-t30-unmapped-sections/results.md`.
- **Reopens**: a fault that a moved case would have caught gets past the Rust tests, or the two suites' middle green runs add up to more than 24 s (a GUESS; 24.8 from 535 T11's landing to this one).
