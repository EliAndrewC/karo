## The four suites cut by 535 T13 are counted again, and guard-file-hooks is past its bar (2027-01-01, 535 T28, `long_suite_split`)

- **Weighed**: a further attempt after 535 T13, not enough because a case was left: it moved cases to Rust and left `tests/hooks/expected-suites.tsv` counting them, so the four bars were read from old sums, three too large and one too small. **The cause**: the header of the counts said that one is only ever raised by hand, and a builder may start no agent, so a cut left its count. every case: 11 found by `make expected-suites` and the log of `tests/hooks/test-*.sh`, 4 mended, 7 filed as F535.T29 and F535.T38 (the six suites of 535 T11).
- **Taken**: the lines of the four written anew by `make expected-suites SUITE="<the four>"`. Should take, old sum to new, and least time of 535 T13: `coordinator-hooks` 0.38 to 0.15 s, 2.0 s; `guard-file-hooks` 0.52 to 0.21 s, 1.5 s;
  `main-tree-hooks` 0.24 to 0.08 s, 0.6 s; `no-poll-hooks` 0.17 to 0.26 s, 3.8 s. Only `guard-file-hooks` changes sides, and has its line in `tests/hooks/slow-suites.txt` again, to be worked on by F535.T39; `main-tree-hooks` stays off it.
  The header and the opening comment of `expected-suites.sh` say that who takes a case out lowers the count, as plan D7 does since 535 T31.
- **Rejected**: the old lines' counts of cases lowered by hand: the kinds of case changed too, and only the agents say what a kind needs.
- **Reopens**: a later cut of a suite lands and its lines still count the cases that went.

## The commit-msg suite has its expected time, and is within its bar (2027-01-01, 535 T29, `long_suite_split`)

- **Weighed**: a further attempt after 535 T21, not enough because a case was left: `tests/hooks/test-commit-msg.sh` came after its lines, with S3446. **The cause**: the builder of a new suite may start no agent, so a session has to ask for the estimate. every case: 1 found by `make expected-suites`, which lists each suite with no expected time, 1 mended.
- **Taken**: its five lines in `tests/hooks/expected-suites.tsv`, written by `make expected-suites SUITE=commit-msg`. It should take 0.74 s and its least green time was 1.5 s when filed and 0.8 s at the hand-in, so `tests/hooks/slow-suites.txt` needs no line for it.
- **Taken**: the header of `tests/hooks/expected-suites.sh` says who asks, and when: before the hand-in. The builder of a new suite reports `NOT met` and asks the session to run the estimate in the builder's tree.
- **Rejected**: lines written by the builder: whoever has seen the suite's time writes no count. A task filed for the lines, with the suite handed in before them: each new suite would land with no bar.
- **Reopens**: another new suite lands with no expected time.

## A builder runs a changed guard's suite again, each held to its own bar (2026-12-31, S3407, `long_suite_split`, `long_suite_refused`)

- **Weighed**: a further attempt after S3368, not enough because other: nothing then named a slow suite.
- **Taken**: on the GM's word, quoted in the step's row of `builder-steps.json`, the run of 535 T07 comes back. The flat bar of 20 s does not: a suite's
  bar comes from its expected time (535 plan D7), and the setting `suite-bar-s` stays out.
- **Rejected**: naming slow suites at promotion alone, with no builders' step: the GM decided on the builders' run.
- **Reopens**: the GM's word, or 535 T08's weighing of what the lone runs add to a builder's wait.

## The guard-file suite spells its calls itself and waits for no clock (2027-01-01, 535 T39, `long_suite_split`)

- **Weighed**: a further attempt after 535 T10, not enough because a case was left: it gave the suite `guard_named` after four cases, and left a start of `jq` for each call and six pauses. **The cause**: programs started where the shell can write the value, and a pause the guard does not need: it takes a file put in place in its mark's own tick for the command's.
- **Taken**: `js` in `tests/hooks/test-guard-file-hooks.sh` writes a JSON string in bash; `guard_named` stands after the first case; no `sleep`. 27 starts of `jq`, 7 of `basename` and 3 of the launcher are gone, no check is out, and the suite is off `tests/hooks/slow-suites.txt`: 0.9 s where its bar is 1.21 s. The same pause is out of `tests/hooks/test-gm-tree-hooks.sh`, the one other suite that had it. every case: 2 found by a grep for a `sleep` before the judged command in `tests/hooks/test-*.sh`, 2 mended, 0 filed.
- **Rejected**: `js` in `tests/hooks/seen.sh` for every suite: each suite's own work is its own task, and an edit of that file runs them all again.
- **Measurements**: `measurements/2027-01-01/535-t39-guard-file/results.md`.
- **Reopens**: the suite turns red by chance in `scripted`, or its least green run is above 1.2 s.

## A builder meets `check tool-signals` and `check rust-tooling` in `make builder-checks` too, each where a file it reads changed (2027-01-01, S3530, `suite_on_no_roster_refused`)

- **Weighed**: a further attempt after S3498, not enough because a case was left by choice: these two scans stayed in `make hooks-test`
  alone for their cost, and check-5083 and check-5131 were theirs. **The cause** of the cost: a lookbehind in `rust_tooling.rs` put a whole
  pattern on the backtracking engine, 64% of the run's instructions.
- **Taken**: the lookbehind is written without one, which about halves the CPU time, and `make builder-checks` asks each scan, beside its
  other quick checks, where the delta holds a file of a kind that scan reads.
- **Taken**: `rust-tooling` reads files git does not track yet, as `pipe-race` does: a builder asks before adding.
- **Rejected**: asking them of every run: a change of documents alone can turn neither red.
- **Rejected**: asking `tool-signals` only where a changed line names the usage log: the recipe would hold a second copy of the check's patterns.
- **Measurements**: `measurements/2027-01-01/s3530-scan-cost/results.md`.
- **Reopens**: a promotion red by `check-tool-signals` or `rust-tooling` for a change whose builder ran `make builder-checks`.

## The six suites cut by 535 T11 are counted again, and all six stay past their bars (2027-01-01, 535 T38, `long_suite_split`)

- **Weighed**: a further attempt after 535 T28, not enough because left by plan (a step of a job cut into steps): it counted the four suites of 535 T13 and filed these six. **The cause**: 535 T11 took cases out and left `tests/hooks/expected-suites.tsv` counting them, for the recount starts agents and a builder may not. every case: 6 found by `git log be3aad61ad9..HEAD -- tests/hooks/test-*.sh` and the Details of F535.T28, 6 mended, 0 filed.
- **Taken**: the lines of the six written anew by `make expected-suites SUITE="<the six>"`, which a session ran. Should take, old sum to new, and least green time: `context-cap-hooks` 0.38 to 0.16 s, 1.7 s; `escalation-hooks` 0.35 to 0.25 s, 2.6 s;
  `finished-run-hooks` 0.19 to 0.07 s, 4.2 s; `make-only-hooks` 1.02 to 0.75 s, 6.0 s; `karo-gate.13` 0.97 to 2.16 s, 24.6 s; `karo-gate.8` 0.63 to 2.05 s, 21 s. None changes sides, so each keeps its line in `tests/hooks/slow-suites.txt`.
  The two launcher suites have fewer cases and a larger sum: the agents now give their cases starts of the launcher and the shell where the old lines gave a decision.
- **Taken**: in `tests/hooks/slow-suites.txt` the reasons of `karo-gate.8` and `project-tools` name F535.T25 for what is left, where they named F535.T20, which is closed; those of `karo-gate.6` and `parts.3` say that F535.T32 and F535.T26 are done.
- **Rejected**: the larger sums of the two launcher suites put back by hand: whoever has seen the times writes no need (535 plan D7).
- **Reopens**: a later cut of a suite lands and its lines still count the cases that went.

## A builder's estimate of a suite is refused, and READ= gives one suite's bar with no agent (2027-01-01, 535 T40, `long_suite_split`)

- **Weighed**: a further attempt after 535 T29, not enough because nothing enforced the rule: it wrote that a builder asks the session, and 535 T39's builder typed `make expected-suites SUITE=guard-file-hooks` to read a bar; the suite's sum went from 0.21 to 0.42 s and was put back. **The cause**: the one form that took a suite's name was the estimate, and no target read one suite.
- **Taken**: `READ="<suite> ..."` prints the lines of those suites alone. `builder-confine` refuses a builder's `SUITE=`, and the script's own `ask`, and names `READ=`. Who asks decides, not the tree: the session still makes a new suite's estimate in the builder's tree. every case: 2 found by reading the target and its script, 2 mended, 0 filed.
- **Rejected**: a refusal in `expected-suites.sh` by the variable `CLAUDE_CODE_AGENT`: nothing shows that it tells a builder that a session started as its subagent, whom the guard knows by the brief.
- **Rejected**: `SUITE=` rewritten to `READ=`: a builder with a new suite would take the table for the estimate it asked for.
- **Reopens**: a builder needs the escape for an estimate that is no trial, or an estimate is refused to the session.

## A builder always runs the tests of the code it changed, and a dear run names the slow suites (2027-01-01, `long_suite_refused`)

- **Weighed**: a further attempt after 535 T07, S3368 and S3407, not enough because other: each weighed the run by what builders wait for it, and the step's look
  reopened whether it stays. The GM ruled on 2027-01-01, about 9:45 AM ET (F535's `request.md`).
- **Taken**: the run stays whatever it costs; tests for correctness are never left to a later stage. Builders waiting over 58 minutes a day names the slowest suites,
  by `measurements/2026-12-31/535-t07-bar/step.py`, as work for F535.
  Minutes later: "I would count changing a file that many guard tests share and then testing it on our stuff that seems fine for the builder to do, because testing it on everything that's affected really does seem more like completeness, and that is okay to run at promotion." So a shared file's other suites are completeness, promotion's, and a shared file owing none in the builder is no gap.
- **Rejected**: the step dropped or narrowed once dearer than the repairs it spares.
- **Reopens**: the GM's word alone.

## The third group's suites wait on what they wait for, ask one launcher where two share the function, and have every case mapped (2027-01-01, 535 T14, `long_suite_split`)

- **Weighed**: a further attempt after 535 T12 and 535 T24, not enough because left by plan (a step of a job cut into steps): they did the second group, and gave these guard suites `guard_named`. **The cause**: looks of 0.1 s and
  fixed sleeps in `idle-tests-hooks`; in the launcher suites, one decision asked through two launchers, by a whole refresh, or of eight events alike.
- **Taken**: `idle-tests-hooks` looks each 0.02 s with no program started; `karo-gate.21` asks the guard's launcher of a file and its directory alone; `karo-gate.23` asks `tools_target` where a target stands; `karo-gate.4` and
  `karo-hook` start fewer launchers, with no gain shown. `cases.tsv` decides every group of cases of the ten for F535.T15.
- **Rejected**: fewer refreshes in `karo-gate.4` and in the rest of `karo-gate.23`: each is what a case asks.
- **Rejected**: more trials, to show a gain in `karo-gate.4` and `karo-hook`: the task had used its minutes, and nothing turned on it.
- **Measurements**: `measurements/2027-01-01/535-t14-third-group/results.md`.
- **Reopens**: a put-back that only the guard's launcher misses gets past `karo-gate.21`, or the ten suites' middle green runs add up to more than 280 s (a GUESS; 293 before).

## `deps --check` no longer wants `affects.json` of the sync suite, which reads it no more (2027-01-01, F534.T24, `derivation_tested`)

- **Weighed**: a first attempt at this trouble, a file the check names after its suite stopped reading it; S1368 changed the floors, another trouble. **The cause**:
  535 T04 took out the one case of `test-sync-with-main.sh` that copied `.tooling/affects.json`, and the check runs at validation alone, which is off, so nobody was told.
- **Taken**: the name leaves `HELD_READS` in `deps/check.rs`; the derivation was right. That a copied file outside the index moves a key stays held by a test on a small tree.
- **Rejected**: another file in its place: the suite copies none from outside `scripts/` by that form now.
- **Reopens**: the sync suite copies a file of the real tree outside `scripts/` again.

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
