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
- `ttt_told_one_way`: whoever tells the GM of the tasks' time, turns and tokens shows what `make ttt SINCE=<utc> [UNTIL=<utc>]` prints, as it prints
  it. Its turns and tokens are that report's own; a task has one time, its builders' clocks, and its steps come from the event logs and the
  transcripts. Work of a hand-in over two days older than the stretch is in neither report. Every step over 30 s says what it was for: a check what
  it did, an edit why it was made, a command its purpose, by its `description` first. A task's heading has its number, a few words of its title and
  its lines of code, of tests and not code. The table is of four ranks and four tasks are told; of fewer than
  4 tasks each has a column and a list headed by its number, with no rank. A told task has two lists: what it took, a figure a bullet, the machine's
  in plain words among them; then a bullet a step, in the order things happened: a time, the model's turns it took (`same turn` where the step before
  it led to it too) and one plain purpose of some dozen words, with no file's or script's name, a stopped check by what stopped it, a wait by what it
  waited for, and under it what it was made of where that is worth knowing. What ran side by side is one group, its time by the clock on its own line
  and each of them, the step among them, a bullet one level deeper. Every step is told, however short, none joined to another; another builder
  taking over is a line of its own. Every step of the told tasks is in the page whose path it ends with, for finding a cause, in the same form and words, each
  small one a bullet with its own time. No line says that time was not logged: a command is told as itself, a call of several by the part that ran, and what is
  left by the steps before and after it, its share told at the end. It names each task whose work the log lacks.
  A compile is called needless only where the crate, and every library under it, was the same as one its tree or another builder's had; one
  compiled again since a library under it changed is told on a row of its own, and one the shared cache served on neither. Each row has its seconds.

Nothing here refuses a call, so there is no escape.
