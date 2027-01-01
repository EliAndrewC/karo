Every live decision names what makes it due to be measured again, and what is due is listed as owed

Read by `karo-gate check process-idents` from the `triggers` of each `ident.json`; a retired decision's are not read.

- `trigger_says_when_owed`: a live decision names one trigger or more, or is refused. Each is of one of five kinds:
  - A `date` is due on its day, and until the day in the file is moved.
  - A `landings` is due once its count of tasks has landed.
  - A `figure` is due when the number a make target prints crosses a line. One that prints no such number is owed too, to be read by hand.
  - An `event` is a case in words, for what no tool can see. It is named and never due; someone who meets the case measures again.
  - A `looks` stands for a process change that landed, beside a trigger of another kind (`process_change_looked_at`). The rule it
    names is on the decision's card, or it is refused.
- `owed_not_refused`: what is due is listed as `owed` and stops nothing. `make quick` lists the dates and the landings. `make
  process-owed` lists the figures too, and prints each event as `never due`. A check of one change, its base named, reads no landings.
  Instead of ignoring a line, measure the decision again and add the measurement to its `measurements.jsonl`. What clears the line:
  - a `landings`: that measurement naming as its `base` a commit held here.
  - a `date`: its day moved in `ident.json`.
  - a `figure`: the target printing a number back within the line, or the line moved in `ident.json`.
- `counted_from_last_measurement`: a landings trigger counts from the commit named as `base` on the last line of the decision's
  `measurements.jsonl`. With no measurement yet it counts from its `since` day; so it does where that commit is not held here, and the
  `owed` line then says so.
- `base_named_where_counted`: where a live decision has a landings trigger, the last line of its `measurements.jsonl` names a `base` in
  hexadecimal, or is refused. Whether that commit is held here is not asked. A decision with no landings trigger needs none.
- `process_change_looked_at`: a change to our process writes a `looks` trigger in the decision of the rule it serves: its task, and three
  figures - that it works, that it broke nothing else, that it was used - each a command and its line. A saved script is a command by `make
  look-script`. `make process-looks`, started by the watchdog every ten minutes (GUESS), takes three looks once 10, 100 and 1,000 tasks and an
  hour, a day and a week have passed, at the latest at three times the time (GUESSES), and records them in `measurements/looks.jsonl`, which
  restarts no count. After its last look the trigger is taken out.
  - A look whose figures are within their lines starts no agent, whatever its number.
  - A figure past its line, or whose command gives no number, goes to one agent (`measure-reader`, at low effort), which builds nothing and
    answers four questions: is the count right, could chance explain it, did a later change mend it, is it the change's doing. Only a miss
    that stands files a task, and undoes nothing; `chance` and `other` file none. One the agents leave unanswered is filed as it is, and so is
    a command with no number that they could not count. A later look leaves an unchecked miss waiting, and damage is asked about first. One
    marked `ongoing` at twice its line is put first, and logged with no wake.
  - A miss that stands is asked four things more in the same answer, each with its evidence: is it of a kind that is always a task (work lost, a
    wrong result nobody saw, a guard that refuses what is right again and again, a check that cannot run); does it still happen (three times
    or more, and of late); does a week of it cost more than its mend (some 2.20 dollars and 8 minutes); is its line too strict (GUESSES). One not
    worth a task is `small`: it files none, its answers stay in the record, and the change's next look asks anew (after the last look none does). A line too strict is
    put right in the trigger by the tool. With an answer left out, the task is filed.
  - A figure that no command can print says why (`no_command`), or its hand-in is refused. An agent reads it once, at the second look, and asks
    the same questions where it is past its line. A change whose three figures are all such has that look alone, unless it let a miss go as
    `small` or was never answered.
  - A change of wording, a message or a document alone (GUESS) says `minor` and why, in place of figures, and gets no look. One that calls
    itself a document and changes anything else is refused at its hand-in.
  - A figure in words that nobody could read, or that had nothing to count, ends there: the record says so, and no task is filed.
  - A mean over few cases moves by chance alone. Where the command prints the mean's standard error behind it (`138.92 ± 24.37`), a miss
    within twice that (GUESS) of its line is `cannottell` at the first two looks and files nothing. The last look's miss and ongoing damage
    stand. A command that prints a mean over cases prints it so.
  - An agent is given 8 changes at a time (GUESS), one agent after the other. It is told which card says what a figure's words mean, and what it
    finds is written into the look's record, where no rule it names is asked.
  - Its reader builds nothing, starts no agent and runs no suite. So the words name the log, record or saved script that holds the cases and how a case is told
    in it, not a line that a command only prints to its caller, and what is counted fits in minutes. Where no log holds it, instead: name the nearest one that does.
  - Each figure counts what is so when the look is taken. One that counts what a saved reading or results file says, or runs a script whose
    dates are fixed, gives the same number for ever: instead, name what is to be read again, or say that the dates are moved.
  - A time in a figure's words, such as the last 7 days, never reaches back past the landing: the count runs from the landing or from that
    time's start, whichever is later, and what came before is only what it is compared with.
  - A case that a tool's build from before the change made, in the minutes until the shared tools moved to the new one, is none of the change's: a
    figure left to a person leaves it out, and the record names it.
  - A case that a later change to the same rule has mended is none of the change's: a miss is counted again from that change's landing. An agent
    is told of each later change and judges which set out to mend the trouble. A command is run again only where it takes `{start}` and the
    later change's own `works` is the same figure; the record keeps both numbers under `mended`. A miss that goes on after the mend stands.
  - A figure over a sample that takes no more cases has nothing left to count once a later change mended its miss. That change takes the
    trigger out, where its own three figures ask the same of what it mended.
- `time_judged_with_load`: a tool that prints or judges a clock time sets the machine's load beside it, from the sampler's lines over the
  hours in which steps ran: how much of the time work waited for a processor, the disk and memory, the processors' mean speed, and
  their mean power cap. It judges by the wait for a processor and, where the samples of both spans hold it, by the speed. Out of one
  step's time the speed is taken only where the step mostly computes, by its logged processor seconds; one that logs none is of unknown kind. Two spans whose caps are 1.1 times apart or more are not compared: a trial that tasks landed judge is not judged, `make place-waits` names no value,
  `make how-sure` says so above its word, and a look takes neither a miss under a lower cap nor a pass under a higher one. A figure
  of a `looks` trigger that is a clock time says `"clock": true`;
  one that only reads like one says `false`, and a hand-in with neither is refused. A look compares the load since the change with that of
  as long before it. Where an unchanged step would take 1.1 times as long, or as short, a miss that a busier machine could
  have made, or a pass that a quieter one could, is recorded as `cannottell` and files nothing. One too far from its line for that stands,
  up to a slowdown of 2.24, past which no time put right is trusted. The last look's miss and ongoing damage are checked as any other. A
  report of times that shows no load says above it what prints it. `make ttt`, `make promotion-report`, `make validation-report` and the daily
  review's page say near their top, over their whole stretch with its idle hours (a batch or practice run asked by its name: its own hours), the processor's speed, temperature and power cap, the hours at a cap of 20 W or
  less, and the hours apart where the speed or the cap moved.
- `unmeasured_asked_daily`: once a UTC day at most, one agent (`spec-fidelity`) is given the changes looked at since the last time, with
  their rules and figures, and names at most one thing a change that nobody thought to measure, with a command that would show it. It
  measures nothing itself. `make process-looks` runs the command, one that only reads, and files a task only where the number is past its line.
- `standing_things_looked_at`: what already stands is looked at again every 30 days (GUESS), by the `date` trigger here: settings that
  work against each other, structural decisions with no priced alternative, never held against how the same is usually done elsewhere, or whose line for reopening was never read,
  mechanisms with no audit entry, paths left behind by a switch, second ways to do one thing in any process (who uses each, and why it was easier; of a right way and a bugged
  one the bugged one is taken out), figures that are a GUESS, numbers changed more than once and still fixed in the code, every limit on how much runs at once or on when
  work starts (`limits.py` of `SETTING_CHANGED_WITHOUT_TASK`): what it was set on, whether tasks landed were read, and which were tightened and never loosened; each time since the last look that one was
  tightened, undone since or not, or the lane was held for strain: was a bug sought first, was it found, and did only less work follow; the next value of the builder count to try, up, down or as it is, builders' steps never asked whether a later stage could do them once, agreed rules not carried to every
  place, and things that hide a fault in place of mending it (question 3 of `docs/process/question-lists/aim.md`), sought first among the limits,
  waits and retries of `.settings/knobs.json`, hooks, reviews and standing duties that cost more than comes of them, what each review finds
  (`PLAN_REVIEWED_BEFORE_TICK.review_kept_by_its_finds`), faults that a builder's report left with no task
  (`left.py` of `REVIEWER_NOTE_NEVER_LOST`), and the kinds by which new tasks are counted (`NEW_TASKS_COUNTED_BY_KIND.kinds_apart`): does one hold unlike things, or is one missing, worst first. Each list is made whole by the last look's `commands.txt`, its worst few are filed or declined
  with the reason, and the date is moved on. A look that files nothing worth doing ends them: the trigger is taken out.
- `landing_is_a_ticked_box`: a task has landed when its box is ticked on `develop` (`origin/main` where there is no `develop`), or its own
  file moves to the closed folder, whatever the commit's subject says. A withdrawn task, an amended line and a tick taken back count nothing.

No rule has an escape: a missing or malformed trigger, or a missing `base`, is mended, and nothing else is refused.
