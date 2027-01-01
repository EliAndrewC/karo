## A test run's two ends ask of what moved alone (2026-12-28, S2373)

- **Weighed**: a further attempt after S2286 and S2320, not enough because other: S2286 kept what each source holds, and S2320 spared the end where
  nothing was built. Both left the questions themselves: git's ids of the whole tree at the end, the listing of the sources up to four times, and the
  libraries' texts at each run's start. One listing kept from the start for the end too, against one at each.
- **Taken**: `builder_checks_cheap_first` served and unchanged. The tree is listed once at the start and once at the end, and git is asked of the files
  whose time moved. Which libraries go back to the cache is asked again only where the task, the libraries compiled past the cache or their notes are new.
- **Measurements**: processor seconds, two runs of each side by turns, each figure the mean of five asks, by a build with these crates optimized, at a
  load of 55 to 79 on 22 cores, over a clone of the tree (2026-12-28). The end 1.24 and 1.42 to 0.24 and 0.26; the libraries at the start 0.94 and 1.30 to
  0.02; the times at the start, a file edited, 0.55 and 0.62 to 0.24 and 0.28. A tree's very first run, which has no record, takes 2.4 to 2.7 at its end for 1.4
  to 1.6: it has each file's id from git by its text.
- **Taken**: moved and not removed: the names of the task's own crates, of the libraries' figure above, are now read by the first build that asks, and not by a run that
  compiles nothing.
- **Rejected**: the start's listing used at the end: a file written during the run would be missing from the record, and compiled again.
- **Taken**: given up: a task that takes back its change of a crate keeps its own copy of that library until a new note of it, or the tree's next task.
- **Reopens**: 1 or more lines a run of `times-kept`, `times-back` and `shared-began` together in a day's event log (2.1 before), or a tree found testing a text that is gone.

## A prefix already red asked the red crates alone (2026-12-28, S2395)

- **Weighed**: a first attempt; 525 T02 made the order, and where the snapshot was red in a compiling check a prefix ran that check whole after a red
  quick one. That, against its red crates' own runs, against nothing at all.
- **Taken**: `promotion_cheap_first` changed: the red crates and suites alone, by the runs that a part of a red is searched with. The check is run whole
  where no such run answers the red, or the prefix lacks a red crate. A prefix whose quick checks pass is still run whole: its green moves `develop`.
- **Measurements**: check-4457's five prefixes took 9.9, 15.5, 11.3, 11.6 and 10.1 minutes in `rust-changed`, 58.4 in all. Its two red crates, run on
  `staging`'s tip beside those same prefixes, took 2.1, 6.1, 2.2, 0.6 and 3.0 with their compiling, 14.1 in all (the tier's `run` and `recheck` rows).
- **Rejected**: nothing asked: the search must know whether the snapshot's red is there, or it charges the wrong change.
- **Rejected**: the same for a prefix that a repair laid on it keeps from `develop`: whether it should reach `develop` is open (S2414).
- **Reopens**: a change put out by such a search that did not bring the red, or a red crates' run at half the whole check's minutes or above.

## The pick asks its patterns only of lines that can hold them (2026-12-28, S2374)

- **Weighed**: a further attempt after S2366, not enough because other: S2366 profiled a tree where many files had moved, so the lists hid what an ordinary
  edit pays, the reading of the changed crates.
- **Taken**: `builder_checks_cheap_first` served and unchanged. Six patterns were run over every line of the changed crates; a line's first word is now looked
  at first (`opens`, `rustc/kept/readers.rs`), and the same tests are picked.
- **Measurements**: 2026-12-28, callgrind on the build of develop's 1362c98ede, a change of the crates `checks`, `pace` and `rustc`: 2.02 of 3.69 G instructions
  in the patterns, 1.83 G of them in finding the `impl` and `trait` blocks. Of 73,362 lines that question is now asked of 107. From 12:34Z, when
  the build with S2366 stood, 35 picks took 2.6 processor seconds and 4.7 s of clock at the median,
  some of them by an older kept build. A filtered run of a crate takes 2.1 to 2.8 s less than a whole one (the event log, 5,392 runs).
- **Rejected**: no pick at all, for now: what it spares is near what it cost before this, and in `lane` it is 11 s or more. S2413 weighs it by crate.
- **Reopens**: the pick at 1.5 processor seconds or above at the median of a day's lines (a GUESS).

## A carried setting judged from the files that bear on it (2026-12-28, S2391)

- **Weighed**: a further attempt after S2202, S2288 and S1111, not enough because other: each left the settings of every file read where the changed files did
  not settle the list of old ones, and none counted how often. S1111's `Reopens` named the case: more than one builder's run in ten.
- **Taken**: `builder_checks_cheap_first` served and unchanged. A changed file's unmatched setting or line is followed to the files that could hold its other
  half, and only a change of the list itself reads all. A path is looked up in the sorted files, a directory by the files under it. A builder's
  `check:` lines hold `cpu`, so that a look no longer sets a full machine's clock against a sum of processor seconds.
- **Measurements**: measured 2026-12-28, 62 of the last 250 commits that touch the tooling met the whole reading, one for a changed line and the rest for new or moved
  settings, and 2 changed the list. It was 3.75 of the 6.7 G instructions of a run over S1990's change. In an unoptimized build at a load of 56 to 73, 18.25
  processor seconds for the whole reading, 0.33 to 2.4 for the following, over 16 of the 126 files that met it. The optimized build was not timed after it.
- **Rejected**: the old lines rewritten to where their settings now stand: the list only shrinks, and each later move would owe it again.
- **Rejected**: a file searched for the bare name: a line is of an `N`, which 2,224 of 2,441 files hold. The name must stand where it is set.
- **Rejected**: the row's `should` raised to what the check takes: it is a sum of what the work needs.
- **Reopens**: the ninth tenth of a day's runs at twice the median run or above, each run's `cpu` over that of its own `check:md-size`, a median `cpu` of 2 or
  above (both a GUESS), or a promotion red on a setting that a green check of its builder passed over.

## A crate whose green stands is not picked for (2026-12-29, S2898)

- **Weighed**: a further attempt after S156, S2225, S2286, S2320, S2366 and S2374, not enough because other: each made the pick cheaper or hid it
  beside other work, and none asked whether it was owed. A filtered green is kept by its words, which only the pick can say, so a run over documents alone scanned the crates to learn that it owed
  nothing. S2286's sparing of the second pick was a plain bug: a file that the tests of a crate below declare they read counted as read by each crate above.
- **Taken**: `builder_checks_cheap_first` served and unchanged. A green is kept by the crate's test key and the commit its change is taken from
  too (`rust-checks/reached-<crate>`), and asked before the scan. Where every crate's stands the run ends there. A file the
  checks beside it wrote calls for a second pick only where a crate's own test key reads it. The key finds a file's crate by the file's folders.
- **Measurements**: measured 2026-12-29 (the event log's lines, a day to 17:00Z): 642 runs of `make builder-checks` picked, for 35.9 min; 300 of them built and tested
  nothing (16.1 min), and 93 picked twice (8.9 min, a median 4.1 to 5.2 s against 1.9 to 2.0). The parts of one pick of `rustc`, optimized, at a load of about
  20: the change 0.03 s, the tree read 0.24, the greens asked 0.19 (0.36 before the look-up by folders), the scan 0.67.
- **Rejected**: the kept green by the crate's test key alone: the same code can be another change, whose tests were not run.
- **Rejected**: fewer readings of the tree (`green-tree`, 17.6 min in a night): the first is what each check compares by, the next follows a file the
  checks wrote, and the last shows that nothing moved while they ran. Each answers another question.
- **Reopens**: a test red at promotion that a builder's run had passed over by such a green, or one run in twenty (a GUESS) still picking twice.

## A builder's quick checks run together (2026-12-29, S2905)

- **Weighed**: a further attempt after S156, not enough because other: it put the test run's reading beside the checks and left them in a row. 497 T36
  had turned down running them side by side: their lines would come out of order, and they were seconds together.
- **Taken**: `builder_checks_cheap_first` changed. The ask of `staging`, the format's question (S2904: it writes no file now) and the four checks start at once, the words of each held and printed in one order.
  The look for a file no `mod` line names goes before the wait for them.
- **Measurements**: measured 2026-12-29: over 419 runs the checks took a median 7.3 s in a row, the longest alone 4.4. The recipe with no `CRATE=`, old and
  new by turns: 5.1 against 4.3 s over 10 pairs at a load of 48 to 69 (BETTER), 3.0 against 2.7 over 12 at a load near 20 (CANNOT TELL).
- **Rejected**: the hand-in's lists beside its ledger rows: 184 `refs.json` name the ledger's files.
- **Reopens**: a check of these that writes a file another judges, or the span at 1.25 times the longest check or above (a GUESS).

## The opening of `make builder-checks` runs side by side (2026-12-29, S2900)

- **Weighed**: a further attempt after S2225, S2286 and S2905, not enough because other: S2225 asked once which build answers, S2286 read the tree once, and
  S2905 started the checks together, each leaving what every check is handed in a row before them.
- **Taken**: `builder_checks_cheap_first` served and unchanged. The two asks which build answers and the first reading of the tree start at once.
- **Measurements**: that opening alone, 25 times each way by turns at a load of 40 to 46 on 22 cores: a median 0.93 s to 0.47.
- **Rejected**: the step lines and the kept output written after the run has answered: 0.1 s, and a stopped run would lose them.
- **Rejected**: the last reading of the tree left out: it alone shows that nothing moved while the checks read.
- **Reopens**: a median of 0.6 s (GUESS) or above from the end of `run-start` to the start of `base` over a day's runs.

## The pick left out for crates whose whole tests are short, turned down (2026-12-29, S2413)

- **Weighed**: a further attempt after S2366, S2374 and S2898, not enough because other: S2374 left the pick near what it spares, by its length alone, and
  asked for it to be weighed by crate. A crate whose kept whole test time is below the pick's run whole with no pick; what each source says kept by its content.
- **Taken**: neither, `builder_checks_cheap_first` served and unchanged. The pick runs beside the checks that compile nothing, so what it costs a builder is its
  end past theirs, not its length.
- **Measurements**: the event log's lines of 2026-12-29 to 20:57Z, 292 runs with a pick. It ended before the last check in 242 of them, and all 292 waited
  1.7 min for it. The 113 since 18:30Z, when the build with S2898 stood: a median 0.93 s and 0.81 processor seconds (4.7 and 2.6 on 2026-12-28).
  Each crate's whole time taken as the median of its last 40 whole runs, every crate named was shorter than the pick in 15 of 114 runs: these waited 0.1 min
  for it in all. The filters saved 4.4 min of tests by the clock over 115 runs, a median 0.7 s and a ninth tenth of 10.1.
- **Rejected**: the pick left out by crate: it would spare the scan alone, as the change and the crate's key are read to ask for a standing green, and would
  need each crate's whole time kept and right under any load.
- **Rejected**: each source's words kept by its content: S2366 keeps them, for all trees where many files moved.
- **Reopens**: the pick ending 1 s or more after the last check in one run in five over a day (27 of 292 today; the share a GUESS).

## What a builder's pick is held to: the crates it was given (2026-12-30, S3024, `builder_checks_cheap_first`)

- **Weighed**: a further attempt after S2413, not enough because other: its figure `unbroken` counted reds that its rule never set out to catch. All
  six repairs from r774 to r788 with a red Rust test were of a crate the builder's run was not given, none of a test dropped inside a crate that was.
  **The cause**: the crates tested are those the builder names, and nothing tells of a test in another crate.
- **Taken**: `builder_checks_cheap_first` served and unchanged. S2413's figure counts crates the run was given alone. `scripts/gates/builder-green.sh` and
  `scripts/gates/last-run.sh` name their own tests and the command, as the recipe of `make builder-checks` does since S862. The cause is left
  standing: `CHECK_RUN_AT_LATEST_STAGE.dependents_at_validation` leaves those crates to later on purpose.
- **Rejected**: testing each crate that declares a moved file, or is built on a changed one: turned down by S862, S1577 and 516 T03 on their cost.
- **Rejected**: the crates of these two scripts tested by the run itself: one red seen (r774), where some 30 task commits a week change either script.
- **Reopens**: a promotion red on a test of a crate the builder's run was given and did not pick; or a second red for a change to either script
  whose builder ran none of the tests its head names.

## Promotion's checks that can compile start at once, after the quick ones (2027-01-01, 537 T09, `promotion_cheap_first`)

- **Weighed**: a first attempt at this trouble: the shortest-first order of the long checks made each wait for the one before. **The cause**: the
  order was written for the quick ones, whose red spares the rest; a long one's red spares nothing.
- **Taken**: the quick ones keep their order and their place. The reasons, the figures and what was turned down:
  `CHECK_RUN_AT_LATEST_STAGE`, its entry of the same day.
- **Reopens**: what reopens that entry.

## Each list a builder's citation check needs is read and told once (2026-12-31, S2608, `builder_checks_cheap_first`)

- **Weighed**: a further attempt after S2288, S1111, S2391 and S2897, not enough because other: each cut which files and decisions are read, none
  what one costs, and their line of 1 processor second moves with the machine: the median was 0.97 on 2026-12-30 and 1.58 the day after, when
  `check:md-size`, which nobody changed, went from 0.15 to 0.22. **The cause**: each reader of the check asks for itself, and a figure in bare
  seconds hides what that adds.
- **Taken**: `builder_checks_cheap_first` served and unchanged. Git is asked for the tree's files once in a hold (`with_tracked`), and each test
  file is read once a run, not for each decision citing its code (`Stood`). The patterns of a refusal and of a suite's case are asked only of a
  line holding a word they need. A stored list is parsed again only where it differs, and cut into lines only where it names a crate of the changed
  tests. The new figure is the step's `cpu` over that of `md-size` in the same runs.
- **Rejected**: a decision's own files left unread where the change adds or deletes a file: an integrate repair's hand-in writes no list, so a
  `names` gone stale by it would first be met at promotion.
- **Rejected**: fewer threads than `each`'s eight: held to two or four processors the check took no less processor time.
- **Measurements**: `measurements/2026-12-31/s2608-process-idents-cpu/results.md`.
- **Reopens**: the step at 6 times `md-size` or above at the median of a look (a GUESS), or a promotion red on a problem that a green check of
  its builder had passed.

## `make builder-checks` asks the hand-in's own questions, and a hand-in tells every refusal at once (2027-01-01, S3518, `builder_checks_cheap_first`)

- **Weighed**: a further attempt after S2219, not enough because a case was left: a missing green, `GUARD=`, the `Missed by:` line and a
  fault in the files were met only at the hand-in, one at a time.
- **Taken**: `builder_checks_cheap_first` served and unchanged. The hand-in's questions of the tree are asked among the checks that compile
  nothing; `unready` joins every refusal, and a first-pass refusal carries the tick's.
- **Rejected**: a dry run of the whole hand-in inside the checks: it applies the work onto the base and writes the tick.
- **Reopens**: a builder refused again for a question these asks cover.

## Going on to the tests where a citation alone is missing, turned down (2027-01-01, S3592, `builder_checks_cheap_first`)

- **Weighed**: a further attempt after S2765, not enough because a case was left: its word at the end of `make rust-test` reaches 27 of 64 such stops.
  **The cause**: a test is written before the rule it asserts is named, and the check is the first to ask in a session that ran no `make rust-test` since.
- **Taken**: neither built nor changed, `builder_checks_cheap_first` served as it stands. Of 49 stops on citations alone in 37 hours, the next test run was
  green after 31, where going on spares no call, and red after 9: at most 9 calls of some 16 s in 2,015 runs.
- **Rejected**: an exit of its own for `process-idents` and a red held to the end of the run: a second way through the recipe for 2.5 min in 37 hours,
  and the one exception to the GM's order of 497 T36 that what is quick comes first.
- **Measurements**: `measurements/2027-01-01/s3592-go-on/results.md`.
- **Reopens**: the next test run red after half of such stops or more, or 1 run in 10 stopped on citations alone (both a GUESS).
