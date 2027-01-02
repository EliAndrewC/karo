## Whoever writes a test is asked why it needs the real program (2027-01-01, S3625, `real_git_tests_kept_few`)

- **Weighed**: a further attempt after 491 D4, S2301 and S1638, not enough because a question was missing: they count the tests on the real git and name a slow new one, and RN-195 also has the GM ask for "a checklist and some like sanity checks that get
  applied by the builders". **The cause**: question 5 of `docs/process/rust-code.md` asked only whether a unit test starts a program, and question 9 of `checks.md` is put to tasks on a check alone.
- **Taken**: question 5 asks it of each new or changed test, with the comment that the rule already wants. The checks stay as they are: the time by `slow_new_test_named`, the count by this rule's cap.
  Answers RN-195 with `real_git_tests_kept_few`.
- **Rejected**: a step of every builder's for it: the run already speaks where a test is slow or past the cap, and most tasks write no such test.
- **Rejected**: a count of the exceptions taken, watched apart: the lists of them stand in the code with a reason each, and the daily review and the four-hourly look read the tests' time.
- **Measurements**: `docs/process/REVIEWER_NOTE_NEVER_LOST/measurements/2027-01-01/s3625-eight-notes/results.md`.
- **Reopens**: a new test on a real program, its comment missing or naming no reason, where values would have done.

## The last slow tests of S3590 are split or wait for less, and three of its smaller tests are shown to fail (2027-01-01, S3628, `slow_test_rewritten`)

- **Weighed**: a further attempt after S3590, not enough because it was left by plan: it filed these ten. **The cause**: several questions in one test, waits longer
  than asked, and in `a_run_s_pid_is_waited_for_while_it_lives` a `sleep 1` that held the stderr `output()` waits on, so the test took a second.
- **Taken**: `slow_test_rewritten`, unchanged. A long test is two or three; a trial test that needs no repository stands on none.
- **Taken**: `held()` of `process_checks` answers `git var GIT_COMMITTER_IDENT`, so a test on it starts no real git.
- **Rejected**: the git in memory under the trials' world: it knows neither `commit -a` nor `show --ignore-missing`.
- **Measurements**: `measurements/2027-01-01/s3628-last-slow-tests/results.md`.
- **Reopens**: over 1 test of `trials` at 100 ms by `make test-times`, or a fault that one of these would have caught in its old form.

## A slow new test turns its builder's run red, unless its reason stands above it (2027-01-01, 536 T02, `slow_test_rewritten`)

- **Weighed**: a further attempt after F536.T01 and S1638, not enough because the rule was too loose: a new test under 500 ms was only named, and a row in a list passed
  one at any time. Of 92 tests named at 100 ms in two days, 21 were left slow. 491 T24 had set the bars in writing, and nothing enforced the rule. **The cause**: a slow test costs whoever writes it
  nothing, and everyone after them a little at each run.
- **Taken**: a new test is refused at the GM's two bars, 10 and 100 ms, by the timing of F536.T01 and F536.T07. S1638 turned this down because a time held the machine's load; the load is now
  divided out, and read against the new bars T01's 21 runs at a load of 42 to 64 refuse both slow tests in each and none of 40 fast ones.
- **Taken**: what lets one by is a comment directly above it: a reason, under 100 ms, or the six answered lines of `checklist.txt`, at any time. `slow_new_test_named` is folded into
  `slow_test_rewritten`, its looks and triggers with it. Answers RN-195 with `slow_test_rewritten`. Answers RN-223 with `slow_test_rewritten`.
- **Rejected**: a row in the lists of `F491/kept-slow/`: whoever changes the test does not see it, and 12 commits had touched those lists in the day before S3430 was filed.
- **Rejected**: a changed test refused too: until F536.T04 has a list of today's times, nothing tells whether the change made it slow.
- **Measurements**: `measurements/2027-01-01/f536-t02-refused/results.md`.
- **Reopens**: over 20 tests signed (`refused.py`); or two sound tests refused in a week; or over 5 in 100 of the tests named at 100 ms left slow (`acted-on.py`).

## A signed slow test says what it should take, and is held to it (2027-01-01, 536 T08, `slow_test_rewritten`)

- **Weighed**: a further attempt after 536 T02, not enough because it was left by plan: its six lines ask why a test cannot take less, and a test so signed passed at any time. The GM: "That kind of
  target should come from a first-principles "what is being tested" estimate on a per-test basis." **The cause**: a slow test costs whoever writes it nothing, and everyone after them a little at each run.
- **Taken**: a seventh line, a time and the counts that give it, worked out from what the test proves. The test is refused over 3 times that (a GUESS, feature 535's for a suite), never under 10 ms.
- **Taken**: whether the writer had read the time already is not checked. The line says that it is counted, and whoever reads the test judges it by the counts.
- **Rejected**: a blind agent for each signed test, as a suite has: the GM put an agent's review of a test off as heavy.
- **Rejected**: a time compared with nothing: a remark and no target.
- **Reopens**: of ten signed tests two whose line 7 was fitted to the time they take; or a sound signed test refused at its own bar.

## Most unit tests take under 1 ms, asked where a test is written and refused by no run (2027-01-01, F536.T10, 536 T10, `slow_test_rewritten`)

- **Weighed**: a further attempt after 491 T24, S1638 and 536 T02, not enough because a case was left: they wrote and enforced the bars of 10 and 100 ms, and S1638 turned down 1 ms as a bar that refuses. As a
  guideline it was neither written nor declined, though the GM asked on 2026-12-21 whether "project guidelines around this" did not stand already. **The cause**: only what a run can refuse was taken up.
- **Taken**: the norm, in question 5 of `docs/process/rust-code.md`, which whoever writes Rust reads, and on the card. Answers RN-223 with `slow_test_rewritten`.
- **Rejected**: a bar or a line of the run at 1 ms: the GM's words are "in most cases", and he wrote of a review at 1 ms "I'm not suggesting that you add in that kind of review right now" (2026-12-16).
- **Rejected**: a standing watch on tests near the budget, those just under 10 ms, which the session's text in RN-195 names and the GM's words do not. Such a test is far past the norm, so its writer is asked about it;
  one that is new and passes the bar is refused, and a changed one named. What many of them cost together is watched: question T3 of `review-tasks.md` and `crates-tests-slower`. Answers RN-195 with `slow_test_rewritten`.
- **Rejected**: a watch on the count of end-to-end tests, declined in `docs/process/REVIEWER_NOTE_NEVER_LOST/measurements/2027-01-01/s3652-who-judges/results.md`.
- **Reopens**: the GM asking again for the norm of 1 ms; or a crate named by `crates-tests-slower` whose added time is mostly tests under 10 ms.

## The slow tests that stand are written to one list by a command, never from a busy machine's time (2027-01-01, F536.T03, `slow_test_rewritten`)

- **Weighed**: a first attempt at a list of all: the entries before it mend the tests of the crates they came to, or hold a new test. **The cause**: nothing
  timed every crate's tests, so each task listed by hand what it met, at whatever load there was.
- **Taken**: `make test-times LIST=1` screens each crate's tests by up to three runs one at a time, since a busy machine only draws a time out, and times what is
  left alone, one after another. A time read at a load ratio over 3 is not written; the test is taken again, and named where it stays unread.
- **Taken**: a row of feature 491's lists is a reason only under 100 ms, and is read too where the crate stands before the test's name or a remark after it.
- **Taken**: the run over every crate waits for a calm hour (F536.T11), and F536.T04 for it: at a load of 45, 10 of 11 tests were left unread.
- **Rejected**: one screen: a crate of 303 tests was not done after 14 minutes at that load.
- **Rejected**: four tests timed side by side: the loop does not see a wait for the disk or a lock, so each could draw the others' times out unseen.
- **Rejected**: the counts stored in the file: two changes that each take a row out would part over the number.
- **Reopens**: a run at a load under 20 that leaves over a tenth of its tests unread, or a test written as slow that is under 10 ms alone at a quiet hour.

## A coverage run answers for no crate whose test the builder's change wrote, so that a plain run times it (2027-01-01, 538 T38, `slow_test_rewritten`)

- **Weighed**: a further attempt after 536 T02, not enough because a case was left: `new_slow.rs` times the tests of a plain run, and a clean coverage run keeps
  the crate's green, so `make builder-checks` ran none. **The cause**: `keep_green` in `rustc.rs` keeps the tests' green from a run that is held to no time.
  Found by the plan review of 538 T33.
- **Taken**: in a held tree a coverage pass keeps no tests' green for a crate whose `src` the change writes or alters a test of (`new_slow::owed`). The next plain
  run builds the crate and times the tests it picks. Coverage work that writes no test, and every tree that is not held, keep the green as before.
- **Rejected**: bars for instrumented times: of `karo_records`' tests 18 under 10 ms plain were over it instrumented (T33's review, 2027-01-01).
- **Rejected**: a plain run from inside the coverage run: it adds a build to every `make coverage`, where `make builder-checks` already follows.
- **Reopens**: a new unit test past a bar handed in from coverage work that no run named.

## Only waiting for other work makes the timer call the machine busy, so a test is read on slow cores too (2027-01-02, F536.T12, `slow_test_rewritten`)

- **Weighed**: a further attempt after 536 T01 and F536.T03, not enough because of a plain bug: both held the limit of 3 against the whole ratio, and at 0.6 GHz the loop's own processor time
  is 5 to 12 times its least, so 1474 of 1731 tests were left unread. **The cause**: the ratio holds two things, the processor's slowness, which the division takes out, and the waiting, which it takes out badly; the limit is for the second.
- **Taken**: the limit is held against the ratio over the loop's own processor ratio, for a time written to the list and for a new test refused alike. One pass over `land_carry` at 0.6 to 0.7 GHz left 0 of 194 unread.
- **Taken**: the start of the program comes off the processor floor after the division by the processor's slowness. Before it, most of a start stayed in and 53 known tests read 1.39 times their listed times; now 0.99.
- **Rejected**: the middle of three times, or the smaller loop: on 48 known tests neither came clearly nearer to the listed times than the least with the larger.
- **Rejected**: the refusal left on the whole ratio: it let a new test of 0.2 s by in 5 of 14 passes, the limit on the waiting in 1, and neither refused a fast one in 692 tries.
- **Measurements**: `measurements/2027-01-01/f536-t12-waiting/results.md`.
- **Reopens**: a run of `make test-times LIST=1` that leaves over a tenth of its tests unread; or two sound tests refused in a week.

## A dependent crate's test looks where no process is, by asking what program runs (2027-01-01, S3619, `slow_test_rewritten`)

- **Weighed**: a further attempt after S3590, not enough because it was left by plan: it filed this. **The cause**: `handout::idle::PROC` chose by `cfg(test)`,
  which holds in `karo_queue`'s own test build alone.
- **Taken**: `idle::proc()` asks `karo_os::own_program::exe()`, which gives none in a test binary. `task_brief`'s three literal `/proc` readings use it too.
- **Rejected**: a switch on `karo_os`'s `testkit`: `scripts/hooks/karo-guard.sh` builds a used guard with `--examples`, which turns it on.
- **Reopens**: a used program that counts no live builder, or over 5 tests of `lane_dispatch` at 100 ms by `make test-times`.

## A test that writes to the program's own stdout has its time read, and the list of slow tests has every test read (2027-01-02, F536.T11, `slow_test_rewritten`)

- **Weighed**: a further attempt after F536.T03 and F536.T12, not enough because of a plain bug: a test's time was read from one line, which a program's output handed on in the test parts in two, so three tests of `cohort` had none
  in any run. **The cause**: what a test prints and the environment of whoever runs it reached into how it is timed; `LIST=1` itself made one test of `lane_flow` wait ten minutes a run.
- **Taken**: `alive::split` puts the two halves together, for the list and for the refusal of a new test alike. The child of `last_check`'s test gets `PATH`, `HOME` and `TMPDIR` alone.
- **Taken**: `slow-tests.tsv` as one run over all 89 crates gave it: 3157 rows, 315 of 100 ms or more, no test unread. Both are at least: the time a test sleeps is divided by the machine's slowness too, so one that waits is written too low or left out. Two versions of it are merged by crate and test, as plan D5 of 536 has it.
- **Rejected**: `LIST` added to the names that test took out of the environment: `last-run.sh` gains knobs, and the next one would hang it again.
- **Measurements**: `measurements/2027-01-01/f536-t11-list/results.md`.
- **Reopens**: a test NOT READ because it gave no time; or a listed test refused as slower whose code nobody changed.
