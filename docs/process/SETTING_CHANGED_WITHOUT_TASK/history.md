## The compiler cache's servers hold fewer threads (2026-12-28, S2265)

- **Weighed**: a further attempt after S2151, which measured that these servers fill the process slots and changed nothing: the step down kept as
  before; the server's threads limited; or the servers nobody can reach ended.
- **Taken**: the last two, in `action_throttled_not_workers`. A server starts on four cores, so with 22 threads and not 46, then gets all; a run that starts one ends each
  whose run was stopped by a signal: 7 of 10 were such.
- **Rejected**: `TOKIO_WORKER_THREADS`: the server does not read it.
- **Rejected**: a shorter idle time: a launcher's build may ask its server nothing for minutes.
- **Measurements**: `measurements/2026-12-28/s2265-cache-servers/results.md`.
- **Reopens**: these servers over 200 threads at one sample in ten of a day.

## An answer is kept with what it held under (2026-12-28, S2518)

- **Weighed**: a further attempt after 479 T05, 529 T10, 529 T11 and 530 T13, not enough because nothing enforced the rule: 479 T05 gave each decision a
  trigger, but not each answer; the sheets and the look keep what a trial showed, and nothing says when it stops being true; 530 T13 named an event that no
  tool sees. 470 T118 found on 2026-12-04, at 5 builders or fewer, that the disk's wait slows nobody; it was relied on at 12 until the GM asked on 2026-12-28.
  The choices: a date by which each answer lapses; an answer that lapses as what it rests on moves; or a person who reads the old trials.
- **Taken**: the second, in `result_stands_while_near`: `.settings/results.json` and the looks' own lines, read by `make settled`. The GM: "looking at
  the history and seeing that things have changed", and "I don't want to be constantly doing experiments".
- **Taken**: the figures are read only while something compiles: over a whole day the idle hours hide the load.
- **Taken**: how far a figure may move, from a replay of neighboring days, 2026-12-20 to 28. At 40% of the compile minutes and 5 points of disk wait an answer
  lapsed within a day in 6 of 8; at twice or half and 8 points in 3 of 8, each a day when compiles or the disk truly moved (14.5 to 46.8 minutes a task).
- **Rejected**: a date: it asks for a trial where nothing changed, and none where all did a day later.
- **Rejected**: a refusal of a set that no trial supports: `trial_looked_at` never holds a set, and a guess is often cheaper to try.
- **Reopens**: an answer relied on that `make settled` calls SETTLED and that proves false, or more than one line a day to the session of answers moved.

## What must not get worse stands beside the tasks landed (2026-12-28, S2626)

- **Weighed**: a further attempt after 529 T10, not enough because the rule was too loose: it asked for tasks and minutes, so a value that landed more
  at a higher price each, or with more put out for a red, read BETTER. S2622 found it, reading the open trials by `NO_SINGLE_MEASURE_IS_THE_AIM`.
- **Taken**: the price of a finished task and the reds of a hundred handed in, on each sheet as `must not get worse`, reckoned by `make how-sure` and the
  look. They choose no value; one that rose is written after the word, as a squeeze is.
- **Taken**: a research session's price from its own transcripts: `research-trees` moves the number of just those tasks, and without it more of them at a
  higher price would read plain BETTER still.
- **Taken**: the mean price, which the week pays and which moves less from one stretch to the next than the middle one.
- **Rejected**: every possible rise told. By chance alone the price gives one in 7 of 35 pairs of 4 hours; told beside BETTER alone, none of six past trials
  would have been told of wrongly.
- **Rejected**: the reds an hour: more tasks landed bring more of them. The price against the usual one of each kind: no steadier.
- **Rejected**: a value set back by itself on either: what a trade is worth is a judgment.
- **Measurements**: `measurements/2026-12-28/s2626-price-and-reds/results.md`.
- **Reopens**: a value kept on BETTER that is found to have cost more a task or put more out, with nothing said of it; or three possible rises told that a
  longer run does not bear out.

## A choice in words is a setting too: the agents' models (2026-12-28, S2635, the GM)

- **Weighed**: a further attempt after 499 T83 and 519 T27, not enough because the rule was too loose: it spoke of a number or a switch, so the sweep of
  the code took counts, and the table of the agents' models stayed a constant. The GM found it: "it is not just a setting that we can tweak".
- **Taken**: `set_without_a_task` says a choice, a model's name too.
- **Taken**: the agents stand outside the card's other rules. Claude Code reads an agent's model from its file in the tree a session stands in, so no
  record of the coordinator's tree can hold it, and an agent's move is judged by reading its runs, not by tasks an hour.
- **Taken**: a second command, which 499 T83 rejected as two ways to set one record. This is another record: `make tiers` sets none of its rows, and
  `make agent-model` refuses the builder, whose model and effort `make tiers` sets.
- **Reopens**: another choice found in the code by whoever wanted it moved.

## Settings judged alike share a sheet, and a sheet may be judged by the price (2026-12-28, S2647)

- **Weighed**: after 529 T09 (`placed_when_added`), a page a setting, which would hold the same questions twice for `builder-model` and `builder-effort`
  and leave the agents' rows with none; against a row that names its page.
- **Taken**: `sheet: <page>`. A page that no setting names is refused, which nothing did before.
- **Taken**: a sheet with no tasks landed on it is judged by the price (`judged_by_kind`): the count of builders moves the tasks landed, not a model.
- **Reopens**: a shared sheet on which the settings need different figures to judge.

## Three more models and efforts made settings (2026-12-28, S2655)

- **Weighed**: a further attempt after 499 T83 and S2635, not enough because nothing enforced the rule: the sweeps were read by hand, 499 T83's
  for counts, S2635's for the agents' table, and the constants beside the readers stayed until a `git grep` found them. The check that would refuse one is S2662.
- **Taken**: rows `sonnet-builder-effort`, `lapse-small-model`, `lapse-large-model` and `bug-reader-model`, each defaulting to the constant it
  replaces.
- **Taken**: two literals stay, each with a comment saying why no one would move it: the lapse readings' `--effort medium`, part of what was
  measured with their prompts, and the model of the session in `model_trial/runs.rs` that only dispatches the check on trial.
- **Reopens**: another choice found in the code by whoever wanted it moved.

## A model or an effort written as a constant is refused (2026-12-28, S2662)

- **Weighed**: a further attempt after 499 T83, S2635 and S2655, not enough because nothing enforced the rule: each sweep was read by
  hand and left more. The cause: a constant is the easiest way to write a choice, and nothing said no.
- **Taken**: the scan `constant_tiers.rs`, a step of `make static`, over a `const` or `static` holding such a word, in a table too, and such a word after
  `--model`, `--effort` or `--fallback-model`, with `// no setting: <why>` to let one stand.
- **Rejected**: every such literal in any position: a setting's own values and fallbacks are written so, and each would owe a comment.
- **Reopens**: a choice found written in another form, or by 2027-02-28 no red of it but on lines that name no choice.

## A trial with no hours before it is closed unjudged (2026-12-28, S2673)

- **Weighed**: a first attempt at a look that never ended: a setting set twice in 8 minutes left its second trial 0 hours to compare with, and the known
  scatter was stepped through by 0, until the memory guard killed the look at 4.2 GB.
- **Taken**: a trial with a side under a block of half an hour is closed NOT JUDGED, saying so. Under three blocks a side no word but CANNOT TELL is given.
- **Rejected**: the hours before the earlier set in its place: they ran at another value than the one the trial moves from.
- **Rejected**: CANNOT TELL as its word: `make settled` would keep it as an answer, and nothing was compared.
- **Reopens**: a look over 500 MB, or one still running after an hour.

## The look at compiler places names the next value (2026-12-29, S2933, the GM)

- **Weighed**: a first attempt at a look that says which way to go. The GM asked for "some kind of specific look back scheduled ... to see whether the
  number should increase or decrease", and the look had only the word of tasks landed: at 9 places it said CANNOT TELL and no more, while 13 of 40 builders waited over a minute.
- **Taken**: UP, DOWN or STAYS beside the word, by four lines of the sheet, all GUESSES: each builder's wait for a first place, and the memory stall. It is told each time.
- **Taken**: hours in which the runner or the builders stood still are left out of both sides, and the look is put off by as much (`stood.rs`), on
  the three sheets judged by tasks landed under a count of builders.
- **Rejected**: the wait as a figure that judges: more places always lower it, whatever they cost in compile time.
- **Rejected**: the logs alone for the hours stood still: in the move of 2026-12-29 they show 18:51Z to 19:21Z of 17:55Z to 19:24Z, so the rest is given by hand.
- **Reopens**: an UP followed by a trial called WORSE, or builders that wait while the look says STAYS with memory at rest.

## The processor is read by its stall, not by the load (2026-12-29, S2891)

- **Weighed**: a first attempt: the sheets of `builders`, `builders-light`, `compiler-places` and `research-trees` had one row, "processor stall and load against the
  cores", and the text of `compiler-places` called the processor its bound on load 44 alone. Load counts what waits on the disk too.
- **Taken**: `judged_by_kind`, as it stands: the row is the stall, with the speed and the sustained power limit, and each old trial that rests on
  load alone says so (`.settings/sheets/CLAUDE.md`, "How a value is judged").
- **Rejected**: the share of the cores in use named now: the sampler does not keep it (S2941).
- **Rejected**: the old trials' figures filled in from the samples: those of 2026-12-21 are gone, and a figure not taken is never filled in afterwards.
- **Reopens**: a value of a setting kept or taken back on load alone.

## The share of the cores in use is sampled, and named beside the stall (2026-12-29, S2941)

- **Weighed**: a first attempt at this figure; S2891 left it aside because the sampler did not keep it. `make sampler-report` gave the cores of the trees' own
  processes alone, without the compilers that sccache's server starts.
- **Taken**: `judged_by_kind`, as it stands. Each sample holds the container's processor time (its `cpu.stat`) and the host's busy and idle time
  (`/proc/stat`), and the report has one line for both, "cores in use" (`sampler/cores.rs`); the four sheets name it beside the stall.
- **Taken**: the time between two samples is the host's own, busy and idle together. A sample's `utc` is taken before its slower reads: two reads by the
  shell on the loaded machine, 10.07 s apart by their clock, gave 30 of 22 cores in use; read at one moment, four spans of 10 s gave 21.5 to 21.8 for
  the host and 19.5 to 20.3 for the container.
- **Rejected**: the disk's wait counted as use: it is what makes the load mislead.
- **Rejected**: the share as a figure that judges: it explains, as the stall does.
- **Reopens**: a share over the whole, or a container's above its host's.

## A view on a setting told to the GM comes from its page (2026-12-29, S2892)

- **Weighed**: a further attempt after 529 T11 and S2518, not enough because nothing enforced the rule: the page and `make settled` were there, and the session told the
  GM twice in one talk what `compiler-places` should be, by load and an old trial, then filed S2890, a replay of its own. The choices: words in the main
  session's instructions, a Stop that refuses, or a read after the turn. The GM asked whether a hook was needed.
- **Taken**: `view_from_the_page`: a read after the turn, as S2916 has it, and `make task-add`'s refusal of such a title.
- **Rejected**: a Stop that refuses, as the task asked: S2916 took the Stop's word patterns out the same day, wrong in 27 of 44 firings, and a model's read is too long for a Stop.
- **Rejected**: the small model alone: about half of its wakes were wrong. The large one rules on what the small one lists.
- **Taken**: every final message is looked at, in a turn the GM did not start too. The plan review found that the first build passed over such turns, the case it was built for among them.
- **Rejected**: settings on the general page left out: with the large model ruling, 1 of 7 views on them is held.
- **Measurements**: `measurements/2026-12-29/s2892-setting-views/results.md`.
- **Reopens**: over half of ten wakes read found wrong, or the GM meeting such a view on a setting with a page that nothing flagged.

## A red is a promotion that failed, and no reds are compared across the day the count changed (2026-12-31, S3373, `judged_by_kind`)

- **Weighed**: a further attempt after S2626, which gave the sheets their reds, not enough because a case was left: 533 T04 ended the
  ejections that the figure counted. **The cause**: `pool.rs` read the lane's `eject` lines, the last of them of 2026-12-30T21:46:02Z, so a
  setting that breaks promotions would have shown nought on both sides. Nothing tied the figure to the step that wrote the lines.
- **Taken**: a red is one `integrate` repair whose `why` is `promotion`, by the names that the lane's own writer uses (`repair_type.rs`), so
  that a renamed one is renamed here too. It is charged to the last task handed in before its snapshot, since a red promotion does not say whose fault it was.
- **Taken**: hours before that moment keep the old count. The look, `make how-sure` and the known scatter never mix the two; `make
  tasks-landed` gives the reds of the later part and says so.
- **Rejected**: every task of a failed batch charged: a large batch would weigh more than a small one for one and the same repair.
- **Rejected**: the old hours counted again as failed promotions: they had no such repair, and their searches filed several for one red.
- **Reopens**: a promotion that fails and files no such repair, or a setting whose harm shows in the size of the repairs and not in their count.

## Whether validation ran is among what an answer held under (2027-01-01, S2510, `result_stands_while_near`; the GM)

- **Weighed**: a further attempt after S2518, not enough because a case was left: it keeps settings that are numbers, and validation is a switch, off since
  2026-12-22 by a hold of the lane with its setting at `on`. The GM: the number of places "we found to be optimal with validation switched off might be
  too low" (he meant too high) "while we're doing these kinds of checks". The choices: the switch as 1 or 0; or the lane's log.
- **Taken**: the log, which tells a hold too and goes back before this change, so the six answers kept for the two settings are compared without an edit.
- **Taken**: an answer told of already is told once more at a turn, since 11 of the 12 kept had been told of for something small.
- **Rejected**: the switch as 1 or 0: it stood at `on` all the while.
- **Reopens**: validation turned on and `make settled` silent on `builders`, or an answer called OWED AGAIN for a hold of an hour.

## A look tells how long one fixed compile takes, reckoned from the samples and not timed (2027-01-01, S3493, `trial_looked_at`)

- **Weighed**: a further attempt after 529 T11, not enough because a case was left: its look judges by tasks an hour, which move so much by themselves
  that one trial seldom tells. **The cause**: tasks differ in size, where a fixed piece of work does not.
- **Taken**: `make fixed-compile`, and its line at the looks of `builders` and `compiler-places`: the time from the samples of processor wait and speed,
  and the builders over it. Against S2505's 352 timed compiles it went at 0.99 by the hour.
- **Taken**: it explains and does not judge: of two hours it named the one with more tasks 70 times in 100.
- **Rejected**: a compile timed every few minutes, as the task's title has it: it tells no more, loads a full machine, and has nothing for the hours before
  a set unless it runs always.
- **Rejected**: the builders over the time as a figure that judges: 50 stretches of two hours a side to show a fifth, and the power limit moves it.
- **Measurements**: `measurements/2027-01-01/s3493-fixed-compile/results.md`.
- **Reopens**: a fixed compile timed by hand over an hour that is a third or more off what `make fixed-compile` says of it.

## What the reviewer notes still asked of the counts (2027-01-01, S3622, `judged_by_kind`, `trial_looked_at`)

- **Weighed**: a further attempt after 529 T11 and S3370, not enough because left by plan: each met the main ask of RN-197, RN-241 and RN-252, and S3429 ruled on the rest.
  **The cause**: the marks named a rule and not the sheet where the figures stand.
- **Taken**: what was asked of each step up is on `.settings/sheets/builders.md`: memory and kills, the processor's stall beside the cores in use, the wait for a
  place, and builds with no further place to take. Its `make tier-counts`
  prints the conflicts met at the hand-in. They explain a trial and do not judge it.
- **Taken**: of 37 times a limit was lowered since 2026-11-28, 34 stood as high again later. The other three each followed the GM's word or question. None of the 11 since 2026-12-24, when a bug under load was first ruled to keep the
  load on, gives a kill or a crash as its reason.
- **Rejected**: "never a reason to hold builders", of the week's usage (RN-197): the GM's later words put the token spend first (2026-12-28), and the counts were lowered for it. What
  stands is that the soft cap is theirs.
- **Rejected**: the turns an hour of builders and sessions beside each trial (RN-241): turns are what work costs, and the price of a finished task is on every sheet.
- **Rejected**: the processor's use parted between compiles, tests and hooks at each trial (RN-252): `make step-times` lists the steps by what they take, each day.
- **Measurements**: `measurements/2027-01-01/s3622-limits-lowered/results.md`.
- **Reopens**: a trial whose answer turned on something the sheet does not name.

## An open trial that nobody's decision opened is closed by hand, with its reason (2027-01-01, S3725, `trial_looked_at`)

- **Weighed**: a first attempt at this trouble: 529 T11 ends a trial unjudged only where its setting is set again, which opens another. On 2027-01-01 an unfinished hook test set
  `builders` to 4 in the real tree, and the restore six minutes later opened a trial of 4 to 8 that nobody had asked. **The cause**: a set is the only event that closes a trial
  early, and every set is taken for a decision.
- **Taken**: `make trials SET= VOID=<utc of its set> WHY=`: the trial is named by the time of its set, so that none opened meanwhile is closed in its place, and it stands in the list with its reason.
- **Taken**: a look asks again, before it writes, whether its trial is still open, since it takes minutes.
- **Rejected**: a word on the set that opens no trial: a stray test does not say that it is one, and a restore known by its words would be a guess.
- **Rejected**: the trial taken out of the log: the value did move, and the looks of other settings have to see it.
- **Measurements**: `measurements/2027-01-01/standalone-s3725-nobodys-move/results.md`.
- **Reopens**: a trial closed so whose set was somebody's decision, or whose figures were unwelcome.
