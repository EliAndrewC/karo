# `.settings/sheets/` - what a setting's value is judged by

Load this file when: you write or change the sheet of a setting, or read one after its value was set.

A setting that is tuned has a page here, `<setting>.md`, and its row of `.settings/knobs.json` says `"place": "sheet"`: the page and
the word come and go together. Settings judged alike share one: `"place": "sheet: <page>"`, as
[model-and-effort.md](model-and-effort.md) is for the builders' model and effort, and for the agents' rows too. A setting whose row says `general` is judged by [general.md](general.md). A row that says `never moved: <why>` needs neither.

## The form of a sheet

`make trials` reads the page, so the four columns and their words stay as they are, and a test asks that each sheet can be read:

| figure | part | command | counts from |
|---|---|---|---|
| what is measured, with its unit | `judged by`, `must not get worse`, `names the next value` or `explains` | the exact command, its hours left open as `<from>` and `<to>`; or, of one that takes both sides at once, as `<before>` and `<after>`, run at the look alone | the smallest difference that counts as one, first in the cell as a number or `<n>%`, with `GUESS` or where it was measured |

- `judged by`: a value is kept or taken back on these figures alone, the five that `make how-sure` reckons, named as on the other sheets. A
  setting that does not bear on tasks landed is judged by the price of a finished task alone, its sheet saying why. One that needs another
  figure names it, and the tool learns to reckon it in the same task.
- `must not get worse`: the price of a finished task and the reds of a hundred handed in, on every sheet; where the
  price judges, the minutes of a compiled task stand here in its place. They choose no value, and a gain that
  costs one of them is told as a trade.
- `names the next value`: the lines by which the look says UP, DOWN or STAYS beside its word, as on [compiler-places.md](compiler-places.md), the one sheet that has them; all four or none.
- `explains`: what tells you what to mend. No wait and no kill sends a value back by itself.

Under the table, in this order, each a heading of its own:

1. **Span**: first the line `Look after: <n> hours`, by which the tool takes its look. Then, before the trial, the smallest difference that would matter, and how long a run must be to show it: `make how-sure
   MATTERS=<it>` reads the scatter of the week before. After it, the word of `make how-sure MATTERS= BEFORE= AFTER= COUNTS="<old> <new>"`.
2. **Other settings that do affect a trial of it**: each with the reason, as `` - `<setting>`: <reason> ``. A change of one named here spoils a
   running trial, and of any other does not, where nobody answers.
3. **Past trials**: `make trials SET=<setting>` lists them, from `.tooling/logs/setting-trials.jsonl`. Those from before the tool (529 T11) stand on the sheet,
   a line each. A trial whose figures were not taken says so; they are never filled in afterwards.

## Before a trial: is one owed?
<!-- PROCESS: SETTING_CHANGED_WITHOUT_TASK.result_stands_while_near -->

Three questions, answered from `make settled SET=<setting> TO=<value>` in the reason of the set:

1. **Is this settled?** SETTLED: set the value by that answer, with no trial of your own.
2. **What has moved since?** OWED AGAIN names each figure, then and now. The old answer is not relied on.
3. **Would another answer change what we do?** Each answer says what it decides. Where nothing would change, no trial is run.

WHEN THE KIND OF WORK CHANGES, ask it again of `builders` and `compiler-places` by yourself: validation switched on or off, an overhaul that
runs coverage, guard suites run by builders. The first `make settled` tells by itself, where the setting's sheet names `validation`: the lane's log says
whether it ran, its setting and `make lane-hold` alike. The last two are no setting: they show as the waits an answer held under.

The look keeps the figures of a trial it judges. A trial by turns, or one judged by hand, is added to `.settings/results.json` by whoever ran it.

## What a set does by itself

<!-- PROCESS: SETTING_CHANGED_WITHOUT_TASK.trial_looked_at -->
Every command that sets a setting opens a trial of the value (`FIRST="<compiled|documentation|research>"` says which kinds are put first for
now), starts this page's commands over the hours before, and prints each trial running on another setting with the command that answers for
it. The lane's runner takes the look after the hours named, and tells the session only of a loss or of a squeeze that nobody asked for.
A trial that a test, a mistake or a restore opened judges nobody's decision: `make trials SET=<setting> VOID=<utc of its set> WHY="<what opened it>"`
closes it with no look, and `make trials` lists it with the reason. Never for a trial whose figures are unwelcome.

## Hours stood still

<!-- PROCESS: SETTING_CHANGED_WITHOUT_TASK.trial_looked_at -->
A sheet with the line `Left out: the hours stood still` under its span has them cut out of both sides, and its look put off by as much, a day at
most (GUESS). They are stretches of ten minutes or more (GUESS) in which the runner was stopped, or no pool tree was held and nothing handed in. What the logs do
not show, as a move of the clone with trees still held, is given by hand: `make trials STOOD="<from>..<to>" WHY="<what stood still>"`. Not for a sheet of
research work, which goes on with no builder.

## How a value is judged

<!-- PROCESS: SETTING_CHANGED_WITHOUT_TASK.judged_by_kind -->
`make tasks-landed SINCE= UNTIL=` prints the seven figures: tasks landed an hour in all, compiled, documentation and research, the middle
minutes of a compiled task, the price of a finished task and the reds of a hundred handed in. Two sides are compared by `make how-sure MATTERS=2 BEFORE= AFTER= COUNTS="<old> <new>"`, once with each `FIGURE=`.

- **Before any of it, the power cap**: where the processor's mean power cap was 1.1 times apart or more between the two sides, a trial that tasks landed judge is NOT JUDGED, and `make how-sure` says NOT COMPARED above its
  word. Ask again by hand over hours of both sides at one cap (`make sampler-report` prints a span's), and open no other trial meanwhile. The price and the reds do not go with the speed and are judged all the same.
  <!-- PROCESS: DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load -->
- **No kind put first**: the total judges. Where it is not WORSE but compiled tasks or their minutes (`FIGURE=compiled`, `FIGURE=minutes`)
  are, that is a squeeze and not a gain, and is told as one. Where that word is CANNOT TELL and either got worse by the smallest difference or
  more, the command prints A POSSIBLE SQUEEZE, and it is told as that: the higher value still stands. Few trials are long enough to be surer.
- **Documentation or research put first**: the value stands as long as the total is fine. The split is still told.
- **Compiled work put first**: compiled tasks and their minutes judge, whatever the total did.
<!-- PROCESS: NO_SINGLE_MEASURE_IS_THE_AIM.trade_stated -->
- **A sheet with no tasks landed on it**: the price judges, whatever is put first; longer minutes or more reds are written after the word and told as below.
- **Whatever is put first**: a higher price a task (`FIGURE=price`) or more reds (`FIGURE=reds`), sure or possible, is written after the
  word. A sure one is told, a possible one beside BETTER alone. The value is not set back by it: whoever set it writes down the trade, or sets the value back.

**The processor is read by its stall, never by the load.** Load counts what waits on the disk too, so a high one does not say that the processor is
short. `make sampler-report` gives the share of the time that work waited for a processor (its "cpu stall s" over the hours, "cpu some
avg60"), and since 2026-12-28T07:42Z the speed and the sustained power limit: read them together, for a processor held to a low speed stalls at a
count it would carry at full speed. Beside them its line "cores in use" (samples since S2941 landed) gives the share that this container and the
whole host use: a stall with the cores nearly all in use is a processor that is short, one with cores idle is not, and a host well above the container is
other work's. An old trial that rests on load alone says so.

The price is the mean, for a few dear tasks are most of what the week pays; a compiled task costs about half as much again as a documentation
one, so read beside it how many were compiled. A red is a promotion that failed, charged to the last task handed in before its
snapshot, so the last half hour's may still come. Before 2026-12-30T21:46Z it was a change put out of promotion: the commands compare no reds across that moment (S3373).

The smallest differences, 2 an hour, a fifth of the minutes or of the price, and 5 reds of a hundred, are GUESSES to be changed on a sheet as trials show more. One hour read alone
settles nothing: `make tasks-landed` prints how much a figure moves from one hour to the next. The minutes' scatter is read from stretches
of 8 compiled tasks or more (GUESS): the middle of one or two is those tasks' own time, days for one that was held.

The hand figures on the first four sheets: `docs/process/SETTING_CHANGED_WITHOUT_TASK/measurements/2026-12-26/529-t10-first-sheets/results.md`.
