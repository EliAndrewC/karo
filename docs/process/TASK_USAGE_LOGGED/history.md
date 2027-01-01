## 2026-12-30: a command's logged start holds what its make ran before it (S3129)

- **Weighed**: a further attempt after S3105 and S3113, not enough because of a plain bug: `part_of` knew the `run` line of a whole `make` and not a command's
  `:start`, which reaches back to the same moment; and each program reads that moment for itself, up to 0.010 s apart, so that `run` over `run` failed too.
- **Taken**: `ttt_together_stands_together`: both hold what their `make` did inside them, the launcher's lines too, which name no run, and an overlap with
  either under 0.015 s is none. Of 64 groups in 2026-12-30T17:30Z to 20:30Z, 20 held a command and its own parts, and none does now; the other 44 stand.
- **Rejected**: a start logged from the end of the program before it: the lines already written would still be told wrong, and a command would have seconds
  with no name where no other program logs.
- **Reopens**: a look's miss on any of the three figures of the S3129 trigger.

## 2026-12-30: a fresh reader reads each line of the page, and what it did not understand is worded again (S3121)

- **Weighed**: a further attempt after S3108 and S3124, not enough because nothing had tried the rule: that a line is clear alone was judged by those who
  wrote it. A fresh Sonnet reader of 2026-12-30T07:20Z to 07:50Z marked 81 of 453 lines unclear. The GM, of S3108's page: "confusing even when reading the
  bulleted items above and below".
- **Taken**: `ttt_told_one_way`, by `ttt_line_clear_alone`: those lines worded again, and read by two more: 57 of 409 unclear, then 12
  (`measurements/2026-12-30/s3121-fresh-readers/results.md`). A step that waits says for what before its name; a wait's row names its command; a guard's refusal
  is told as one; a takeover says why and that its gap is in no figure; what a report was is told by its `make`.
- **Taken**: three lines that told a wrong thing: tests that had passed on the same code were told as tests that none reaches; the list of what is not on staging yet
  as the look for the next task; and that look had no name.
- **Rejected**: a reader started by `make ttt` itself: some 40,000 tokens a page, for words that change with the code alone.
- **Reopens**: a line that the GM asks about, or a look's miss on any of the three figures of the S3121 trigger.

## A read of line ranges waited for the search that printed their numbers (2026-12-30, S3151, `ttt_together_stands_together`)

- **Weighed**: a further attempt after S3105 and S3113, not enough because other: they told what ran at once, and this is which turns could have.
  **The cause**: `turns` in `story.rs` knew a wait by new names alone, and a line number is no name.
- **Taken**: `gave_lines` in `given.rs`: a range waited where it holds a line number that the answer before first printed, of the file the range
  reads. 26 of 130 reading turns told as joinable, over 102 builders, are now told as waits.
- **Rejected**: every range after a search: 48 more turns read ranges that no number of the search was in, and those could have been joined.
- **Rejected**: any number of the answer for any file: it took reads from line 1 and numbers of other files for waits.
- **Measurements**: `measurements/2026-12-30/s3151-line-ranges/results.md`, which also puts the figures of S3141 right.
- **Reopens**: a look's miss on any of the three figures of the S3151 trigger.

## S3060, the first look's follow-up to S3017, withdrawn with nothing changed (2026-12-30, standalone S3060, `ttt_told_one_way`)

- **Weighed**: a further attempt at `ttt_told_one_way`, filed because look 1 at S3017 read its figure `unbroken` as 15.7%, above its line of 15.
  **The cause**: a command that wrote no line was given all the seconds of its call.
- **Taken**: withdrawn as already built: S3102, landed after that look, has each command write a line and tells a call by the part that ran. The look's own
  window, 2026-12-30T05:10:50Z to 06:13:15Z, read again gives 4.3%, and up to 20:32Z 1.9%.
- **Rejected**: a further change to the report: S3102 had taken the cause away.
- **Reopens**: the figure above 15 over a window that begins after S3102 landed.

## A script is told as the script it is, and the model's own time as the model's (2026-12-31, S3222, `ttt_line_clear_alone`)

- **Weighed**: a further attempt after S3061, S3083, S3108 and S3121, not enough because the rule was too loose: it asked for a purpose, and any word of a script's
  text could give one. **The cause**: a purpose guessed from words, with nothing to say that it was a guess. The GM read `16.2 s: reading the plan
  (first.py)`: "I don't understand why reading the plan would take 16 seconds". The script went through the transcripts and held `make plan-section` in a pattern.
- **Taken**: `ttt/script.rs`: a script's file by its name and its opening comment, the same each time it runs; with no comment, a script and no more. `common.md` asks a
  builder for that line, after the GM's "they will need to, I guess, label their scripts in some way". Of 21 rows on
  two pages 18 were named by such words, and none is now. The builder's own `description` still comes first.
- **Taken**: every row of the model's own time opens with `the model`, the page says once what that is, and a task that is a measurement says so under its title.
- **Taken**: a command that saves edits and runs something is named by each; the hand-in's ticking says what closing a task does.
- **Rejected**: what a script opens or does, read from its paths and calls: built first, and taken out as the guess that failed, in better words.
- **Rejected**: a script without its comment line refused: the task says refused nowhere, and the report says plainly that it does not know.
- **Rejected**: the builder's sentence beside a command as a script's name: one script then has a name a run.
- **Reopens**: a line that the GM asks about, a look's miss on any of the three figures of the S3222 trigger, or S3230 counting more than 12 of 409.

## A fresh reader did not understand 114 of 537 lines (2026-12-31, standalone S3230, `ttt_line_clear_alone`)

- **Taken**: the count alone, no change to the page: 21.2% not clear against 2.9% at S3121's last reading, over another window and by one reader
  (`measurements/2026-12-31/s3230-fresh-reader/results.md`). The lines are a follow-up task's.
- **Reopens**: the follow-up's reading of the page as it then stands.

## Work only brought onto staging is no hand-in, and a compile that failed is counted (2026-12-31, S3234, `ttt_nothing_reads_wrong`)

- **Weighed**: a further attempt after S3222, S3108, S3121, S3124 and S3102, not enough because of a plain bug: they worded names again, and none asked what a target's variables change or what
  a failed build logs. The GM, of S3154: "Why are we compiling as part of the hand-in?". **The cause**: a step was named by its `make` target alone, and a
  count that the log leaves out was read as 0.
- **Taken**: `make builder-done` with `ONTO_STAGING=1` is told as bringing the work onto staging, an edit after a conflict as mending it, a command of two things by both, and
  the time after a `make` ended by the commands that follow it. The table's `handing in` holds true hand-ins alone.
- **Taken**: a failed compile counts once a run, the crates it finished among the crates, with a row of its own in the table. Before, 60 of 70 runs with one showed none.
- **Rejected**: every failed build line counted: cargo is asked again for its words, so one failure would be told as two.
- **Rejected**: naming the crates that did not compile: the log marks a crate that was never begun the same way, so the report says `left unfinished`.
- **Measurements**: `measurements/2026-12-31/s3234-onto-staging/results.md`.
- **Reopens**: a step the GM reads as something else than it was, or a look's miss on any of the three figures of the S3234 trigger.

## The text form is short unless asked, a step of one piece is one line, and a page that stands stays (2026-12-31, S3231, `ttt_text_short_unless_asked`)

- **Weighed**: a further attempt after S3116, not enough because the rule was too loose: it asked that a model read a text form, and that form held all that the page
  does. **The cause**: one text was made for two readers. The GM likes every step on the page; of the text: "I don't think that it is efficient for you
  to be reading all of that, at least not by default".
- **Taken**: `ttt_text_short_unless_asked`: made as it is read, from the report's own text kept beside the page, with each step's exact seconds, so that the
  sums are of what was measured. The four tasks told of 2026-12-30T22:09:31Z to 2026-12-31T03:16:12Z are 49,573 characters for 199,770, 24%
  (`measurements/2026-12-31/s3231-short-form/share.sh`). `FULL=1` has the rest, and the looks that read each step ask for it.
- **Taken**: `ttt_one_piece_one_line`, on the page too: the GM, "it just doesn't get sub-bullets at all".
- **Taken**: `ttt_page_never_written_over`: at 05:21Z a builder trying its change asked for the times of the page that the GM was reading, and usage that had
  come in since put other tasks in it.
- **Taken**: out of the short form go the names of what could have gone together, which S3123 had put there, and the short steps told one by one, S3083's: the
  GM's word for a model's read. The page and `FULL=1` keep both, and the last line says what is left out.
- **Rejected**: a failed step joined into the count: it is what a reader looks for (a GUESS, the GM's 18 had none).
- **Rejected**: the table of a column a task, of fewer than four, left out with the table of ranks: the GM named the ranks alone.
- **Rejected**: a line for a group side by side folded into its step: it says that its parts overlapped.
- **Reopens**: a model that needs `FULL=1` for most of its reads, or a look's miss on any of the three figures of the S3231 trigger.

## A script's text is refused only where the script opens the page it names (2026-12-31, S3239, `ttt_page_for_the_gm`)

- **Weighed**: a first attempt at this trouble: S3231's script that wrote Rust tests was refused. **The cause**: `shows` took any
  mention of the folder or a page in a run heredoc for a read, by the rule meant for a search command's folder.
- **Taken**: `opened` in `ttt_page_hooks.rs`: a path counts where a call that reads is handed it, as written or by a name given it.
  The same reading serves `python -c` and `perl -e`. A shell's heredoc is read as commands.
- **Rejected**: dropping only the bare folder from the body's reading: a test naming a full page path, as the hook's own do, stays refused.
- **Reopens**: a page read by a script through a call that `CALLS` does not name, or a test's text refused again for a call it holds.

## The page opens with where the builders' time went, at work or a place empty and why (2026-12-31, S3347, `ttt_line_clear_alone`)

- **Weighed**: a first attempt at this trouble: S3222 and those before it made each line of a task's story clear, and none told of the time between tasks. The
  GM: "are we losing builder minutes to things that could be easily sped up? ... because it doesn't actually show up in our numbers for individual
  tasks?". **The cause**: the report starts from the tasks finished, so time in which nobody worked is in no line of it.
- **Taken**: `ttt/places.rs`: the builder count in force times the time, each moment of it a builder at work or a place empty. At work by the
  transcripts, which give the same minutes as the page's tasks; empty by the runner's own line on its empty places.
- **Taken**: that line (`run/empty.rs`) counts what the tasks left stand on: another task, files of one at work, the GM's go, a hold, a failed start.
  Of 1639 empty minutes on 2026-12-31 it had left 1564 with no cause that could be told.
- **Taken**: with three places empty and one task that waits, one place stood empty for the wait and two for want of tasks.
- **Taken**: a repair is told beside the sum, as the runner starts it beside the count and the place stays open for a task.
- **Taken**: `make tree-idle` is gone: it read builders that the session started by hand, and there are none now.
- **Rejected**: the pool's log for the time at work: it has 1784 minutes for the transcripts' 1773, and its ends are not the page's.
- **Rejected**: an aim for the empty minutes: work started only to fill a place gains nothing, and the page says so.
- **Measurements**: `measurements/2026-12-31/s3347-builders-time/results.md`.
- **Reopens**: a line that the GM asks about, or a look's miss on any of the three figures of the S3347 trigger.

## The page's every word, its order and its look stand in files, changed with no build (2026-12-31, S3355, `ttt_line_clear_alone`)

- **Weighed**: a further attempt after S3121, S3222 and S3230, not enough because left by plan (a step of a job cut into steps): each line that was not clear was a
  change of Rust, so S3121, mostly a rewording, changed 14 Rust files. **The cause**: the words stood in the code that finds the figures.
- **Taken**: `.settings/ttt/`: `report.jinja`, `page.jinja` and `words.toml`, by the way of the status line (`measure/template.rs`). The words that the text form
  knows its place by stand in `words.toml`, so that a rewording does not lose it a list.
- **Taken**: a built-in copy of the three, for a tree with none and a key newer than the file. It may fall behind the files: the files are what is shown.
- **Taken**: every sentence, not the headings alone: the program asks which sentence a text is by its key, so that a rewording breaks nothing that reads it.
- **Rejected**: the files built into the program: a change of a word would then compile and run the crate's tests.
- **Reopens**: a change of the page's order, table, headings, colors or step names that needed a build.

## A task's time begins with its brief and its builder's start, its first two steps (2026-12-31, S3376, `ttt_line_clear_alone`)

- **Weighed**: a first attempt at this trouble: S3347 told these seconds, but as a place that stood empty. The GM: "if that is part of what it takes to work a
  task, then maybe that should show up in the TTT report for the task itself". **The cause**: a builder's clock began at the first row of its transcript.
- **Taken**: `ttt/brief.rs`: the pool log's `brief` line of the builder's tree, and the event log's run of `make builder-brief` around it, for the task's
  story and for the account of the builders' time, so that what is left between two tasks is the noticing and the choosing.
- **Taken**: a brief whose run is not logged is one step with the start, named by both.
- **Rejected**: the pool log's line alone: it is written up to 8 s after the brief began, and says no end.
- **Rejected**: the same start for `make pace` and `make task-time-turns-and-tokens`: they read the usage log, whose earlier lines have no such time, and a look
  held against those would show a rise where there is none. The page says that they begin at the first word.
- **Measurements**: `measurements/2026-12-31/s3376-brief-counted/results.md`.
- **Reopens**: a line that the GM asks about, or a look's miss on any of the three figures of the S3376 trigger.

## The promotion report lays its steps by the time report's own rule, and a column is one promotion (2026-12-31, S3378, `ttt_line_clear_alone`)

- **Weighed**: a further attempt after S3354, not enough because a case was left: it took the time report's page and its repairs, not its layout. The GM: "There is stuff that is
  running at the same time that is at the same level of indentation", "I still don't see how we get to 17 minutes from that". **The cause**: a layout of its own that listed the
  logged steps as they came, and a table each row of which was ranked by itself.
- **Taken**: `ttt/overlap.rs`: what ran together is one function that both reports call; `promotions/laid.rs` lays a check's steps and its gaps by it, so that each level adds up.
- **Taken**: a repair's steps are read from the function that writes the time report's page, groups and all.
- **Taken**: a step inside another's time stands beside it: the checks run many at a time, and the log does not say which suite a compile was of.
- **Taken**: a red run's checks stand where they ran. They were laid back from the log's line, which waits for a look at `develop`: 3 min 48 s late for check-5108.
- **Taken**: each of the four columns is the promotion of that rank by its whole time. The rows ranked by themselves are a second table, closed.
- **Rejected**: the shared cache's span as a step: it stands around the compiles and tests, and its middle was neither its start nor its end.
- **Measurements**: `measurements/2026-12-31/s3378-promotion-sums/results.md`.
- **Reopens**: a line of the page that the GM asks about, or a look's miss on any of the three figures of the S3378 trigger.

## Times of what ran at once are told by the clock, and a coverage compile is a compile (2026-12-31, S3410, `ttt_nothing_reads_wrong`)

- **Weighed**: a further attempt after S3059, S3234, S3105, S3113 and S3129, not enough because a case was left (S3059 mended a task's whole time alone) and of a plain bug in the others: S3234 read the steps `build` and `check` alone, and the
  groups added up all of one name that stood in them. The GM, of S3324's page: "These times look so high that they seem bugged". **The cause**: tests run five at a
  time were added up, 15 min 54 s inside a step of 10 min, and the step `cover-build` was no compile to `Step::is_build`.
- **Taken**: `sides.rs`: every thing told beside another has its time by the clock, a moment of several counted once, with the sum after it, said to be one, where it is over 1 s more.
- **Taken**: a coverage compile counts where it made a crate or failed; a failed group, its crates asked for again and the second line of one stopped are one. A coverage run
  is a test run. S3324 has 26 compiles, not 10, and 22 test runs, not 6.
- **Taken**: the rebuilds of our own checking tool have a line and two rows of their own, their crates taken out of the task's.
- **Rejected**: every coverage line that made a crate counted: one failed group of twelve crates would be told as up to thirteen compiles.
- **Rejected**: the sum left out: it is the work that was done, and says why the machine was busy.
- **Reopens**: a time that the GM asks about, or a look's miss on any of the three figures of the S3410 trigger.

## A wait is named by the file it waits on, else by the builder's own words (2027-01-01, S3500, `ttt_told_one_way`)

- **Weighed**: a further attempt after S3061 and S3083, not enough because a case was left: a wait was named only by a background run's id or by `pgrep -f`,
  and a step of two waits named both in its title and neither in its row. **The cause** of both: most waits name a log or a pid file, and each has a
  description that was not read.
- **Taken**: the run whose command holds the file; else the wait's description; else, as before, the last run that went on. A row names all its step waited for.
- **Rejected**: a file of the tree or the system as a name: any command may hold it, and the wait would be laid to a wrong run.
- **Measurements**: `docs/process/CHECK_OUTLIVES_ITS_CALL/measurements/2027-01-01/s3500-waits/results.md`: 67.9 min with no name before, 0.1 after; and
  `measurements/2027-01-01/s3500-unnamed-waits/results.md`: 15.4% of the waits' minutes on 71 pages before.
- **Reopens**: a wait on the page laid to a run it was not for.
