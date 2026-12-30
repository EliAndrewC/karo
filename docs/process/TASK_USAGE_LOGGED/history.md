## 2026-12-29: three tasks of one evening read turn by turn (S2770)

- **Weighed**: at the GM's word, the dearest task, the 90th percentile and the middle one, and each finding counted over the evening's 106.
- **Taken**: no rule changed. S2771 is filed: a builder that waits over five minutes writes its whole context again, 25% of the 90th-percentile task,
  some 5 to 10 M of price a day: `measurements/2026-12-29/s2770-three-tasks/results.md`.
- **Rejected**: an hour's cache for builders, which over the same calls would have cost 35.4 M against 25.4 M.
- **Reopens**: another evening whose dearest tasks are dear for a cause named nowhere in that file.

## 2026-12-29: a task handed in twice within minutes has both lines whole (S2649)

- **Weighed**: a further attempt after S2351 and S2537, not enough because a plain bug: the sweep looked at each task's last line alone, so a
  repair's hand-in 6 to 12 minutes on, before the next sweep, hid the first one's (S2535, S137, S131, and S2833 after S2537). **The cause**: the
  log was read by task where the rule speaks of hand-ins.
- **Taken**: `logged_as_task_finishes`, its words unchanged: the sweep makes whole every hand-in's line that no line says the parts of. The first of two
  gets no `after` line, since the second's whole holds that work.
- **Taken**: `make task-time-turns-and-tokens` ends with the count of hand-ins never written whole, which the looks at S2351 made by hand.
- **Rejected**: the looks' figure counted by task, not by hand-in. It would read 0 and leave the first hand-in with no figures.
- **Reopens**: the trigger's case, one hand-in over two hours old never written whole.

## 2026-12-29: a call's time runs from its own start (S2619)

- **Weighed**: a first attempt. A read sent in one message with a `make` was dated by the message, so its wait was booked as reading files:
  24 calls of S2421 that ran no `make` began over 10 s late.
- **Taken**: `spend_by_rule`: a call begins at its `PreToolUse` line's time, which the hook writes as the call is about to run.
- **Rejected**: the start taken from the earlier call's result in the transcript: it cannot tell a queued call from one run beside another.
- **Rejected**: the older lines written again, so figures for hours before this landing still read high.
- **Reopens**: a look's miss on any of the three figures of the S2619 trigger.

## 2026-12-29: the tasks' time, turns and tokens are told one way (S2888)

- **Weighed**: a first attempt. The GM got three forms of the report in one day, each written by hand from a session's own scripts, and asked for one
  ("I would like for it to be standardized"); on the third: "I think this is perfect". No command printed it.
- **Taken**: `ttt_told_one_way`: `make ttt` prints that form, a table and four tasks told from start to end, each second under a step's plain name.
- **Rejected**: the form built into `make task-time-turns-and-tokens`: `reported_from_log_alone` keeps it off the transcripts, and six looks read its lines.
- **Rejected**: a row for the rest. The GM: "I don't like seeing other as a category". The shortest rows are named in one line, under 5% of their stretch
  (a GUESS), and time in no logged step is told by the steps on its two sides.
- **Reopens**: the trigger's case, a report told to the GM otherwise than `make ttt` prints it.

## 2026-12-30: the tasks' report fits a message and tells a run as the run (S3017)

- **Weighed**: a further attempt after S2888, not enough because its length was never weighed and a command was named by its first act alone. The
  report took 115,000 characters, so the session could not show the GM the breakdown he asked for;
  a command that wrote files and then ran something was told whole as "saving the edits", 4 min 32 s once; and a task whose line in the log lacked its
  first builder was told as one that "lay idle" (532 T48, 1 h 39 min for 2 h 45 min).
- **Taken**: `ttt_told_one_way`: `make ttt` tells the four tasks in one line a stretch, steps under 10 s left in their stretch's time (a GUESS), the
  whole report 15,000 to 18,000 characters; `FULL=1` tells every step. A command that writes and takes over 5 s (a GUESS; an edit takes 0.2 s) is told as
  what else it ran, and an edit made beside a longer call as that call. A task whose builders' clocks pass the log's is named with what is missing.
- **Rejected**: the long form kept as the default with the short one asked for: it was the default that nobody could show.
- **Rejected**: the report's own figure put in place of the log's: it would then differ from `make task-time-turns-and-tokens`.
- **Reopens**: a look's miss on any of the three figures of the S3017 trigger.

## 2026-12-30: the tasks' report is told in the GM's bullets, the full one in a page (S3043)

- **Weighed**: a further attempt after S3017 and S2888, not enough because the short form was still 15,000 to 18,000 characters, a line for every
  stretch, and showed commands' own text. The GM: "the full version is way too big to be useful. And like, a shorter version should be the default version",
  and of the form: "that bulleted list format where things are broken down chronologically".
- **Taken**: `ttt_told_one_way`: `make ttt` prints at most 5,000 characters and 80 lines. A task is ten bullets at the most, in the order
  things happened, the shortest joined to a neighbor (under 10 s; past six bullets, under 5% of the task; GUESS), with the largest parts under them, and
  the bullets come to its builders' clocks. The full report is written as a page under `<git common dir>/karo-ttt-pages/`, kept 7 days (a GUESS).
- **Rejected**: a task's time added up by kind of work, tried first: it loses the order, which is what he asked for.
- **Rejected**: `FULL=1` kept: it printed 115,000 characters and more to the screen.
- **Rejected**: 60 lines as the bound: the table is 20 of them, so each task had six lines and its order was lost in joined bullets.
- **Reopens**: a look's miss on any of the three figures of the S3043 trigger.

## 2026-12-30: one time a task, and no time without a name (S3059)

- **Weighed**: a further attempt after S3043, S3017 and S2888, not enough because the names knew a row's words and not its command, and because a
  line of the log that holds too much was never thought of. S1839, 6m 41s, was told as the slowest with 43m 33s, two rounds of four days before
  in its sum; 9 lines of the report said "in steps that no log names", "running the project's" or "running a script of its own"; and 3m 13s were told
  as `make target`, read out of a comment.
- **Taken**: `ttt_told_one_way`: both reports leave out a hand-in over two days older than the stretch (a GUESS) that a later line holds again; `make ttt`
  tells and ranks a task by its builders' clocks alone; a gap is told by what its command ran, a script by its text, else a program by its
  name and a target by its help line; a check and a hand-in keep
  their own bullet while there is room, and a joined bullet says each part's time. This overturns S3017's refusal of the report's own figure in place
  of the log's, which kept the two reports alike and gave the GM two times for one task.
- **Rejected**: the builders' own words for a command (its `description`): 8,602 of 80,292 commands of two days have one.
- **Rejected**: the `make` target's help line as the name of every target: written for who runs it, some begin with a verb and some with a thing. It
  stands only where the list in `short.rs` has no row.
- **Rejected**: a name for what no rule knows, "a program of its own": the plan review found it the same fault reworded.
- **Reopens**: a look's miss on any of the three figures of the S3059 trigger.

## 2026-12-30: each step says what it was for (S3061)

- **Weighed**: a further attempt after S3059, S3043 and S3017, not enough because each named a step by its kind of work from a fixed list and
  none read why it was done. The GM of the first short report: "Checks two and three is also not meaningful to me", and of S2749's trials:
  "something that is six whole minutes just described as running a script of its own is not helpful, and is in fact deeply confusing".
- **Taken**: `ttt_told_one_way`: a check is told by what it compiled and tested, an edit by what came before it, a wait as the run it was
  for, and a command by its `description`, its builder's sentence, its script's opening comment or what it ran, in that order. Every step
  over 30 s is named in its bullet; two bullets in a row do not open with one step. The bound goes from 5,000 characters to 6,000 (a GUESS).
- **Taken**: `common.md` asks a `description` of a command expected to take over 30 s and of no other, so that it costs next to no tokens.
- **Rejected**: a sentence the builder wrote after a command: it says what was found, and mostly what comes next.
- **Rejected**: a purpose guessed where nothing tells one: the report says that it is not written down, with the program's name.
- **Reopens**: a look's miss on any of the three figures of the S3061 trigger.

## 2026-12-30: one step a bullet, and every step told (S3083)

- **Weighed**: a further attempt after S3061 and S3043, not enough because both held the report to a length (80 lines, 6,000 characters) and joined
  steps till it fitted, so that 16 of the 20 bullets of 2026-12-30T07:20Z to 07:50Z held two to five steps. The GM: "It puts too much on each
  individual bullet point", and of the 10 s floor: "I actually do want to see steps under 10 seconds! The length limit was to protect against
  >100,000 character reports, and we are in no danger of reaching that from these bulleted lists".
- **Taken**: `ttt_told_one_way`: a bullet a step, in order, however short, with no bound on their number (that window: 121 bullets, 8,112
  characters); some dozen words each (a GUESS); what a step was made of, and what ran beside it, under it; a new builder on a line of its own.
- **Taken**: a purpose is read from a `description`, then from what the command ran, and only then from an "I'm" or "I'll" beside it. Any "-ing"
  sentence passed before, and "Restoring them comes first" named a wait of 229 s for a profiler. A wait that names no run is not laid to the last
  one. This overturns S3061's order, and its telling a script by any comment and a program by its name.
- **Rejected**: the reading on the way to an edit or a command as a bullet of its own: it is a part of that step, told under it from 5 s up.
- **Reopens**: a look's miss on any of the three figures of the S3083 trigger.

## 2026-12-30: each step says the turns it took, and a stopped check what stopped it (S3101)

- **Weighed**: a further attempt after S3083 and S3061, not enough because a bullet told its seconds alone, so a run of 5-second steps showed no
  cost in turns, and a refused check was told by one fixed phrase. The GM: "the whole point is to be able to see where the time goes".
- **Taken**: `ttt_told_one_way`: a bullet says its turns after its time, each turn once, in the step it began in; `same turn` where the step before
  led to it too. Over 2026-12-30T07:20Z to 07:50Z the bullets come to 59 and 73 turns; the table's 69 and 92 hold the plan reviewers' too. The
  page counts them the same way: it lost a builder's last turn where that was one row of the transcript.
- **Taken**: a stopped check names what stopped it, from the lines that the checks, the guards and the shell print; a guard's refusal or a time
  limit is no finding of a check, so the edits after it are not told as mending one.
- **Rejected**: `0 turns` for a command's second step: it reads as if nothing led to it.
- **Rejected**: a purpose guessed for a program that nothing explains: the report says that its builder did not say why.
- **Reopens**: a look's miss on any of the three figures of the S3101 trigger.

## 2026-12-30: no line says "not logged" (S3102)

- **Weighed**: a further attempt after S3059 and S2888, not enough because a command that wrote no line was given all the seconds of its call, a plain
  bug, and one phrase stood for a gap between two steps, a command known by name, and what ran beside it. The GM: "it confuses me and I don't
  know what is being communicated". Of 392 s so told over 2026-12-30T07:20Z to 07:50Z, 291 were a known command's or a script's beside one.
- **Taken**: `ttt_told_one_way`: every command that a make asked of our programs writes one line, `run`, from its make's start; a call is told by the part
  that ran; a gap by the steps on its two sides, and the closing line gives the gaps' share and seconds. `make rust-test` and `make crate-checks` tell
  the start of `make`, of each tool and the ask of staging, half of the gaps of 216 runs. The looks of S3059, S3061, S3083 and S3101 read the new line.
- **Rejected**: a new line in `make builder-checks`: every builder pays for each (S2940).
- **Rejected**: the closing line left out once the share is small: what is not known would then be hidden.
- **Reopens**: a look's miss on any of the three figures of the S3102 trigger.

## 2026-12-30: what ran side by side is a group, each small step a bullet, and a few tasks have no ranks (S3105)

- **Weighed**: a further attempt after S3102, S3101, S3083, S3061, S3059, S3043, S3017 and S2888, not enough because their forms were asked
  of the report on screen alone, and the page it links to kept the old one. The GM, of the page: "I want another level of indentation for
  parallelized things", of a line of small steps "these should be subbullets", and of a wait "I have no idea what any of this means, but it
  sounds bad".
- **Taken**: `ttt_told_one_way`: steps that overlapped are one group, its clock time on its line, each of them one level deeper, two of one
  name told apart by their crates or their number, and one that lies wholly inside another's time too, unless it is a part of it. Over
  2026-12-30T07:20Z to 07:50Z the page's 59 lines "at the same time" and its 46 lines "together", of 206 things, became bullets of their
  own.
- **Taken**: each heading of the page is what its steps were for, in the screen's own words, a wait by what it waited for. The machine's
  figures stand once a task, by builder, in the list of what the task took, and no longer on each step: 62 headings had held them.
- **Taken**: fewer than 4 tasks are told by number, a column each: the GM, "shouldn't show the same data in multiple columns".
- **Rejected**: every step of a check in one group with the plan review that ran beside it: twenty steps that came one after another would
  read as side by side. The builder's own work is one member of that group, its steps under it.
- **Rejected**: whatever lies inside a longer step's time told as its part: 21,745 test runs of 2026-12-28 to 30 stood so inside another's,
  each of another crate.
- **Reopens**: a look's miss on any of the three figures of the S3105 trigger.

## 2026-12-30: a compile that was needed is not called needless (S3106)

- **Weighed**: a further attempt after S2888, not enough because a plain bug: its two NEEDLESS rows held a crate by its own text alone, so one compiled
  since a library under it had changed counted, and one the shared cache served. The GM, of 41 at the greatest: "these numbers look REALLY bad". S2120
  had mended the same fault in `make pace` on 2026-12-27, and `make ttt` was written after it without that.
- **Taken**: `ttt_told_one_way`: a crate is held by its own text and those of every library under it, as its tree last made them, a tool's build
  among them and a change of tests alone left out. S2431's 41: 16 compiled over a changed `event_log`, 8 served, 1 whose text went and came
  back, 16 needless (11.6 s). Seconds stand beside crates, and what a changed library cost has a row of its own.
- **Taken**: those 16 are left. One run asked with `FRESH=1`, for a profiler, made them, and `BUILDER_TREES_FROM_POOL.comments_compile_nothing` has it compile
  every file whose comments moved. Of 14 tasks it is the one with a needless compile that has any seconds.
- **Rejected**: `FRESH=1` held to the crates it is asked of: a red run sends a builder to it for the true line numbers of the crates below too.
- **Rejected**: tests that another builder's tree had counted as missed: no cache keeps a test program.
- **Reopens**: a needless row at 10 s or more a task in the middle, or a look's miss on any of the three figures of the S3106 trigger.

## 2026-12-30: each line of the report is clear alone, and the page is the report (S3108)

- **Weighed**: a further attempt after S3105, S3102, S3101, S3083, S3061, S3059, S3043, S3017 and S2888, not enough because the rule was too loose: it
  asked for a purpose a step and for plain words, and never that a line be clear to a reader who does not know our processes. The GM, of "keeping its output
  for that": "confusing even when reading the bulleted items above and below"; of "2.1 s: check run (0 turns)": "how would it be 0 turns?".
- **Taken**: `ttt_told_one_way`: every line stands alone, each logged step of a `make` in words of its own, a test red where one has none. What one turn did is one
  step, its parts under it: 30 of 104 steps had said 0 turns, now none. The whole title stands under a task's heading.
- **Taken**: turns, compiles and test runs are counted where they began and come to the task's: 59 of S2457's 69 turns had a step, and the
  other 10, its reviewer's, are now said. A hand-in that a
  builder's own script asked for is told as one: S2457's had read 0 s. A compile whose every crate the shared cache had ready is none.
- **Taken**: the terminal gets a line a task and the page's link, the lists by `LISTS=1`: the GM, "you won't need to dump the contents into the
  terminal". The looks that read a figure off it ask with `LISTS=1`.
- **Rejected**: the counts told only where a step has more than one: a reader who adds them up would have to know that.
- **Reopens**: a line that the GM asks about, or a look's miss on any of the three figures of the S3108 trigger.

## 2026-12-30: a cut command shows whole under the mouse, and a model reads a text form (S3116)

- **Weighed**: a further attempt after S3108, S3083 and S3043, not enough because the rule was too loose: it gave the GM the page and named no form for a model,
  which read the page's 66,923 characters, tags and all. The GM: "you always (in an enforced way) read the cheaper version".
- **Taken**: `ttt_page_for_the_gm`: `make ttt` writes the text form beside the page, in two levels. Of S2457 and S2431 the first is 11,046 characters, the second
  204,581 with every whole command, the page 247,177. `ttt-page-hooks` refuses a model's read of a page: of 60 past commands that name the
  folder it stops the 41 that read one.
- **Taken**: `ttt_shows_where_time_goes`: what a line cuts stands whole under the mouse. S3108 took a command's own line off the page; it is not back on the line.
- **Taken**: `ttt_told_one_way`: inline code, six colors of times and links to tasks, in `look.rs` alone, the address from `.settings/project/names.toml`.
- **Taken**: the aims are five rules of their own, `ttt_line_clear_alone`, `ttt_nothing_reads_wrong` and `ttt_together_stands_together` among them; they had stood in
  history lines or nowhere.
- **Rejected**: one level of text without the tags: they were 24% of the page, and its small steps most of the rest.
- **Reopens**: a look's miss on any of the three figures of the S3116 trigger.
