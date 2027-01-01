## 2026-12-29: `make decide` reads each thing once, and its steps are told (S2789)

- **Weighed**: a first attempt at the cost of this step inside its program; S2304 cut what it asks of git and which lines it searches, S2361 the two ends of
  every run. The largest part by instructions: 20% cutting documents into paragraphs, 18% four parses of the review record, 11% the earlier attempts
  made twice. So: each made once a call; or a kept index of the documents, a second store to keep true.
- **Taken**: `steps_walked`, unchanged: the first. 7.58 G instructions before and 3.83 G after, the printed answer the same byte for byte; 1.44 processor
  seconds in the program at the median of five runs (measured 2026-12-29, callgrind and the step lines, one finished task's section decided again).
- **Taken**: the row's `should` has the two ends in it, 1.25, and its `takes` 1.96. The ends took 0.28 and 0.24 at the median of 85 runs of that day, not the
  1.8 the look told of.
- **Taken**: a verdict stored within the call drops what was held of the record, so what follows reads it anew.
- **Rejected**: here, what costs most now: patterns compiled by the lint, digests, histories read whole, some 0.8 G together. The step is under twice its sum.
- **Reopens**: `make decide` at 3 processor seconds or above at the median of a day, its ends in it, or a verdict just stored that the same call did not see.

## 2026-12-29: a figure is filed once two looks running had no answer to it (S2122)

- **Weighed**: a first attempt at this trouble. S1927 filed a task for every figure that a look's reader left unanswered, so that nothing found is lost.
  A reader cut off by the account's weekly limit, or ended at its bound, left all of them, and each task sent a builder to look for a cause that the
  reader had not judged. Of the 46 names left so in 27 looks, 29 would have waited for the next look, and a later reader answered all 29
  (measured 2026-12-29, the kept rows of `karo-lane/pace.jsonl` replayed by the new rule).
- **Taken**: `finished_tasks_looked_at` leaves such a figure to the next look and files it where the look before had no answer to it either. A closed
  speed task and a step are filed at once as before: each is asked of once.
- **Rejected**: the reader started again on the same look. Under the weekly limit it ends again at once, and the next look asks within four hours.
- **Rejected**: the limit on `turns` raised, or held to code lines. No reader found it wrong, and turns by size are not settled (S2475).
- **Reopens**: a figure past its limit in three looks running with neither an answer nor a task.

## 2026-12-29: a Python file run and a hook suite are not reading (S2988)

- **Weighed**: a further attempt after S2787, not enough because of a plain bug: it knew an own script only where `bash` or `timeout` ran it from a
  scratch place, so `python3 trial.py` was told under `files-min`, and a suite of `tests/hooks` under whatever else its command named.
- **Taken**: `finished_tasks_looked_at` tells a `python3` run of a file as an own script and a hook suite run by hand with the tests. Of the calls of
  S2939 and S2889, 16.7 min are now own scripts in the first, and 16.0 min hook suites and 4.0 min own scripts in the second (measured 2026-12-29).
- **Rejected**: a hook suite booked to the category `tests` itself. A call of that one is told as `no-step-min`, its tests being steps of their own, and
  a suite run by hand has none.
- **Rejected**: all Python told as a script. A `python3 -` on standard input is mostly an edit of files.
- **Reopens**: a look whose reader finds under `files-min` a call that ran a Python file or a hook suite.

## 2026-12-30: a wait by a follow of `/dev/null` is a wait (S3011)

- **Weighed**: a further attempt after S2787 and S2988, not enough because of a plain bug: a wait was known by `sleep` or `tail --pid` alone, so
  `timeout 100 tail -f /dev/null` was told as reading files. S899 had some 18.0 min so.
- **Taken**: `finished_tasks_looked_at` tells a `tail` that follows `/dev/null` as a wait, and the usage log and `make ttt` ask the same function.
- **Rejected**: every `tail -f` told as a wait. One that follows a log under a `timeout` also prints what it reads.
- **Reopens**: a look whose reader finds under `files-min` a call of 60 s or more that only waited.

## 2026-12-30: a library's text is told by a make of the library, a tool's build too (S3112)

- **Weighed**: a further attempt after S2120 and S2448, not enough because of a plain bug: the text of a library below was read from any unit of its
  crate, tests too, and from no tool's build. The hash is of the whole crate, so changed tests made a needless compile over it due, and a library
  that a tool's build had made anew left a due one needless. S3106 had read both rightly for `make ttt`.
- **Taken**: `finished_tasks_looked_at` takes the text from libraries alone, in a build or a tool's build, for `moved-s`, `others-new-text-s` and
  `same-text-again`. Over the 272 tasks of 2026-12-29T00:00Z to 2026-12-30T12:00Z `moved-s` goes from 17.9 to 18.6 s a task and `others-new-text-s`
  from 9.5 to 8.9; `same-text-again` stays at 0.0 (measured 2026-12-30, `make pace` by develop's build and by the task's).
- **Rejected**: the tests' text left out of `builds-without-an-edit` too. A change of tests is an edit.
- **Reopens**: a look whose reader finds a crate under `moved-s` or `others-new-text-s` that the last make of a library under it puts in the other.

## A crate made again for a file from outside it that it includes is due, with those over it (2026-12-30, S3155, `finished_tasks_looked_at`)

- **Weighed**: a further attempt after S2120 and S3112, not enough because of a plain bug: the hash of a crate's text holds no file from outside it,
  so S3116, which changed `.settings/project/names.toml`, was charged 120.4 s for `karo_project` and what stands on it (2026-12-30). **The cause**:
  `make pace` took such a crate's text as unchanged; S3106 had read the file for `make ttt` alone.
- **Taken**: `Apart` in `before.rs`, which `make pace` and `make ttt` both read: a crate that cargo made again for such a file has a text of its
  own in that tree from then on. It is told under `others-new-text-s`, and `same-text-again` and `builds-without-an-edit` read it too.
- **Rejected**: due only where the task itself changed the file: the logs tell no file's text, and a file the base moved makes the crate due too.
- **Reopens**: a look whose reader finds a crate left out as due that was made again for an included file whose text was as before.

## A task handed in again is told by what came since the hand-in an earlier look counted (2026-12-30, S3065, `finished_tasks_looked_at`)

- **Weighed**: a further attempt after S2196, not enough because it kept only the `after` rows of a
  counted task out and took a later whole row for new work. S3059 mended the same sum in `make ttt`. **The cause**: a hand-in's row sums every
  transcript of its task, and `between` took it whole, so S1839, reopened after four days, was told with 118 turns where 28 were new.
- **Taken**: the look takes out of a task's row the whole and `after` rows of its last earlier hand-in that an earlier look was told of. One that
  an `eject: revert` took off `staging` stood for nothing and stays counted. No guess of time: the look's own start says what was counted.
- **Rejected**: the two days of `make ttt`'s `BACK_S`. A task reopened the next day would still be counted twice. `make ttt` keeps it, since it
  sums a stretch and no run before it counted anything.
- **Reopens**: a look whose reader finds a task held to work that an earlier look counted, or one short of work that none did.

## A run of a guard's suite by `guard-messages` is builds and tests, no review (2026-12-30, S2917, `finished_tasks_looked_at`)

- **Weighed**: a first attempt at this trouble. **The cause**: a turn was classed by the target's name alone, and `make guard-messages`
  kept its class when S2277 took the wordings' review out of it and left the suite's run.
- **Taken**: `finished_tasks_looked_at` reads a call as tests where it names a suite and asks for no verdict, bundle or new heads; `make ttt`
  no longer tells such a run as looking which messages need a review.
- **Rejected**: every `make guard-messages` as tests. A verdict recorded and a bundle written are of a review.
- **Reopens**: a look whose reader finds a task past `paper-turns` with suite runs among its review turns.

## A figure past its limit has one task that is worked, put first and on the GM's list by the program, and wakes nobody (2026-12-31, S3337, `past_figure_worked`)

- **Weighed**: a further attempt after S1927, not enough because nothing enforced the rule: 22 of 38 looks since 2026-12-26 had `turns-an-hour` past
  its limit, and 5 of them were notes in S1864, which stood on no list and had no builder (measured 2026-12-31, `karo-lane/pace.jsonl`). **The cause**:
  an answer ended in a filing, and nothing asked whether the task it named would be worked.
- **Taken**: for `turns-an-hour` and the new `refusals-ten` and `rule-repeats`, which share a task, the reader names the cause and `pace-answered` files its one task; looks ask nobody while it
  stands, by its header and the branches alone. For other figures the task that an answer names is put first and on the list once. The GM hears of it
  with their next prompt. Refusals come to 3.5 for every ten messages of the GM's on 2026-12-29 and 2.4 on 12-30, and one rule spoke 7 and 23 times: a repeat
  says that a mistake is repeated (the GM, 2026-12-31).
- **Rejected**: an hour's count of refusals: it reads low at night (the GM). A refusal answered by any words taken as one that changed something:
  "Waiting on the cap." or the like answered 16 of the 23 of 2026-12-30.
- **Reopens**: a figure of the session's past its limit a day after its task reached `develop`, twice running.

## The whole-tree citation check finds task ids by their marks and asks two patterns of less text (2027-01-01, S3464, `quick_on_the_run`)

- **Weighed**: a further attempt after S2077, not enough because a case was left: it moved five parts of `process_idents` to searches by a fixed
  mark and left the task-id pattern of `refs::names`, 25% of the whole tree's instructions on 2027-01-01 (`callgrind-old/`). **The cause**: a
  pattern asked of all the text read, where a fixed mark says which few places can match.
- **Taken**: `refs::ids` starts from an `S` or `T` before a digit; `the_marks_find_the_ids_the_pattern_finds` holds it to the pattern `ID`. The
  escape pattern of `format::prose` is asked only of a line holding `_OK`, and that of `no_clone_words` only of one holding "lone".
- **Rejected**: the `regex` crate for `ID`: a new dependency of the crate, and the pattern would still be asked of every line with a mark.
- **Rejected**: the ids kept between runs: the check reads the whole tree, and everything it depends on would need naming (S2077).
- **Measurements**: `measurements/2027-01-01/s3464-whole-tree/results.md`.
- **Reopens**: the later look's ratio to `md-size` above 135, its value before this work.

## The whole-tree citation check parses each test file once a run (2027-01-01, S3492, `quick_on_the_run`)

- **Weighed**: a further attempt after S3464, not enough because a case was left: it mended `refs::ids` and left the parts it did not account
  for. **The cause**: work repeated for each decision, `tested::tests_of` over the same files (25% of 7.78 G instructions), and a pattern
  compiled for each value in `measurement::comment` (167 in a run).
- **Taken**: `tested::Parsed` keeps each file's tests for the run, held by `a_test_file_is_parsed_once_for_every_decision_asking`;
  `measurement::comment` compiles its pattern only for a file that says "measured".
- **Rejected**: the tests kept between runs: the check reads the whole tree, and everything it depends on would need naming (S2077).
- **Rejected**: the figure patterns of `looks::form` remembered: 382 distinct of 570, about 1% to be had.
- **Measurements**: `measurements/2027-01-01/s3492-parsed-once/results.md`.
- **Reopens**: the later look's ratio to `md-size` above 145, where it was 163.9 before.

## The whole-tree citation check reads each file's names and rules in one pass (2027-01-01, S3514, `quick_on_the_run`)

- **Weighed**: a further attempt after S3492, not enough because a case was left: it left `refs::naming` at 2.27 G instructions, with suite
  parsing and the figure patterns. **The cause**: work asked once for each line or each name, where one search of the whole text answers it.
- **Taken**: `refs::lined` takes each file's names, line numbers and rules from one pass, held by `one_pass_gives_each_line_its_names_and_rules`;
  `suite::calls` looks a line's words up once; `cite::of` searches a file once for `PROCESS:` (`the_marked_lines_are_those_the_lines_give`).
- **Rejected**: the figure patterns of `looks::form` parsed and not compiled: about 4% of the run, and a pattern that parses and does not
  compile would pass the refusal.
- **Rejected**: the command pattern of `suite::calls` rewritten by hand: its lookahead decides where the next match starts, and S3492 already
  cut how often it runs.
- **Measurements**: `measurements/2027-01-01/s3514-one-pass/results.md`.
- **Reopens**: the later look's ratio to `md-size` above 125, where it was 163.9 before S3492.

## A builder's own trials are told under a name of their own (2027-01-01, S3457, `finished_tasks_looked_at`)

- **Weighed**: a first attempt at this trouble: 536 T01 stood at 132 builds without an edit and 52 red runs, nearly all of a test file its script
  wrote anew for each run, and S3439's timing probe at 12 red runs. **The cause**: every build or test line was taken as work on the change.
- **Taken**: a run by name is a trial where cargo built it for a file that neither the branch nor the task's change holds and `ONLY=` asks for that
  file's tests, as is each further run of the same words. `trial-runs` and `trial-min` are in every look, and its page names the tasks.
- **Rejected**: a word that the builder gives its trial: whoever forgets it is told as waste, and no log written so far has it.
- **Rejected**: every run of a crate that the task did not change: a needless build of one is what the figure is for.
- **Measurements**: `measurements/2027-01-01/s3457-trials/results.md`.
- **Reopens**: a look whose reader finds a trial in one of the two figures that edited a file which stands, or a task's work under Trials.

## The whole-tree citation check compiles no declaration pattern and no pattern for a plain figure (2027-01-01, S3519, `quick_on_the_run`)

- **Weighed**: a further attempt after S3514, not enough because a case was left: it left the compiles of `looks::form` and
  `measurement::comment`. **The cause**: a pattern compiled to answer what reading its text, or the line, answers.
- **Taken**: `measurement::declares` reads a declaration by hand (`a_declaration_is_read_as_the_pattern_read_it`). `looks::holds_a_group`
  passes a figure that is words around one number group, each piece whole by itself, and compiles any other
  (`a_figure_passed_uncompiled_compiles_and_holds_a_group`), so no pattern that does not compile passes, which is what S3514 refused.
- **Rejected**: the compiled patterns remembered: S3492 found 382 distinct of 570, and the declaration patterns differ by their item.
- **Rejected**: the command pattern of `suite::calls` changed: it is compiled once a run, and S3514's reason against a rewrite by hand holds.
- **Measurements**: `measurements/2027-01-01/s3519-compiles/results.md`.
- **Reopens**: the later look's ratio to `md-size` above 125, as for S3514.

## A run over a planted fault is told under a name of its own (2027-01-01, S3568, `finished_tasks_looked_at`)

- **Weighed**: a further attempt after S3457, not enough because a case was left: a fault planted on purpose edits a file that stands, so no
  reading of the files tells its run from work (535 T13, 32 of 38 red runs; 535 T11, 27 of 31). **The cause**: every red run was taken as the
  work going wrong.
- **Taken**: `make rust-test PLANTED="<the fault>"` puts `planted` on the run's `test` line; `make pace` counts such runs and their minutes as
  `planted-runs` and `planted-min`, in neither `red-runs` nor `builds-without-an-edit`. The builder says it, since only they know why the file
  was edited.
- **Rejected**: the words of `LAST_RUN_OK` or `REASON` searched for "plant": free words, which another script words otherwise.
- **Rejected**: a run told as planted where the file is back as it was afterwards: the log tells no file's text after a run.
- **Measurements**: `measurements/2027-01-01/s3568-planted/results.md`.
- **Reopens**: a task that planted faults and ran them without the word, or a run that said it over work on the change.

## A repair's run of promotion's checks is no minute at work on its change (2027-01-01, S3240, `finished_tasks_looked_at`)

- **Weighed**: a first attempt at this trouble. **The cause**: the usage log booked the run of `make promotion-fix` as builds, hook suites and
  checks, and the look had no row for the category `hook suites`, so a repair of 2 code lines stood at 28.3 minutes (r816).
- **Taken**: `finished_tasks_looked_at` books that run, first step to last, as `promotion's checks`; the look prints it as
  `promotion-checks-min` beside the minutes at work and leaves it out of them, and prints `hook-suites-min` among their parts.
- **Rejected**: the run's build lines matched to the task by the look: they name no task, and the usage log already has their session.
- **Rejected**: a higher limit for repairs: their own work would be held to it too.
- **Reopens**: a look whose reader finds a repair's work on its change under `promotion-checks-min`, or promotion's checks in its minutes at work.

## The minutes between two builders leave out six more waits that nothing was waiting in (2027-01-01, S3573, `finished_tasks_looked_at`)

- **Weighed**: a further attempt after S2717 and S2750, not enough because a case was left: `held_off.rs` knew only holds, and S2750 took the
  GM-word hold alone and filed the rest as S3573. **The cause**: two builders' times were subtracted without asking whether anything wanted a
  builder in between.
- **Taken**: `pace/waits.rs` leaves out, within a task's own gaps, the runner switched off, the account's pause, a hand-in until its repair is
  filed, a finished task briefed again, and a queue's wait after a hold or a light give-back while `run-places` says no place was empty. A
  `waits:` hold is no longer ended by a later `run-early` hold (532 T26).
- **Rejected**: a queue's wait left out up to the last brief of another task: it dropped hours with places empty (plan review, S2947).
- **Rejected**: every second brief after a `done`: a task left open is briefed again for work that waited.
- **Reopens**: a look whose reader finds one of these waits in `between-builders-min`, or a real wait under `held-off-min`.
