What each task took in time, turns and tokens is logged as it finishes, by rule, beside the week's usage and its account

The log is `<git common dir>/karo-events/usage/usage.jsonl`, one JSON line an entry, never committed. Its fields:
`rust/gate/crates/measure_usage/src/measure/usage_log.rs`.

- `logged_as_task_finishes`: the memory sampler adds one line for each `make builder-done` that ended its tasks, read from the pool's log at its next
  sample, with the hand-in's time, the week's usage percentage and its account; the hand-in itself writes none. Ten minutes on it writes
  that line again, whole, with the tasks' turns and tokens up to the hand-in. A hand-in refused, one run with `ONTO_STAGING=1` and one that
  only waits on another task add none.
- `spend_by_rule`: the whole line also says what they went on, by agent, activity and category of minutes, and what held the task up
  or ran beside it, read from the transcripts by
  fixed rules, never by an agent.
- `later_work_its_own_line`: work after the hand-in is an `after` line holding that work alone, written by the memory sampler. A repair
  or a fix round is a task of its own, its `for` naming the tasks it mended.
- `week_and_hours_logged`: the sampler adds a line without a task when an account's percentage moves, and one for each finished hour,
  its tokens by source and model, the short reads that a hook or a report asks of `claude -p` among them, and what of them API keys paid for.
- `account_never_email`: a line names the account whose week the percentage is of by its name and the first 8 characters of its id,
  never by its email.
- `unread_is_unknown`: a figure that cannot be read is the word `unknown`, never a guess or a zero, and a write that fails fails
  neither the hand-in nor the sampler.
- `filled_and_marked`: `make usage-fill` writes the lines that are missing from the transcripts that still stand, each marked `filled`,
  and names the tasks briefed with no finished hand-in.
- `reported_from_log_alone`: `make task-time-turns-and-tokens` reads this log and no transcript, and names each task or hour it lacks; the
  size of a change, which the log does not hold, is from its hand-in, or git.
- `ttt_shows_where_time_goes`: `make ttt` is for seeing where the time goes: every step is told, however short, and nothing is dropped to look tidy; what a
  line has no room for stands whole behind it, under the mouse.
- `ttt_line_clear_alone`: each line is clear alone to a reader who knows Claude Code and the project, not our processes: what a thing was for first,
  then the program that ran. A script's file is told as the script it is, by one name each time it runs, never by words of its text; the model's own
  time opens with `the model`. No bullet of the page is longer than one line. Time in no step says what the program did in it, or
  `unaccounted for`, never the steps beside it.
- `ttt_nothing_reads_wrong`: nothing on it makes a reader ask how that can be: parts come to their wholes, but for rounding at a tenth of a second, no
  step has 0 turns, and no line says that time was not logged.
- `ttt_together_stands_together`: what ran side by side is one group, its time by the clock on its own line, and each of it a line one level deeper.
- `ttt_page_for_the_gm`: both forms are `REPORT_TO_GM_READS_ALONE.text_form_for_models`'s; `make ttt TEXT=<the page's name>` is each task's totals and steps, and with
  `STEP=<task>[.<n>]` what they were made of. Both are made from the same text.
- `ttt_text_short_unless_asked`: that text form joins two or more steps in a row, each under a second and none failed, into `1.1s 17 misc actions`,
  and holds no command's text, no list of what could have gone together, no machine's figures over all the tasks and no table of ranks. Its last
  line names `FULL=1`, which prints them all. The page keeps every one.
- `ttt_one_piece_one_line`: a step made of one piece, at any depth, has no line under it, on the page and in the text: its own line says what the
  piece alone told, that it was the model's own time or the command that ran.
- `ttt_page_never_written_over`: a page that stands is never written over: the same report gives it again, another of the same times has a name of
  its own (`-2`), and the pages that a builder's tree asks for stand in its task's scratch.
- `ttt_told_one_way`: whoever tells the GM of the tasks' time, turns and tokens shows what `make ttt SINCE=<utc> [UNTIL=<utc>]` prints: a line a task,
  and the link to the page, which is the report; `LISTS=1` prints its lists too, for whoever asks. Its turns and tokens are the usage log's, a
  step's turns the transcripts'; a task has one time, its builders' clocks. Work of a hand-in over two days older than the stretch is in
  neither report, and a task whose work the log lacks is named. The table is of four ranks and four tasks are told; of fewer than 4 tasks each has a
  column and a list headed by its number, with no rank. A task's heading has its time, its number and its lines of code, of tests and not code, with the files of the first two,
  and under it its whole title; then two lists: what it took, a figure a bullet, the machine's among them, and a bullet a step in the order things
  happened, with the model's turns, compiles and test runs that began in it, its parts under it, and another builder taking over a line of its own.
  Last, the turns and the steps that could have gone with another. A compile is called needless only where the crate, and every library under it, was
  the same as one its tree or another builder's had. Commands, files and targets stand in inline code, a time in one of six colors by its length, a
  task's number is a link to its file on `develop`: `ttt/look.rs` finds them, the colors are `page.jinja`'s, and none of it is in the text form.

A model's read of a page is refused (`ttt-page-hooks`); `TTT_PAGE_OK="<why>"` lets a Bash command look at the page's own form. Nothing else here refuses a
call.
