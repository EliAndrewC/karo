## A suite picked for its guard's change in Rust runs once the tools hold the change, not before (2026-12-31, 535 T02, `own_hook_at_tier`)

- **Weighed**: a further attempt after 535 T01, not enough because it was left by plan: it narrowed the Makefile's reach and left the shared Rust modules to this task.
  **The cause**: promotion compiles no tool, so such a suite ran on the guard of before the change, which cannot show a fault of it, and then again by S2882.
- **Taken**: on tools older than the tree, `make hooks-changed` asks the pick with `KARO_OWN_RUST=text`: Rust counts only for a suite that reads the file. The others are put
  off, named in the run's output and owed as S2882's are. By a replay of 41 promotions 28.4 suites a run, from 39.7, the owed ones counted in; no red suite missed.
- **Taken**: a reader through any shared crate is seen; the pattern had left three crates out.
- **Rejected**: a shared module known by its crate, or by the items that changed: the first missed `gate-write-hooks` (red in check-5104), and the second cuts the same readers.
- **Rejected**: an option in place of the variable: the guard that answers at promotion is the older one, which would refuse it.
- **Measurements**: `measurements/2026-12-31/535-t02-put-off/results.md`.
- **Reopens**: a suite put off and never run, or red later than the first promotion whose tools held the change.

## A changed guard's suite is run by its builder again, for its own files alone, and one past its bar is named (2026-12-31, 535 T07, `long_suite_refused`)

- **Weighed**: a further attempt after 470 T09, S2277 and S2462 (`docs/process/GUARD_MESSAGE_TERSE/history.md`) and 451 T20's shards, not enough because nothing enforced the rule: `long_suite_split` was no gate,
  so 13 suites stood past 20 s at their fastest. **The cause**: nobody who makes a suite slower is told its time.
- **Taken**: `karo-guard suites`, the last step of `make builder-checks`: a suite is owed by its own files, its guard's script or its guard's own module alone, where S2462's run was owed by any change
  of a guard. One past its bar with the machine's load taken out is run again alone, once, and judged so. It names and
  refuses nothing. On reds alone it does no better than break even, 51 minutes a day waited against 58 spared at most; 535 T08 weighs its real cost first.
- **Rejected**: the first run judged by itself: 61% of the green runs past 20 s are of a suite that also ran within it.
- **Rejected**: every shard owed by `karo-gate.sh`: 28 other suites name it, and it alone made 102 of 190 minutes a day.
- **Rejected**: each first run past the bar run again, load and all: it doubled the wait.
- **Rejected**: a red counted where the suite ran on a kept guard older than the tree: it may ask for what no build here holds. It is shown.
- **Measurements**: `measurements/2026-12-31/535-t07-bar/results.md`.
- **Reopens**: builders waiting over 58 minutes a day for the step, the most that the repairs it can spare take.

## A suite changed with its guard waits for the tools too (2026-12-31, r805, `own_hook_at_tier`)

- **Weighed**: a further attempt after 535 T02, not enough because it put off only a suite picked for Rust alone, and counted the change from `develop`. **The cause**: the kept
  tools may lag `develop` itself. S3339 changed two guards and their suites; `develop` held them, and check-5120, on the tools of before it, picked both suites for another file and was red.
- **Taken**: on older tools, a picked `<name>-hooks.sh` whose suite file and whose guard's Rust both changed since the tools' own commit is put off and owed, as 535 T02's are.
- **Rejected**: every suite whose guard's Rust the tools lack: one whose suite file did not change still judges its scripts.
- **Rejected**: a shell script's suite put off the same way: it judges the tree's own script, whatever the tools.
- **Reopens**: a suite put off so and never run, or a guard's suite red on older tools for a wording that the tree has.

## No builder runs a changed guard's suite, and a slow one is named by nobody (2026-12-31, S3368, `long_suite_split`)

- **Weighed**: a further attempt after 535 T07, not enough because other: the reader of its builders' step refused it as no new step.
- **Taken**: the rule `long_suite_refused` and its code are taken out; promotion runs each changed guard's suite, as before. The reasons:
  `BUILDER_STEP_WEIGHED`, its entry of the same day.
- **Reopens**: what reopens that entry.

## A slow suite is timed line by line, its largest cause goes first, and each case taken out names the test that holds it (2026-12-31, 535 T04, `long_suite_split`)

- **Weighed**: a further attempt after 451 T20 and T21, not enough because other: they split suites, which leaves the work as much as it was, and a split of `sync-with-main` made no run
  shorter. Its middle green run was 184 s over the week and 478 s in the eleven hours to 2026-12-31T22:35Z. **The cause**: a slow reader of `names.toml` in
  every launch of the gate, which r804 mended the same day; and, this entry's, cases that ran a whole push, about 6 s under load, to ask what another case or a Rust test asks.
- **Taken**: the suite cut from 55 cases to 35 by a map, `cases.tsv`, whose form the suites after it follow; `make suite-lines`,
  which names the dearest cases, programs and lines of any suite.
- **Rejected**: a split of this suite, or more parts: turned down on 2026-11-20 by timing, and it removes no work.
- **Rejected**: waiting for the 20 s bar before this lands: what is left is in the push's own checks, a task of its own (F535.T18), and T05 waits on the script and the form.
- **Measurements**: `measurements/2026-12-31/535-t04-sync-with-main/results.md`.
- **Reopens**: a fault that a case taken out would have caught gets to `main`, or the suite's middle green run passes 120 s (a GUESS) again.

## A case that asks one decision of the launcher asks the function that makes it, not a whole launch (2026-12-31, S3276, `long_suite_split`)

- **Weighed**: a further attempt after 535 T04, not enough because left by plan (a step of a job cut into steps): it did `sync-with-main`, and these are the next two of the
  six. S1975 and S1933 shortened single waits here and left the launches. **The cause**: `test-karo-gate.5.sh` and `.6.sh` started a launch, some 50 processes, for each
  question, often two for one answer, and slept a fixed 1 to 3 s where a build was to be waiting.
- **Taken**: the cases of slots, tokens, paths and words call the bash function that decides, one launch answers for its output and its line, and a wait ends when the build is
  seen waiting. Each launcher keeps real launches, a row each in `cases.tsv`; no case went.
- **Rejected**: the decisions tested in Rust (535 FR-004): they are bash, in the launcher that builds the Rust.
- **Rejected**: the two shards split in more, tried and green on 2026-12-31: it removes no work, and 535 FR-006 rules it out.
- **Measurements**: `measurements/2026-12-31/s3276-karo-gate/results.md`.
- **Reopens**: a fault in how a launcher asks its library gets past the real launches that stay, or the dearer shard's middle green run passes 130 s (a GUESS).

## A suite asks the program it is not testing directly, and its fixture holds no more than its cases need (2026-12-31, 535 T05, `long_suite_split`)

- **Weighed**: a further attempt after 535 T04 and S3276, not enough because left by plan (a step of a job cut into steps): they did three suites of the six, and these are the other
  three. **The cause**: nearly all the seconds were starts of processes around what was tested: the gate's launcher, some 0.27 processor seconds a start, eight times a landing; fifteen stub
  guards in every `make hooks-test` of `parts.3`; and a search of every process of the machine, 116 times, in `karo-guard`.
- **Taken**: `land-tooling` runs its script beside a stand-in that starts the gate's kept build itself, one landing wholly real; `parts.3` holds eight stub guards; `karo-guard` reads a
  build's end from its lock and builds once for twelve commands. Twelve rows of cases went, each held by a case that stays or a Rust test that was there. `cases.tsv` maps all.
- **Rejected**: the decisions of `land-tooling` and `karo-guard` tested in Rust (535 FR-004): they are bash, as S3276 found of the gate's launcher.
- **Rejected**: the launcher made cheaper here: every hook and landing runs it, so it is a task of its own, F535.T20.
- **Measurements**: `measurements/2026-12-31/535-t05-three-suites/results.md`.
- **Reopens**: a fault of the launcher gets past `land-tooling`'s one real landing and the launcher's own suites, or the three middle green runs add up to more than 200 s (a GUESS).

## A launcher's start asks once, or not at all, what each start asked before (2026-12-31, 535 T09, `long_suite_split`)

- **Weighed**: a further attempt after 535 T05, not enough because left by plan (a step of a job cut into steps): it found the cost of a start and filed it as F535.T20. **The cause**: each
  start walked `names.toml` five times, read a library and started a refresh that another held, and read every gate crate's manifest, to run a program kept already.
- **Taken**: each of those asked once a call, or only by the step that reads it, in the launchers and not in each suite; and the other suites put in three groups, dearest first.
- **Rejected**: an answer kept in a file between calls: it has to be held against the tree at each call, which is most of the cost.
- **Rejected**: the launcher handed the program's path by each suite: it would test a start that no caller makes.
- **Measurements**: `measurements/2026-12-31/535-t09-order/results.md`.
- **Reopens**: a launcher runs a build that lacks an edit it was to hold, or a start takes more than 250 processor milliseconds at the least of ten (a GUESS).

## The two cases of parts.3 still to move ask the function that decides, and one keeps its run of `make` (2026-12-31, 535 T06, `long_suite_split`)

- **Weighed**: a further attempt after 535 T05, not enough because left by plan (a step of a job cut into steps): it mapped these two as `move` for this task. **The cause**: `tests/hooks/test-parts.3.sh` ran `make guard-messages` to ask which renderings `hookrun.sh --stored` takes.
- **Taken**: four runs ask `--stored` directly; the check of a dropped row went to its Rust test.
- **Rejected**: the fifth run the map counts asked so too: the recipe alone makes an unjudged suite no red (S2277), and that check would be lost.
- **Rejected**: the slow list's lines lowered: no run here was faster than them, under a load of 64 to 69.
- **Measurements**: `measurements/2026-12-31/535-t06-parts3/results.md`.
- **Reopens**: a fault in which renderings the recipe judges gets past `parts.3`, or in what `prune` drops gets past its Rust test.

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
