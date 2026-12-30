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
  its tokens by source and model, the short reads that a hook or a report asks of `claude -p` among them.
- `account_never_email`: a line names the account whose week the percentage is of by its name and the first 8 characters of its id,
  never by its email.
- `unread_is_unknown`: a figure that cannot be read is the word `unknown`, never a guess or a zero, and a write that fails fails
  neither the hand-in nor the sampler.
- `filled_and_marked`: `make usage-fill` writes the lines that are missing from the transcripts that still stand, each marked `filled`,
  and names the tasks briefed with no finished hand-in.
- `reported_from_log_alone`: `make task-time-turns-and-tokens` reads this log and no transcript, and names each task or hour it lacks.
- `ttt_told_one_way`: whoever tells the GM of the tasks' time, turns and tokens shows what `make ttt SINCE=<utc> [UNTIL=<utc>]` prints: a line a task,
  and the link to the page, which is the report; `LISTS=1` prints its lists too, for whoever asks. Its turns and tokens are the usage log's, a
  step's turns the transcripts'; a task has one time, its builders' clocks, and its steps come from the event logs and the
  transcripts. Work of a hand-in over two days older than the stretch is in neither report. Every line stands alone, clear to a reader who knows the
  project and not its processes. A task's heading has its time, its number and its lines of code, of tests and not code, and under it
  its whole title. The table is of four ranks and four tasks are told; of fewer than
  4 tasks each has a column and a list headed by its number, with no rank. A told task has two lists: what it took, a figure a bullet, the machine's
  in plain words among them; then a bullet a step, in the order things happened: a time, the model's turns, compiles and test runs that began in it, which
  come to the task's own, and one plain purpose: a check what it did and what stopped it, an edit why it was made, a wait what it waited for, a command its
  purpose, by its `description` first. What one turn did is one step, each part a bullet under it, so none has 0 turns. What ran side by
  side is one group, its time by the clock on its own line
  and each of them, the step among them, a bullet one level deeper. Every step is told, however short; another builder
  taking over is a line of its own. The page tells every small step too, each a bullet with its own time, a command by its purpose and then the
  script or program that ran; and two lists, the turns and the steps that could have gone with another. No line says that time was not logged:
  a call of several is told by the part that ran, and what is
  left by the steps before and after it, its share told at the end. It names each task whose work the log lacks.
  A compile is called needless only where the crate, and every library under it, was the same as one its tree or another builder's had; one
  compiled again since a library under it changed is told on a row of its own, and one the shared cache served on neither. Each row has its seconds.

Nothing here refuses a call, so there is no escape.
