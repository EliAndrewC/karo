## The real tree asked by a check (2026-12-24, 491 T30)

- **Weighed**: the four tests that held the derivation to the real tree read every script in an unoptimized build, so each builder's run
  of the guard's tests paid for the size of the repository. Either make them faster or ask the same rules once a landing.
- **Taken**: in `derivation_tested`, `l7r-guard deps --check` as a step of `make static`, with a unit test of it on a small tree.
- **Rejected**: a scan inside the gate's `check tree-scans`, since no gate crate may depend on the guard. The test 523 T57 is about was not
  carried over: over a list of one guard its floor held nothing.
- **Reopens**: a derivation broken on `staging` that is met only at the landing, and costs more there than the tests did.

## A suite on no roster refused (2026-12-19, 496 T31; placed 2026-12-25, 528 T64)

- **Weighed**: three suites that no roster name ran, one with a failing case, seen on 2026-12-18. The case held to a
  rule 473 T03 had changed on 2026-12-01 (496 T31's plan section). Only a shard without its suite was
  refused. That every guard has a test is older (127 FR-015 and FR-016; the guide to writing a guard dates the ruling to 2026-08-24).
- **Weighed**: which decision owns it: this one, `CHECK_PROVEN_TO_FIRE`, `TESTS_WRITTEN_WITH_CODE` or `GATE_RUNS_WHOLE_SUITE`.
- **Taken**: `suite_on_no_roster_refused`, here: the roster is the list the skip picks from, so changing how it is made means weighing
  both. The summary was widened for it.
- **Rejected**: `CHECK_PROVEN_TO_FIRE`: it asks that a check be tried on a known fault, not that its test be run by the gate.
- **Rejected**: `TESTS_WRITTEN_WITH_CODE`: it says when a new test is written and first run.
- **Rejected**: `GATE_RUNS_WHOLE_SUITE`: it refuses a picked subset in place of the gate, not a suite the gate does not know.
- **Reopens**: a suite found that `make hooks-test` neither ran nor refused.

## A suite whose files moved keeps no green (2026-12-25, 524 T92)

- **Weighed**: a suite's green was kept at the key taken as the whole run started, so an edit made before the suite ran, then put back,
  left content green that no suite had run on. It was found while mending the area stamp's fault, which is what the task's line files
  (524 T92's plan section, "THE SAME CAUSE elsewhere").
- **Taken**: in `green_kept_by_content`, the key taken again once the suite is green. It costs one more derivation a job, 0.27 s
  (measured 2026-12-25, `time` of one call in a pool tree).
- **Rejected**: one check at the end of the run that takes back the greens it kept: a run killed before it would leave them standing, and
  taking one back could drop another tree's honest green of the same content.
- **Reopens**: the second derivation makes a full `make hooks-test` longer by more than 10% (a GUESS).

## A variable the run does not read is refused (2026-12-26, S1269)

- **Weighed**: a further attempt after 477 T182, not enough because it mended one name, `SUITE=`, and left every other passed over in silence.
  `make hooks-test HOOKS_ONLY=context-cap-hooks` was meant to run one suite. Make passes over a name no recipe reads, so all
  96 suites ran, 25 minutes (S1269's task line).
- **Taken**: `unread_variable_refused`: the target typed by itself takes only the names it reads, an escape (`*_OK`) and the lane's `L7R_`
  settings.
- **Rejected**: reading `HOOKS_ONLY=` as a second name for `SUITE=`: the next wrong name would run every suite again.
- **Rejected**: judging every name under another make too: that make's own variables reach this one, and are no mistake.
- **Reopens**: a run refused for a variable it was right to be given.

## A floor under what the shared helpers reach (2026-12-26, S1368, filed as 523 T57)

- **Weighed**: a further attempt after feature 172, not enough because a plain bug. What the floor counts over, and where it stands: the
  test found empty counted over one guard, since the guards had moved to Rust and left one hook file in `scripts/hooks/`.
- **Taken**: in `derivation_tested`, `deps --check` counts over every suite in `tests/hooks/`, a split one once, and asks for a share of them:
  75 in 100 for the most widely shared helper and 33 in 100 for `guardlog.sh`.
- **Rejected**: a count, which the retiring of a few suites would turn red; a list of the suites' names, a second roster to keep; `guardlog.sh`
  asked to reach nearly every suite, as it once did: a guard in Rust writes its log without it.
- **Reopens**: a floor red where the derivation is right.
- **Measurements**: suites reached, of 82, on 2026-12-26 by `deps --check` with each floor set to 101 for the count.
  - The most widely shared helper 74, `guardlog.sh` 37; with no helper followed, 3 and 2.

## The tier's run adds a suite that passed on older tools (2026-12-31, S2882, `own_hook_at_tier`)

- **Weighed**: a first attempt at this trouble in this rule. **The cause**: the suites the tier picks run on `develop`'s kept guard, so a guard changed in
  Rust was judged by its code of before the change.
- **Taken**: such a suite is picked once more when the tools hold the change, and no stamp skips it. The reasons, the figures and what was turned down:
  `CHECK_RUN_AT_LATEST_STAGE`, its entry of the same day.
- **Reopens**: what reopens that entry.

## A suite that has gone green is bounded by 5x the slowest of its last 20 green runs, 150 to 1200 s. (2026-12-31, S3299, `suites_in_parallel`)

- **Weighed**: a further attempt after 469 T09, not enough because the rule was too loose: one bound of 1200 s for every suite, so
  `test-karo-gate.23.sh`, 11.3 s when green, hung 20 minutes in check-5110 and in check-5111. **The cause**: `suite_bound` read no
  time of the suite it bounded.
- **Taken**: `keep_green` keeps each green run's seconds less its compiler waits, and `suite_bound` reads them; a job never green keeps
  1200 s, and a set `HOOKS_SUITE_TIMEOUT_S` wins, which is how a suite grown slower goes green again and raises its own bound.
- **Rejected**: bounding by the `.s` file: it is kept pass or fail, so a killed run leaves 1200 s there. A 120 s floor: it would have
  killed two green runs of 2026-12-30 (125 s and 126 s). Running a killed suite again at the shared bound: a hang would then hold 20 minutes still.
- **Measurements**: `measurements/2026-12-31/s3299-own-bound/results.md`.
- **Reopens**: a green suite killed at its own bound.

## The user-level self-test of hooks-test is bounded by its own green times, as a suite is (2026-12-31, S3331, `suites_in_parallel`)

- **Weighed**: a further attempt after S3299, not enough because a case was left: `scripts/make/hooks-test.mk` ran the self-test under
  `hookrun.sh --bound` with no job named, so it kept the shared 1200 s. No hang of it has been seen (2026-12-31). **The cause**:
  `keep_green` was reached only by a job under `tests/hooks`.
- **Taken**: `hookrun.sh --timed <gitdir> <job> <script>` bounds a script by `suite_bound` and keeps its green time; the recipe runs the
  self-test through it. It was the only other caller of `--bound` (`git grep`, 2026-12-31).
- **Rejected**: the timing written in the recipe: no suite case could run it.
- **Measurements**: `measurements/2026-12-31/s3331-self-test-bound/results.md`.
- **Reopens**: a green self-test killed at its own bound.

## The mark of a run on other code is made for the run's own tree and tools alone (2026-12-31, 535 T03, `green_kept_by_content`)

- **Weighed**: a first attempt at this trouble. **The cause**: the path in `KARO_SUITE_OTHER` was inherited by every copy of the launchers, a suite's
  scratch repository among them, whose gate then made it for the whole run, so `tests/hooks/hookrun.sh` kept no pass.
- **Taken**: the run records its tree and tools' directory in `KARO_SUITE_OTHER_OF`, and the launchers make the mark, through `tools_other`, for those alone.
- **Rejected**: dropping the variable in `test-karo-gate.6.sh` alone: any other suite's copy of the launchers would do the same.
- **Measurements**: `measurements/2026-12-31/535-t03-kept/results.md`.
- **Reopens**: a whole run over content that passed keeps no suite's green again.

## A suite that cannot read the tree's own Makefile is not chosen by it (2026-12-31, 535 T01, `own_hook_at_tier`)

- **Weighed**: a further attempt after 464 T74 and T79, not enough because the rule was too loose: they had the tier choose a suite by every shell file its key
  holds. A promotion then ran 38 suites on the average. **The cause**: the word `Makefile`, in a suite's code or in a library it runs under, held the suite to every
  piece of it and to each script a recipe names, though most such suites write a Makefile of their own.
- **Taken**: at the tier, the Makefile and what is reached through it alone count only for a suite that names the tree's own, or does what cannot be followed
  (`own/tree_root.rs` lists the forms). A file a suite names by the tree's root chooses it too. The key validation goes by is as it was.
  Over the same 41 runs the pick fell from 38.4 suites to 36.0, no red suite missed.
- **Rejected**: leaving out by what a suite read when last green: that record counts a file read in passing (535's plan, D1).
- **Rejected**: counting a suite as a reader only where it names the Makefile: the replay lost three suites that were truly red (check-5083, check-5107, check-5108).
- **Rejected**: narrowing which guards a shared Rust module chooses, which makes more of the picks (491 of 1,573 alone): 467 T38's rule stands in the plan, and 535 T02 weighs
  what is left.
- **Measurements**: `measurements/2026-12-31/535-t01-what-woke/results.md`.
- **Reopens**: a suite red for an edit of the Makefile, or of a script its recipes name, that the tier had left out.

## A suite that starts a make on the tree without naming the Makefile is held to it (2026-12-31, 535 T17, `own_hook_at_tier`)

- **Weighed**: a further attempt after 535 T01, not enough because a case was left: it asked whether a suite that reaches the name `Makefile` can read the tree's
  own, and `test-builder-brief-hooks.sh` runs `make -n -C "$R"` with no such name. **The cause**: a dependency is a name standing in the code, and make reads its
  file unnamed. Also a plain bug, since S3316: `names_in_tests` keeps the root as `root=$1; shift`, a form `own/tree_root.rs` did not know, so 12 suites
  counted as readers again.
- **Taken**: a suite with the word `make` that may read the tree's own Makefile holds it, in validation's key and at the tier (`runs_make`). A helper's first argument
  is followed under the name it is kept by. An edited piece picks 32 suites, from 42, `builder-brief-hooks.sh` among them.
- **Rejected**: only a make with `-C` on the root: `cd "$ROOT"` before it, or a helper given the root, does the same. The wider form costs one suite more, `no-poll-hooks.sh`.
- **Rejected**: the word `Makefile` written into that suite: the next suite of the form would be left out again.
- **Measurements**: `measurements/2026-12-31/535-t17-unnamed-make/results.md`.
- **Reopens**: a suite that runs the tree's make, red for an edited recipe and not picked.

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
