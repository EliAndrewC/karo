## The shared cache's span over a build is no step of the page (2027-01-01, standalone S3502, `ttt_told_one_way`)

- **Weighed**: a further attempt after S3355, not enough because the span was still told wherever no other step stood. **The cause**: `ttt/story.rs` named
  every such second "starting or stopping the shared compile cache", while `cache-stop` takes 0.16 s at the median (event log, 2026-12-31T22Z to 05:42Z).
- **Taken**: no moment is booked to `shared-build`; what it alone covered is a gap, told as other gaps are.
- **Rejected**: renaming the row: the span holds no one thing that a name could say.
- **Reopens**: gaps between a build's steps that the page cannot account for, over what it told before.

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

## Only the breakdown's own pages and asks are in the count of asks not met (2027-01-01, S3508, `ttt_told_one_way`)

- **Weighed**: a further attempt after S3019, not enough because of a plain bug: `make ttt-shown SINCE=2026-12-29T22:49:36Z`, run 2027-01-01, gave 9 of 15 asks not
  met, and three of the 9 were of the promotion report: the GM's ask for it at 2026-12-31T20:59, their ask for a breakdown of promotions at 19:14, and an
  answer at 21:09 judged by its page. **The cause**: `asked.rs` was written when `make ttt` alone wrote to `karo-ttt-pages`; S3354 and S3380 brought other reports there.
- **Taken**: `of_ttt`: a page is the breakdown's by its name, `ttt.` or, before S3380, the date. A sentence that names the promotion, validation or usage
  report and not the breakdown is no ask for it; a breakdown of promotions, with no task named, is printed as doubtful.
- **Taken**: measured 2027-01-01 by `make ttt-shown`, from 2026-12-31T18:00Z to 22:00Z: 3 of 3 asks not met before, 1 of 1 after, and the 11 asks of the 43 hours
  before read as they did. The one left asks for the breakdown of a gap between builders, which no report's name tells apart.
- **Rejected**: a page told by its headings: a promotion report has a heading and a list of steps too.
- **Rejected**: the names of the other reports read from the folder: its pages go after 7 days, and an older ask would be judged otherwise then.
- **Reopens**: a line of `make ttt-shown` that is of another report, or the GM asking for a report by a name that `ANOTHER` lacks.

## The short lists say a gap as the page does, without when it began (2027-01-01, S3509, `ttt_told_one_way`)

- **Weighed**: a further attempt after S3124, not enough because a case was left: it gave each gap's row its start time as a key and took that off in `Stretch::shown`, which the
  page alone asks. **The cause**: `under` in `ttt/short.rs` reads the same rows by words of its own and did not ask `story::is_gap`. A hand-in with gaps of 6 s and 3 s said
  "6s: unaccounted for@2.000", and the second was told nowhere.
- **Taken**: `under` says the plain words for such a row, so the gaps of one step are one line with their seconds added: "9s: unaccounted for".
- **Rejected**: the start time left out of the row's key: the page counts the gaps and gives a long one a bullet of its own by it.
- **Reopens**: a line of `make ttt LISTS=1` that holds `unaccounted for@`.

## The rows of crates compiled again count coverage compiles, each held against coverage compiles alone (2027-01-01, S3415, `ttt_nothing_reads_wrong`)

- **Weighed**: a further attempt after S3410, not enough because a case was left: it took coverage compiles into the totals and filed these rows as this task. S3324's page
  said 374 crates compiled and 48 again, and none of its 403 coverage crates had been looked at. **The cause**: `Line::makes` names the steps that make crates, and
  `cover-build` is not one, nor did `lines::read` give a line of it that `make rust-recheck` asked for.
- **Taken**: `recompiled.rs` reads the coverage compiles, with texts and earlier makes of their own, since they are made with other flags in a build directory of their own.
  S3324: 150 again for a changed library, not 48, and 11 needless, not 0.
- **Taken**: a library of a coverage compile is needless only where its tree still held it, as tests are: no cache keeps one.
- **Taken**: what a build compiled again is counted once where two lines have one beginning, as a stopped coverage group has.
- **Rejected**: `cover-build` added to `Line::makes` or to the steps that `lines::read` gives: `make pace` reads both, and holds builds alone to its limits.
- **Measurements**: `measurements/2027-01-01/s3415-cover-again/results.md`.
- **Taken**: of the notes judged again (S3625): Answers RN-159 with `spend_by_rule`. Answers RN-159 with `week_and_hours_logged`.
- **Reopens**: coverage compiles served by the shared cache, or a look's miss on any of the three figures of the S3415 trigger.
