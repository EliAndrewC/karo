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
  Answers RN-021 with `finished_tasks_looked_at`. Answers RN-042 with `finished_tasks_looked_at`. Answers RN-044 with `finished_tasks_looked_at`. Answers RN-192 with `finished_tasks_looked_at`.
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

## A hook suite whose time doubled in a week is named by the look, as a crate is (2027-01-01, S2050, `finished_tasks_looked_at`)

- **Weighed**: a further attempt after S968, not enough because a case was left: it read promotion's crate tests alone, and no hook suite's time
  was kept with its day. **The cause**: `hookrun.sh` kept a suite's last 20 green seconds with no time of day, so no week could be read.
- **Taken**: `keep_green` writes `<seconds> <epoch>` and keeps every run of the last 8 days beside the last 20 that the bound reads; `slower.rs`
  judges a suite's job as it judges a crate, under `hook-suites-slower`, with a floor of 30 s and 5 runs in the week (GUESSES) and a load
  taken from the suites themselves.
- **Rejected**: a record of its own for the look: feature 535's D3 has one record, and the bound already writes it.
- **Rejected**: the crates' figure counting suites too: a reader could not tell which grew, and the load of one is not the other's.
- **Taken**: the look's reader names the cases behind a suite's jump (S3651), from the three slowest that the suite's line of the event log holds since S3366; for a crate its page named them already. Answers RN-193 with `finished_tasks_looked_at`.
- **Reopens**: a suite found twice as slow that no look named, or looks that name suites for load alone.

## The look asks what was needless, and how long things take goes to the daily run (2027-01-01, F537.T06, `finished_tasks_looked_at`)

- **Weighed**: a further attempt after S2296 and S2036, not enough because a case was left: each mended what a part counted, and `crate-times-usual` still named the machine and no crate in 33 answers. **The cause**: the daily run was added beside
  this look, and two agents asked after the same minutes.
- **Taken**: each row of `.settings/pace.json` names its `judge`; `make pace SINCE= UNTIL= JUDGE=<checklist>` prints the figures of the daily run's checklists, and only the judge's page names a figure.
- **Taken**: `crate-times-usual` and the walk of one task's steps, `steps_walked`, are out, the latter off the card. Of the walk's 146 askings `make step-times` had a flag for 98; of the 12 others that named a task, 9 were faults of the walk. The one
  thing it alone found, a builder's own long search, is asked for by question T5 of `review-tasks.md`.
- **Rejected**: `crates-tests-slower` and `hook-suites-slower` taken out too: `make step-times` raised no flag for the one crate that the first had named, and has all suites as one step.
- **Rejected**: a closed speed task judged by the daily run where its figure went there: this look files one left unanswered, by a program.
- **Measurements**: `measurements/2027-01-01/537-t06-one-judge/results.md`.
- **Taken**: of the notes judged again (S3625): Answers RN-074 with `finished_tasks_looked_at`. Answers RN-159 with `finished_tasks_looked_at`.
  Answers RN-195 with `finished_tasks_looked_at`. Answers RN-250 with `finished_tasks_looked_at`.
- **Rejected**: compiler runs for each request held to one (RN-250, S3625): a change in five crates rightly makes several. The runs that were needless have limits of their own here.
- **Reopens**: a figure with two judges or none, or a fault found by hand that the walk would have named and no step-times flag did.

## A commit written `F<number>.T<m>:` is its task's (2027-01-01, S2815, `finished_tasks_looked_at`)

- **Weighed**: a further attempt after S1992, not enough because a case was left: a commit that leaves its task's file open and writes `F532.T26:` was no
  task's, so 532 T26 stood with 0 files and 0 lines and its compiling as needless (the look of 2026-12-29T10:23Z).
- **Taken**: `F<number>` before a subject's colon names the feature, as the bare number does.
- **Rejected**: the same in a subject with no colon: all of it is then read, and a filing as `F538.T37 filed by ...` would be counted as the task's work.
- **Reopens**: a finished task shown with no commit while a commit of `develop` names it.

## A build is named for the task it began for, and one left running is ended as its tree is released (2027-01-01, S3726, `finished_tasks_looked_at`)

- **Weighed**: a first attempt at this trouble. **The cause**: `scripts/gates/placed/cargo` writes its line as the build ends and the writer
  names whoever holds the tree then; nothing ends a build at a release, so S3687's ran 30 minutes after its kill and stood at S3533.
- **Taken**: the script reads the tree's holder as it begins and hands it to `build_slot_phase` where the holder changed; every release sends
  TERM to the tree's placed cargo builds and their children (`builder_tree/left.rs`).
- **Rejected**: naming the begin's holder on every line: a bundle's second task, begun with `make task-start`, would be named as the first.
- **Rejected**: ending the build alone: a tree held anew by another road would still take the line.
- **Measurements**: `measurements/2027-01-01/s3726-left-builds/results.md`.
- **Reopens**: a build line that names a task the build did not begin for, or a build found running after its tree's release.

## A hold set by `make pool-hold` or `make run-stop` is logged, and the minutes between two builders leave it out (2027-01-01, S3764, `finished_tasks_looked_at`)

- **Weighed**: a further attempt after S3573, not enough because a case was left: `held_off.rs` knew holds by `run-early` moves and `waits:`
  commits alone. **The cause**: the pool's log told a hold's lift and never its setting, so `waits.rs` had no start to read.
- **Taken**: `set_as`, through which each named hold is set, writes a `hold-set` line with the names, reason and what ends it; `waits.rs` leaves
  out each stretch from it to the `hold-lifted` line or the task's next brief, cut to the task's own gaps. A queue after the lift stays counted.
- **Rejected**: the times read from `pool-hold.json`: it keeps a hold's `utc` only while it stands.
- **Rejected**: the past holds dated from the session's calls: no log of the pool tells them.
- **Measurements**: `measurements/2027-01-01/s3764-hold-set/results.md`.
- **Reopens**: a look whose reader finds under `between-builders-min` minutes in which a named hold stood, or a real wait under `held-off-min`.

## A hold of a whole feature or of a category is left out of the minutes between two builders, as a task's own is (2027-01-01, S3766, `finished_tasks_looked_at`)

- **Weighed**: a further attempt after S3764, not enough because a case was left: it logged and read a task's own hold, and
  `category::set` wrote no line while `waits.rs` read a hold named `417` as no task. **The cause**: each kind of hold is set and read by its own code.
- **Taken**: `category::set` and `category::clear` write `hold-category-set`, with the open tasks covered, and `hold-category-lifted`;
  `waits.rs` reads a bare feature number as its every task, and ends each hold by its own lift.
- **Rejected**: the `hold-set` event for a category too: its other readers would take the covered tasks for tasks held or lifted by name.
- **Rejected**: pace asking which tasks a category takes: a task filed under the hold has had no builder, so the list at the setting is enough.
- **Measurements**: `measurements/2027-01-01/s3766-hold-kinds/results.md`.
- **Reopens**: a look whose reader finds under `between-builders-min` minutes in which a category's or a whole feature's hold stood.

## A switch's hold of research or map work is told to the pool's log, so the minutes between two builders leave it out (2027-01-01, S3767, `finished_tasks_looked_at`)

- **Weighed**: a further attempt after S3766, not enough because left by plan: it filed the two switches as `S3767`. **The cause**: `pace/waits.rs`
  reads only what a setter logs, and the switches' setters logged nothing.
- **Taken**: `category::switches_told`, asked by `lane setting-filed`, writes a set or lifted line where a switch's category differs from what
  the log last told.
- **Rejected**: a line written by each switch's own setter: two programs, one of them the project's, and a missed one would stay missed.
- **Rejected**: `pace` reading `switches.toml`: it holds the state in force, not since when each task was held.
- **Measurements**: `measurements/2027-01-01/s3767-switch-holds/results.md`.
- **Reopens**: a look whose reader finds under `between-builders-min` minutes in which a switch's hold stood.

## Work laid onto `develop` past promotion is told beside the wait, and waits no longer from then (2027-01-02, S3778, `finished_tasks_looked_at`)

- **Weighed**: a further attempt after S2464, not enough because a case was left: it read laid work for `make promotion-wait` and left the look's
  mean and its stretches. **The cause**: three readings of when a landing reached `develop`, two of which knew `moved` lines alone.
- **Taken**: `promotion.rs` and `stood.rs` ask `waited::held`. Paperwork laid is told as `laid`, in no wait and no stretch; a merge that brings
  `develop`'s work back is no change; only a `revert` line takes a change out.
  The mends of a fixed promotion leave the count too, so `compile-min-a-change` reads 1.2 where it read 1.0 (2026-12-31), its limit unchanged.
- **Rejected**: laid work counted with the seconds it took: many such would better the mean while promotion is stuck.
- **Measurements**: `measurements/2027-01-02/s3778-laid/results.md`.
- **Reopens**: a look whose longest waits name a landing that `develop` held before, or a change on neither side of the count.

## A hold for a task ends when the task's closing is laid onto `develop`, not at the next move (2027-01-02, S3787, `finished_tasks_looked_at`)

- **Weighed**: a further attempt after S3778, not enough because left by plan: it filed `landed` of `held_off.rs` as `S3787`. **The cause**: each
  reading of when work reached `develop` knew `moved` lines alone.
- **Taken**: `waited::stood` lists what `develop` held and when, by moves, `laid` lines, the lane's own laying commits and moves by hand; `landed`
  asks it of every commit that closed the task, `make develop-fix` beside it, and passes over a closing taken out again.
- **Rejected**: `waited::held` here too: it tells of `staging`'s own line since one move, and a hold may wait days for a commit off that line.
- **Measurements**: `measurements/2027-01-02/s3787-laid-holds/results.md`: no hold had been told too long yet.
- **Reopens**: a look with a task told as held off past the time `develop` held what it waited for.
