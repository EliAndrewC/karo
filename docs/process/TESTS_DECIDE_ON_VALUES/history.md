## Waits and worlds taken out of 26 of the 122 slow tests, and the flow tests listed (2026-12-31, S3322, `slow_test_rewritten`)

- **Weighed**: a further attempt after S3073, not enough because it was left by plan: it took `lane_tier`'s tests, and the 122 that S1638 counted stood in
  31 other crates. **The cause**: a wait or a size written for real use stood in the code, so its test slept or read as long (`spec_cycle`, `model_trial`,
  `static_runs_hooks`, `listed`), or a rule was tried by a whole check for each of its rows (`builder_steps`).
- **Taken**: `slow_test_rewritten`, unchanged. The wait or the step is handed in, the rows of a rule go to the rule, and the git in memory learned
  `fast-import` and `show -z`, each held to the real git in its `e2e` scripts.
- **Taken**: the 17 tests of `lane_flow` are listed and kept, as 491 T27 and T28 did: `FLOW_TEST_EXTENDED_WITH_LANE.steps_run_for_real` asks for real git there.
- **Rejected**: the git in memory under the flow tests: they are there to show what real git does with the lane's steps.
- **Rejected**: calling the listed 122 done: 67 are not rewritten and 12 were read by processor time alone; S3350 takes both.
- **Measurements**: `measurements/2026-12-31/s3322-slow-tests/results.md` - what became of each test; no saving is measured.
- **Reopens**: over 8 of the 26 at 100 ms or more, each the least of three alone at a quiet hour, or a fault that one of them would have caught in its old form.

## A slow test is timed with the machine's load taken out (2026-12-31, F536.T01, 536 T01, `slow_new_test_named`, `slow_test_rewritten`)

- **Weighed**: a further attempt after S1638, not enough because a case was left: its times were read beside other work, a first one of 1 s was taken as it
  stood, a test of an `e2e` module was passed over, and a moved or altered test was told by its name alone. Before it 491 T24 set the bars in writing, and nothing enforced the rule. **The
  cause**: whoever writes a test is shown the time of the test and the machine together. A ratio from a fixed loop, or from the machine's load average.
- **Taken**: the loop, timed just before and just after each run alone; the larger of the two over its least time divides the test's. The least is learned, by
  processor and build: at a load of 28 the least of 50 loops was 21.8 ms where the machine can do 14.1, so a few loops cannot tell it.
- **Taken**: the run's own processor seconds, at the speed the loops met, as a floor under the calm time. Without it the check erred too far: a new test of 0.8 s at a load of 47 to 98 read a quarter
  of the truth and was refused in none of 22 runs, where the check before it refused it; with it, in 14 of 21 at 42 to 64. Turned down in its place: the mean of the two loops and the median of the runs, which only move the error.
- **Taken**: a test is the change's by its own lines. One moved, between crates too, is nobody's; a copy whose first stands is new; one altered is named and not refused until 536 T04 has a list to hold it to.
- **Taken**: `make test-times` uses the same timer, so its own cost of a run's namespaces, once measured and taken off, is out of it.
- **Rejected**: the load average: it says nothing of the moment at which the test ran.
- **Rejected**: a least time written in the code: it holds for one machine and one compiler.
- **Measurements**: `measurements/2026-12-31/f536-t01-calm-time/results.md`.
- **Reopens**: over a quarter of the tests told of at 100 ms let by because the machine was too busy; or two sound tests refused in a week; or, of the tests that calm-count.py lists as brought under the refusal by the load taken out, ten taken evenly (all where fewer), two or more that take 500 ms or more by make test-times at a load it tells as 3 or less: the refusal then fires too seldom, which the quarter cannot show.

## The two notes that asked for a slow new test to be named are met (2026-12-31, S3370, `slow_new_test_named`)

- **Weighed**: a further attempt after S1638, not enough because a case was left: it built what the notes ask and did not say so here.
- **Taken**: no rule changes. Answers RN-195 with `slow_new_test_named`. Answers RN-223 with `slow_new_test_named`.
- **Reopens**: as S1638's entry says.

## No test starts its own test program as one of our tools (2026-12-31, S3423, `no_process_started`)

- **Weighed**: a further attempt after S3351, not enough because a case was left: it held back the running program in `task_tree` alone, where the chain of
  2026-12-31 began. S2348 stopped a described world at a program it does not know, which a child started by its whole path passes. **The cause**: code that
  starts the program it runs in took its path bare, and in a test that is the test binary, which reads the words given it as names of tests.
- **Taken**: one function, `karo_os::own_program`, which gives a test binary nothing to start; every place that starts the running program asks it.
- **Taken**: the scan `own-program` of `check tree-scans` refuses a bare read of that path outside a test, with a listed row for each that only looks at it.
- **Taken**: a bound of 512 processes and threads on one run of tests, by `prlimit` in the run's own namespaces, where the kernel counts that run alone. A
  chain of another cause then fails in its own run. The most a run was seen to hold is 242.
- **Rejected**: the scan asking only whether the path is started: that is often settled two crates from where it is read.
- **Rejected**: a bound on a run's memory: the kernel has none for a group of processes that an ordinary user may set here.
- **Measurements**: `measurements/2026-12-31/s3423-own-copies/results.md`.
- **Reopens**: over 60 copies of one test program at once, or a sound run refused a process for the bound.

## Git is not started for what its own files say or what it has answered already (2026-12-31, S3425, `cheaper_form_sought`)

- **Weighed**: a further attempt after S3400, not enough because a case was left: it mended the five callers that asked most, and 48,753 starts stood a little in each of many places. **The cause**: each caller asks git by itself, and the one place they all pass started it every time.
- **Taken**: that place asks `rust/guard/shared/os/src/known.rs` first. A ref's commit and a linked tree's places are read from git's files at every ask; a question of whole ids, or of a ref put as the id it stands at, is answered once a process. lane_flow's 222 tests, unchanged, start git 34,779 times, 29% fewer. No gain in time is shown: the machine was too busy, and S3450 times it.
- **Rejected**: one `git cat-file` kept for a whole hand-in: a process that outlives its question, which `objects.rs` keeps to a ranking's length; the kept answers took the repeats without it.
- **Rejected**: a ref that is not born, an unclear short name, or `HEAD^` worked out from the files: git has words of its own for them.
- **Measurements**: `measurements/2026-12-31/s3425-known-answers/results.md`.
- **Reopens**: an answer of `known.rs` that git would not have given; or refs kept in another form than files, which it leaves to git, so that the starts come back.

## A sweep over every guard file asks the lists, and the whole commands are tried on one file of each kind (2026-12-31, 538 T19, `slow_test_rewritten`)

- **Weighed**: a further attempt after S3322, not enough because a case was left: it took the tests added from 2026-12-28 on, and these of `command_rules` are
  older. **The cause**: a table tried as its whole product, every guard file by every form of a write, and git reading the whole tree for untracked files.
- **Taken**: `slow_test_rewritten`, unchanged. Every guard file is asked of the pattern and the names that the guard judges by; the four forms are run on the
  first file of each set of names. Every form of a write is tried on two files and every file by seven ways, in place of 798 pairs.
- **Taken**: the recorded commands are asked of the function that reads the longest wait, and a repository of ten commits is made by one `fast-import`.
- **Rejected**: the git in memory under the README tests of `by_merge`: it does not know `@{upstream}` or a stream of many commits, so it would be taught first.
- **Measurements**: `measurements/2026-12-31/f538-t19-command-rules/results.md` - some 53 to 41 processor seconds a run; the clock not settled.
- **Reopens**: the crate's coverage tests above 15 s alone at a load under 66, or a write of a guard file let through that the whole product would have shown.

## A test of a long log uses one only as long as its faults need (2026-12-31, F538.T18, `slow_test_rewritten`)

- **Weighed**: a further attempt after S3322, not enough because a case was left: it took the tests added from 2026-12-28, and this one is older. **The cause**: the log of
  `a_poll_on_a_long_log_reads_what_was_added_and_keeps_little` had 600 rounds, and `needed` goes through the kept lines at every 256 added, so its time grew with the square of them.
- **Taken**: 60 rounds, some 1,900 lines. Both faults it names, put into `seen.rs`, still turn it red. The crate's coverage tests went from 12 to 14 s to 1.4 s, started directly.
- **Rejected**: `needed` asked less often: the live log keeps under one line in a hundred, so nothing is slow there, and the wait would hold more memory.
- **Measurements**: `measurements/2026-12-31/f538-t18-lane-watch/results.md`.
- **Reopens**: a wait that reads its whole log at a poll, or keeps it, with this test green; or the crate's coverage run above 14 processor seconds in the median.

## A batch's whole run stands once on the real git, its other roads on the git in memory (2027-01-01, 538 T17, `slow_test_rewritten`)

- **Weighed**: a further attempt after S2346, not enough because a case was left: it gave `lane_batch` the git in memory and left `lane_snapshot` the real one
  for all that the two share. **The cause**: the cap of five tests on the real git had seven roads of a batch folded into one test, run one after another.
- **Taken**: `slow_test_rewritten`, unchanged. `placed` shows one batch whole on real git and `make`. The six other roads are each a test in `batches.rs`, on the
  ground that `lane_batch` already gave them; no assertion is dropped.
- **Rejected**: the seven split on the real git: past the cap, and the same programs started. `stream` and `fixup` moved too: each shows what git
  alone does, and the longest is now 0.9 s.
- **Measurements**: `measurements/2027-01-01/f538-t17-lane-snapshot/results.md` - the slowest test 3.2 to 0.9 s; the coverage clock not read.
- **Reopens**: the crate's coverage tests above 15 s alone at a load under 66, or a fault in one of the six roads that real git shows and the git in memory hides.

## What the index holds and what a commit lacks are asked of git once too (2027-01-01, S3450, `cheaper_form_sought`)

- **Weighed**: a further attempt after S3425, not enough because a case was left: nobody had said which of its 34,779 starts bring a new answer. A trace of every start with its answer says 30,602 of 34,647 do, or change the repository. **The cause**: each caller asks git by itself, and the one place they all pass knew only some forms of question.
- **Taken**: `rust/guard/shared/os/src/known.rs` keeps an answer about the index as of the sum git writes at its end, read at every ask; more forms of what commits hold; and that a commit lacks a path, for the same words alone. 32,682 starts, 6% fewer.
- **Taken**: the timing S3425 owed, from the gate's log: S3400 and S3425 took 70 of 301 processor seconds a run.
- **Rejected**: keeping `git status` or `for-each-ref`: nothing git writes says that no file, or no ref under a name, has moved.
- **Rejected**: keeping a path missing from an id's commit as `cat-file --batch` tells it: it says the same of a commit that may yet come.
- **Rejected**: a main checkout's `--git-common-dir` read from the files too: 39 starts a run.
- **Measurements**: `measurements/2027-01-01/s3450-repeated-answers/results.md`.
- **Reopens**: an answer of `known.rs` that git would not have given; or the starts above 34,000 with no tests added.

## A test that asks a whole log at each line has two rounds of it (2027-01-01, F538.T25, `slow_test_rewritten`)

- **Weighed**: a further attempt after F538.T18, not enough because a case was left by plan: it mended the one test that held the crate's time and filed two near the bar.
  **The cause**: `the_lines_kept_answer_as_the_whole_log_does` asks every question of the whole log at each line, so its time grows with the square of the rounds, and it had three.
- **Taken**: two rounds. Of 18 faults put into `needed`, the same twelve turn it red over two rounds as over three.
- **Taken**: `a_priority_s_wait_is_explained_by_something_in_motion_or_a_task_still_open` is left and listed: 46 ms, its 101 having been read at a load of 35.
- **Rejected**: one round: a dropped snapshot of the tier then passes.
- **Measurements**: `measurements/2027-01-01/f538-t25-lane-watch/results.md`.
- **Reopens**: more than one test of the crate over 100 ms by `make test-times`, or a line `needed` drops too early that a third round would have shown.

## A path missing from a commit that is seen to stand is kept, and two checks of a filing share one scan (2027-01-01, S3495, `cheaper_form_sought`)

- **Weighed**: a further attempt after S3450, not enough because a case was left: it counted 2,317 repeats and named 489 that could go. **The cause**: `git cat-file --batch` says the same of a path that a commit lacks and of a commit not there yet, so no such answer was kept; and two readers of one tree each looked for its new files.
- **Taken**: the commit's own file under `objects/` is looked for before git is asked and after, and the answer is kept where it stood both times (226 repeats in the S3450 trace). `md_size::cli`, and the line bar with the audit register at a filing (`stopping`), each ask inside one `untracked::held`, since they only read. lane_flow's 222 tests, unchanged, start git 32,456 times in one run, where two runs before gave 32,682 and 32,705 (the gate's log).
- **Rejected**: the hand-in's two askings of `git status` in `committed.rs`, `unmarked` and `written`: the plan's roll-over, the ledger's rows and the makefile's page are written between them, so the second is what stages them.
- **Rejected**: looking for the commit in a pack too: an index of a pack to read, for commits that are seldom new.
- **Measurements**: `measurements/2027-01-01/s3450-repeated-answers/results.md`.
- **Reopens**: a path said to be missing that a commit holds; or a check inside one of the two holds that comes to write a file.

## Whole hand-ins leave the real git, and a second thread asks it nothing (2027-01-01, S2500, `real_git_tests_kept_few`)

- **Weighed**: a further attempt after S2313, not enough because a case was left: eight tests still ran a whole hand-in on the real git for a refusal or to
  watch its commands, and a thread that S2927 added the day after started git once in every hand-in held in memory. **The cause**: whatever the tests run
  whole takes each git question that a later change adds, and the git in memory answers only the test's own thread.
- **Taken**: `real_git_tests_kept_few`, unchanged. The eight run in memory, where the test itself gives git's refusal (`refusing`), and the places that the
  thread reads from are found before it starts (`ledger_passes::Places`), which in a builder's tree asks git nothing. 1,354 starts to 438.
- **Taken**: `make test-starts` says the starts of each crate's last run at promotion: the most of three days is the old code's for as long.
- **Rejected**: the line of 1,300 raised: the starts were not needed. A cap on a crate's starts: no second crate shows this growth, by the same count.
- **Rejected**: the git in memory answering every thread: tests side by side hold a repository each.
- **Measurements**: `measurements/2027-01-01/S2500-hand-in-starts/results.md`.
- **Reopens**: the crate's last run past 600 starts with no end-to-end test added, or a hand-in's fault that the given refusals hid.

## A pattern is built only for a text that could match it, and the last listed slow tests are read with the load out (2027-01-01, S3350, `slow_test_rewritten`)

- **Weighed**: a further attempt after S3322, not enough because it was left by plan: it rewrote 26 of the 122 listed and filed 67, with 12 read by processor time
  alone. **The cause**: most of the 79 were slow by the load of 28 they were listed at. The rest built patterns for texts that could not hold a match, in the code and not
  in the test, or ran a whole command for what one function decides.
- **Taken**: `slow_test_rewritten`, unchanged. Eight patterns of a filing, eight of a plan's checks and two of `called_out.rs` are `karo_text::regex::Lazy`, each built
  where the text holds what every match of it does, and each held by a test to the words that its condition goes by. A real filing is spared them too.
- **Taken**: a test is read by `make test-times`, and by its instructions in a process of its own, which neither the load nor another test's patterns change.
- **Rejected**: wall time at a quiet hour: the load stood at 27 to 38 all day, and the least of ten runs alone was still several times what `make test-times` read.
- **Rejected**: a bar in instructions: 565 million took 55 ms in one test and 600 million 142 ms in another, which starts programs.
- **Measurements**: `measurements/2027-01-01/s3350-slow-tests/results.md`.
- **Reopens**: over 9 tests of `task_add` at 100 ms by `make test-times`, or a filing's question unasked because a condition kept its pattern from the title.

## The slow tests that no list named ask the git in memory, or the function that decides (2027-01-01, S3577, `slow_test_rewritten`)

- **Weighed**: a further attempt after S3350, not enough because it was left by plan: it found 59 more slow tests beside its list and filed them. **The cause**: a
  test copied a fixture on the real git though the one in memory answers it, as `develop_held` did after S3073 had taken that crate off the real
  git; or one test told a long story, filing four or five times.
- **Taken**: `slow_test_rewritten`, unchanged, for 20 of the 59: all of `land_filing`, `task_add` and `develop_held`, and three in `land_carry` and `checks`. The
  other 39 and two found since are S3590.
- **Taken**: the git in memory reads the revision of `reset <rev> -- <paths>`, held to the real git in its `e2e` script.
- **Rejected**: a real-git test kept "since its refusals are the question": the git in memory refuses an add of a deleted path in the same words, and the
  fault of S1879 put back turns the test red.
- **Rejected**: a file's mode on the git in memory, which keeps none: that test stays on the real git and asks the one function that lays the files.
- **Measurements**: `measurements/2027-01-01/s3577-unlisted-slow-tests/results.md`.
- **Reopens**: over 6 tests of `land_filing` at 100 ms by `make test-times`, or a fault of a filing that the real git shows and the git in memory hides.
