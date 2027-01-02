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

## The recipe of builder-checks and its suite start about half the programs they did (2027-01-01, S3760, `long_suite_refused`)

- **Weighed**: a further attempt after S3678 and S3748, not enough because a case was left: they ran the cases side by side and took decisions out of the recipe, and no one had looked at what one run of the recipe starts. **The cause**: `$(TOOLS_AT)` is a question to git, written in the recipe at each start of a script, 358 of the suite's 800 git calls; and each of 21 cases made its repository anew. every case: 6 found by the count of each start in `results.md` (the recipe, `builder-green.sh`, `meets-staging.sh`, the suite's two worlds, its stubs), 6 mended, 0 filed.
- **Taken**: the recipe reads where the tools stand once, keeps what it writes in one folder, reads a file of one line by the shell, and starts no process for a check that is not owed. The suite makes each world once and copies it. 4,385 programs became 2,478, 17.4 to 23.0 processor seconds 9.1 to 13.5, every check kept and two added.
- **Rejected**: `TOOLS_AT` answered once by make itself for every recipe: `rust/gate/crates/task_add/src/task_add/quick.rs` runs the lines of `make -n quick` in another tree, where a path written out would start this tree's tools.
- **Rejected**: the two scripts stubbed in the cases that are about them: those are the real runs S3678 kept.
- **Measurements**: `measurements/2027-01-01/s3760-fewer-starts/results.md`, `measurements/2027-01-01/s3760-fewer-starts/faults.md`.
- **Reopens**: `make builder-checks` refusing the suite with no case added to it.

## A suite is tied to the programs it started, each shard keeps its own record, and the launcher's suite runs in parts (2027-01-02, 534 T31, `read_when_green`)

- **Weighed**: a further attempt after 383 T28, not enough because a case was left: the record was dropped for nearly every suite once the launchers asked git which kept build answers, so 90 of 96 suites ran again for six lines (534 T25). **The cause**: the
  recorder could not tell a suite's reads from its tools' own, and was told what a launcher ran by the launcher.
- **Taken**: the launchers' own git is not logged under the recorder; the recorder itself notes each `karo-*` program that starts, and `tests/hooks/suite-ties.sh` gives its sources by the crates' manifests and the list of what the kept build compiled; a verb, a guard or a list not
  known holds the whole. The four files that work a tie out are in every record, so a tie mended makes each anew. Its settings have a second name, which a suite that clears `KARO_` leaves. What `cp` reads outside `scripts/` is a read.
- **Taken**: each shard keeps a record of its own and is held by itself, in a full run only. `test-karo-guard.sh` runs its ten runs of cases in four parts, each in a world of its own.
- **Rejected**: mending only the lost record: some 30 suites were then tied to no source of the guard that they test.
- **Rejected**: the 16 suites that clear `KARO_` each told to spare the recorder's names: the next one would lose it again, unseen.
- **Measurements**: `measurements/2027-01-02/534-t31-suites-by-use/results.md`.
- **Reopens**: a suite skipped although something it depends on had changed, as 383 T28's entry says; or an edit of one gate crate that runs more than 30 suites and shards.

## Four more long suites run their cases side by side, each in a world of its own (2027-01-02, F534.T38, `long_suite_split`)

- **Weighed**: a further attempt after F535.T22, F535.T34, F535.T35, F535.T36 and F534.T31, not enough because a case was left: the first four took starts out and left the cases in turn, and F534.T31 split `test-karo-guard.sh` alone. every case: 5 found by
  `make expected-suites READ="karo-gate.5 karo-gate.6 karo-hook parts.3 sync-with-main"`, the suites F534.T38 names, 4 mended, 1 filed as F534.T40.
- **Taken**: `test-karo-hook.sh`, `test-parts.3.sh`, `test-karo-gate.5.sh` and `test-karo-gate.6.sh` deal 8, 6, 9 and 8 cases into four parts by `run_parts`, with as many checks as before.
  In one `make builder-checks` they took 7.8, 10.4, 9.9 and 12.7 s; before, in one part under a trace, 26.0, 24.5, 22.7 and 53.1 s. The two are not a like comparison.
- **Measurements**: none saved; the figures are in this entry, and F534.T41 reads them by turns. Not settled: whether the split costs more processor time. Traced in one part after it, at higher loads, they took 46.9, 56.9, 92.3 and 51.7 s, three of them longer than before; each case now makes its own world. Processor time was not read.
- **Rejected**: new shard files: each is a suite of its own, which needs an expected time from agents that a builder cannot start.
- **Reopens**: one of the four red beside others and green alone, `make builder-checks` refusing one as past its bar, or F534.T41 reading more processor time than before.

## A case cannot lose its part's count of checks (2027-01-02, r843, `suites_in_parallel`)

- **Weighed**: a further attempt after S3746, not enough because a case was left: it made a dealing that lost a case red, and not a part whose count was lost. **The cause**: a case runs in its part's own shell, and
  `run_parts` named the count's file by `k` and `W` after the cases had run. Cases of `test-parts.3.sh` set `k`: 44 of its 123 checks went uncounted in four parts, and a red among them would have been green.
- **Taken**: `tests/hooks/parts.sh` holds the count's path and the case's name in names no case uses, and a part that leaves no count is red. Every suite that calls `run_parts` was run on it: none had a hidden red.
  The fixture of `test-parts.3.sh` also has a home of its own, with a stub self-test: a part's home is empty, which made promotion red (check-5340).
- **Rejected**: `local` names in each case of each suite: the next case would lose the count again.
- **Measurements**: none saved; the figures are in this entry.
- **Reopens**: a suite's printed total is below the number of its `ok` lines.

## The runs of sync-with-main's suite share one answer on which program runs, and a push's checks start no launcher (2027-01-02, F534.T40, `long_suite_split`)

- **Weighed**: a further attempt after 535 T04, 535 T18, S3709 and F534.T38, not enough because a case was left: 535 T18 and S3709 had each run name the program once, which left the suite's every run to find it anew, and a push's rows, started by Rust, each to launch.
  **The cause**: the launcher answers the same question, which build runs, each time it starts, at 82 processor milliseconds for 14 by the named program. every case: 3 found by a line trace of a push and of a sync-in and `git grep -lE '(review-gate|plan-gate|state-sync|sync-with-main)\.sh' -- tests/hooks`, 3 mended, 0 filed.
- **Taken**: `test-sync-with-main.sh` keeps one folder of asks for all its runs (`asks_shared`), and each topology's launcher is named there as it is copied. `named` in `rust/gate/crates/cohort/src/push.rs` has a row of `push-checks` run the program that the push's first ask named. `test-plan-gate.sh` keeps one folder too, as `test-state-sync.sh` does.
  A push in the suite starts the launcher once for 15 times, a sync-in never for twice. By turns in eight parts, at a load of 37 to 39, the suite took 91 and 79 processor seconds for 141 and 97, its 207 checks green each time; the old turns ran on the new push, so they already had its part of the gain.
- **Taken**: case_05's push, `sync_logged`'s sync-ins and each run over a launcher of the case's own still launch for themselves, so that a cold run stays tested.
- **Rejected**: a row that runs its own process's program wherever that is `karo-gate`: in a builder's tree the build is chosen by the command's area, and another area's may be the one edited.
- **Rejected**: fewer pushes and sync-ins: 535 T04 took out those that the Rust tests could hold.
- **Measurements**: none saved; the figures are in this entry.
- **Reopens**: a push's row is answered by another program than a launch would have run, or a fault of the launcher under a push or a sync-in gets past the cases that launch for themselves.
