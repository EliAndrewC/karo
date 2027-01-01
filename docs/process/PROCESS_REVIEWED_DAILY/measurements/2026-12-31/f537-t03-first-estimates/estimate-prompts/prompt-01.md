# The question list for an expected time

Load this file when: you say how long a step of our tooling should take before you know what it does take, or you want to change such an estimate.

Written on 2026-12-31 (537 T03) from the GM's words of that day: "look at what a step or stage or task or make target or whatever it is what does it
accomplish? And then kind of just think through what an efficient way to accomplish that would be". They have not read this page. No task carries it:
the agent `step-estimate` answers it, and `.settings/step-estimates.json` holds the answers.

<!-- PROCESS: PROCESS_REVIEWED_DAILY.expected_time_blind -->

Whoever estimates knows what the step accomplishes and how large the project is. They have not seen its code, its present time, or its place in any list
of slow steps. Whoever has seen one of these does not estimate that step.

1. **What must be so once it has run, and what is the least work that makes it so?**
   - **SETTLED BY**: the sentence on what it accomplishes. Take the least that has to be read, started, computed or written on an ordinary run: what has
     changed since the last one, not the whole project, wherever the outcome allows it.
   - **DEEPER WHEN**: the sentence can be read as two different amounts of work. Then it is `UNCLEAR`, with what is missing.
2. **For what amount?**
   - **SETTLED BY**: where the work grows with the change, one stated amount: a crate, a hundred changed lines, a suite, a task. Else `run`.
3. **What does the sum come to?**
   - **SETTLED BY**: the sum that question 12 of [speed-ups.md](../../../../../question-lists/speed-ups.md) asks for, in one line: each thing with its count and its rate. Here it is
     the time somebody would wait, so work that can go side by side on this machine counts once.
4. **Is part of it a wait?**
   - **SETTLED BY**: a wait for an answer is as long as the work of giving that answer. A wait for a turn, a lock or a free place accomplishes nothing: the
     estimate is for finding the place free, and the reason says so.
     A wait for something that only happens now and then, which nobody's work brings about, is left out: `per` is then `own work, the wait left out`, which
     tells whoever sets the logged time beside it that the two are not the same thing.
5. **Which of the six sizes is it?** The upper ends are GUESSES.

   | size | up to |
   |---|---|
   | under 0.1 s | 0.1 s |
   | some tenths | 0.7 s |
   | about 1 s | 2 s |
   | some seconds | 10 s |
   | tens of seconds | 60 s |
   | minutes | 600 s |

   - **SETTLED BY**: the size that the sum falls in, also where it is close to an end. It is never rounded up: a step is flagged only far above its size, so a larger one hides more.

## When an estimate may be raised

Only for something the step was found to accomplish that its sentence left out. Never because the step is slow, was always slow, or is hard to make faster,
and never because of how it is built.

What more it accomplishes goes into the sentence, the step is estimated again by someone as blind as the first, and the row's `raised` gets the date and what was
added. Whoever looked into the slow step says only what more it accomplishes, never a size.

# The project's counts

- 20219 files kept in git, 172 MB; 51696 commits.
- 90 Rust crates, 4506 Rust files, 989868 lines, 13638 tests. An ordinary task changes one or two crates and some hundred lines.
- 3068 task files, 218 process decisions with a folder each, 74 files of scripts.
- The event log: 1421 MB in 123 files. The lane's log: 25 MB, 66622 lines. Both only grow at their end.
- The machine: 22 processor cores, 16 GB of memory, a solid-state drive. Up to some twenty tasks are worked on side by side in trees of their own.

# The steps

- `builder-brief:run`: A builder's brief head has been printed for the named task or tasks, sized within its limits and marked for dispatch, with the task's tree held for it, or the request has been refused with the commands to run instead.
- `builder-checks:base`: The commit that this tree's change is measured from is known.
- `builder-checks:build`: The tests of each named changed crate that reach the change are compiled, or the compile errors are told.
- `builder-checks:check`: Each changed crate where none of its tests reach the change has been compiled, and any compile errors are told.
- `builder-checks:check:feature-sets`: A change to a crate's manifest under `rust/` that gives a library a second feature set is refused, judged from every manifest there as it is now and as it was at the base.
- `builder-checks:check:make-lists`: A make target, gate command or moved verb that the change adds without its required line in the matching list is refused and named.
- `builder-checks:check:md-size`: It is known whether any document the change touches is over its size limit, and one that is gets refused.
- `builder-checks:check:process-idents`: The process decisions the change touches have their citations checked, with faults in the change's files told and their lists of citing files written up to date.
- `builder-checks:check:split-ties`: It is known whether the change newly ties the factory's code to the project it works on, or adds a code file on neither side, and each such case is refused.
- `builder-checks:format`: It is known whether each changed Rust file parses, and any assert message that formatting would leave on a line of its own is named.
- `builder-checks:green-tree`: The exact files of the tree being checked are recorded, so the hand-in can confirm that a green was given on them.
- `builder-checks:lock-wait`: No other run holds the build output this run needs.
- `builder-checks:make-start`: The requested make command has started and is ready to do its work.
- `builder-checks:meets-staging`: It is known whether the work would conflict with staging's tip, and a conflict in code is refused before anything compiles.
- `builder-checks:reach-pick`: The tests of the changed crates that reach the change are known.
- `builder-checks:run-keep`: The finished run's output is kept against the code it answered for.
- `builder-checks:run-start`: An earlier or ongoing run that answers for the code as it stands has been found, or a new run has started.
- `builder-checks:slot-small`: A turn is free at one of the machine's limited places for a compiler.
- `builder-checks:slot-tell`: A turn is free at one of the machine's limited places for a compiler, and what is being waited for has been told.
- `builder-checks:slot-wait`: A turn is free at one of the machine's limited places for a compiler.
- `builder-checks:test`: The tests of the changed crates that reach the change have run, and every failure is told.
- `builder-checks:tool-start`: The program that answers the checks is ready to run.
- `builder-done:apply`: The task's work stands on staging's tip, uncommitted, or the files with conflicts no rule resolves are left in the tree and named.
- `builder-done:apply:detach`: The scratch reference and base needed to resume a stopped hand-in are recorded.
- `builder-done:apply:pick`: The work's changes are applied on staging's tip, and any conflicting files are known.
- `builder-done:apply:scratch`: The task's work is held in a scratch commit that it can be applied from.
- `builder-done:base`: The commit at staging's tip is known.
- `builder-done:carry`: The task's work, committed on a tip of staging that has since moved, is on the new tip instead.
- `builder-done:carry:detach`: What a stopped hand-in needs in order to be resumed, the work and the base it was applied to, is on record.
- `builder-done:carry:pick`: The task's work is applied onto the moved tip of staging, or the files where it conflicts there are named.
- `builder-done:check:process-idents`: It is known that every process ident's directory is complete, its ident file well formed, its lists true to what the tree holds and every `PROCESS:` citation naming an ident that exists, or each that fails is refused with its fix.
- `builder-done:commit`: The task's work, with what the hand-in wrote and ticked, is one commit on its base, under the hand-in's message.
- `builder-done:end`: The task's work, confirmed to have passed the builder's checks as the tree holds it, is committed and on staging with its task ticked, its tree is freed and the builder is told what comes next, or the hand-in is refused or stopped with the reason and the way to resume it.
- `builder-done:first-pass`: It is known from the applied work and its commit message that nothing the commit itself must answer for is missing (its tasks, its plan section, its procedure questions, its process decisions and its measurement records), or each thing missing is told with its fix.
- `builder-done:found`: The tree holding the task's work is known from the registry of builders' trees.
- `builder-done:keep`: The hand-in's commit is recorded as the task's work, the tree is freed unless it still holds other tasks, and the builder is told what was committed, what it owes and which task comes next.
- `builder-done:keep:claims`: The claim checks that the task's commit owes are known.
- `builder-done:keep:list`: The builder's closing message is made up, naming the commit, where it is kept, what became of the tree and what comes next.
- `builder-done:keep:log`: The log of the builders' trees says the task was handed in, and with which commit.
- `builder-done:keep:marks`: The handed-in tasks' start marks in the tree are ended, so they no longer hold up a landing.
- `builder-done:keep:next`: The next task to dispatch is known, or that dispatching it is left to the lane.
- `builder-done:keep:refs`: The task's commit is held under the task's name, and earlier commits that it replaces or that have already been carried are no longer held.
- `builder-done:keep:release`: The builder's tree is free to be handed to another task.
- `builder-done:lane-start`: The landing lane's runner is started, to take up what was handed in.
- `builder-done:ready`: The commit the tree's work started from is known, and whether anything about the tree's state refuses a hand-in.
- `builder-done:resume`: A hand-in that had stopped is taken up with the builder's resolutions kept, and applied onto the current base where that has moved.
- `builder-done:settle`: The conflicts that the carry's rules can resolve are resolved and the work is staged, and it is known that no changed file holds a conflict marker or a log at an abandoned path, or the hand-in is refused naming the file.
- `builder-done:swap`: Staging points at the hand-in's commit, or it is known that staging has moved or the move is refused.
- `builder-done:tick`: The tasks that the commit completes are ticked and archived, any feature this closes or reopens is filed as such, and everything written is staged, or the tick is refused and its writes are undone.
- `builder-done:tick:index`: The staged work as it stood before the tick is on record, so that a refused tick's writes can be undone.
- `builder-done:tick:report`: A feature that the hand-in's ticks close has its closing report written.
- `builder-done:tick:root`: The repository root that the task's tick applies to is known.
- `builder-done:tick:stage`: All of the task's work in the tree is staged and its changed files are known, or it is known that there is nothing to hand in.
- `builder-done:tick:tick`: One completed task's box is ticked, its note recorded and its lines archived, or the tick is refused with the reason.
- `builder-done:write`: Everything the task's work moves (its feature's own files, the review ledger's rows, and the decisions' lists and claim rows) is written into the tree to match the work.
- `builder-done:write:lists`: The `refs.json` of each decision the work touches matches the tree, and the list of claims follows any unit the work moved.
- `builder-done:write:own`: The feature's own files are as the work leaves them: late notes unmarked, a conversion's close-out filed, closed or filled stubs dropped, oversize plan, task, request and row files split or sorted, and the make-targets page matching a changed Makefile.
- `builder-done:write:rows`: The review ledger holds the rows for the task's reviews.
- `check-tier:build`: The code of the changed crates, and the programs that check-tier's checks need, are compiled, or the compile errors are reported.
- `check-tier:guard-cases`: It is known, for each guard whose test cases promotion's checks run over the change, whether the guard answers every case as expected, and any failing case is named.
- `check-tier:kept-read`: It is known which of the crates to be checked already passed their tests on code that has not changed since, and which still need their tests run.
- `check-tier:run`: One of promotion's checks (the list of the steps builders pay for, or the tests of the crates the change reaches) has passed or failed on the snapshot being checked, with each failure told.
- `check-tier:shared-fill`: Once promotion's tests are green, the commit's libraries that those tests did not compile are compiled and available to every builder's tree.
- `check-tier:slot-tell`: It is known how large each coming compile is, and so which of the machine's compiler turns it needs.
- `check-tier:slot-wait`: A turn is free at one of the machine's limited places for a compiler.
- `check-tier:suite`: It is known whether the guard suites that the change calls for pass on the snapshot of staging being checked, and each failure is named.
- `check-tier:test`: It is known whether the tests of the crates that the change reaches pass on the snapshot of staging being checked, and each failure is named.
- `decide:decide:approach`: It is known whether each task of the plan section, and each task built inside it, says how its work is to be done, and any that does not is named for refusal.
- `decide:decide:change`: It is known whether each of those tasks that changes a process rule names the rule and answers the questions owed on such a change, and what is missing is listed.
- `decide:decide:checklist`: It is known, from the words of the answers alone (each there, not the form's own prompt, long enough, and the last saying nothing is left or naming a task) and with no judgment of what they say, whether the task's plan section meets the filing checklist, and what it lacks is listed.
