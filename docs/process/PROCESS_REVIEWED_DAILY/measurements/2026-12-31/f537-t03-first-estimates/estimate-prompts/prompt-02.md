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

- `decide:decide:lint`: The layout and deferral faults of the task's plan section are known, such as a found-and-left item without its reason, filed task and order.
- `decide:decide:questions`: It is known whether the questions due before the work are answered for each task in the section, and each unanswered one is named.
- `decide:decide:read`: The plan section of the named task or tasks in the feature is in hand, or the command is refused because no section names one of them or the bundle is not allowed.
- `decide:decide:start`: It is known which feature and tasks are to be ruled on and whether a plan review applies to them, as against a procedure that replaces it.
- `decide:run`: One task's or one bundle's plan section has either passed what is asked before a review and is ready for the spec-fidelity reviewer's ruling, or is refused with every finding listed.
- `decide:run-keep`: The result of this `make decide` run is recorded against the files as they stood, for a later identical call to be answered from.
- `decide:run-start`: It is known whether this same command already has a recorded result on unchanged files.
- `decide:tool-start`: The project's own program that answers `make decide` is ready to run.
- `develop-fix:build`: The code of the fix, picked onto develop in a scratch tree, is compiled with what its tests and promotion's checks need, or the compile errors are reported.
- `figures:suite`: One guard's test suite has run again so that its recorded figures can be compared, and is known to pass or fail.
- `format:format`: The Rust files of every crate in scope, or of the named crate or file alone, are in the standard format.
- `guard-messages:guard-cases`: The test cases of the guard named by SUITE= have been run, it is known whether they pass, and the messages the guard rendered are on record to be judged.
- `guard-messages:slot-wait`: A turn is free at one of the machine's limited places for a compiler.
- `guard-messages:tool-build`: The guard program, as the tree's code has it, with as a rule at most one of its crates changed since it was last compiled, is compiled and ready to render its messages.
- `help:run`: Every `make` target is listed with its one-line purpose.
- `hook:Stop`: It is known whether the session may end its turn, with the reason given where it is held, and a session with something later owed to it, as the idle and watchdog hooks judge, is woken for it.
- `hook:SubagentStop`: An agent that tried to stop is held if a background command of its own still runs or a builder's task is not ready to land, and otherwise ends with its return and cost recorded and the review and plan holds that waited on it settled.
- `hook:UserPromptSubmit`: The session has been told what bears on the new prompt (the lane's state, finished or stalled runs and agents, items owed and now due, the last idle test verdict), any idle test run is stopped, and the prompt is recorded.
- `hook:batching-hooks`: A run of single bare reads has been refused or warned about, from the session's recent turns, and any other call is allowed.
- `hook:builder-confine-hooks`: A builder's write that would land outside its own tree is refused, as judged from its brief and the tree assigned to it, and other calls are allowed.
- `hook:builder-stop-hooks`: An agent stopping with a background command still running, or a builder stopping with its task not ready to land, is held and told what remains, and otherwise the stop goes through.
- `hook:checks-hooks`: A check's dispatch, launch and return are recorded in the check state, a dispatch or write that the state holds is refused, and held plan text that a call changed is written back.
- `hook:clone-sync-hooks`: An edit is known to be in the session's own tree on a current base, or is refused (a clean tree behind its base being brought up to date first), and a prompt has been told the lane's state and the tracked active-feature pointer.
- `hook:context-cap-hooks`: A builder past the context cap has its calls refused and is told to write its handoff and stop, and everyone else is allowed to go on.
- `hook:escalation-hooks`: A turn cannot close with review findings or questions for the GM that no independent check has filtered, or with a deferred promise not on the owed list, and lapses and owed items are recorded and said.
- `hook:event-log-hooks`: Each hook event has one line in its feature's event log, saying what happened, when, in which session and at what cost.
- `hook:finished-run-hooks`: The session has been told of any finished run or dead waiter it did not know of, and a turn cannot close over a gate, test or check run that nothing will wake it for.
- `hook:gate-write-hooks`: A write into a tree whose own full gate is running is refused where the gate would see it, and other writes are allowed.
- `hook:guard-file-hooks`: An edit of a guard file is refused unless it was declared deliberate, as is a Makefile recipe comment that would run a command, and reading a guard file has said what an edit will need.
- `hook:idle-tests-hooks`: A run of the tests that ordinary checks leave out has been started for a session left idle on a changed tree, apart from the hook, or stopped at a new prompt, and its last verdict is said.
- `hook:last-run-hooks`: A builder's check asked again on unchanged code is answered with the earlier run's whole output and exit code, and the builder is told that it was.
- `hook:listed-hooks`: Every guard the project hands over for the event has judged the call, and it is refused, held, rewritten, annotated or allowed as they answered.
- `hook:make-only-hooks`: A call that goes around a make target, or overrides what may not be overridden, is refused or turned into the target's form, and other calls are allowed.
- `hook:pool-idle-hooks`: The coordinating session's turn is held where the lane or a hold on it needs that session to act, and a second lane wait, watchdog or spec cycle is refused.
- `hook:readme-hooks`: A write that would create, change or remove a README in the tree without the GM's quoted authorization is refused.
- `hook:source-block-hooks`: A change that would not keep the GM's marked original writing byte for byte is refused unless his instruction is given for it.
- `hook:static-runs-hooks`: A task's third full static check since its last landing is refused, naming the checks for just the crates its change touches.
- `hook:wake-calls-hooks`: The coordinating session's model calls since it was last woken are counted, from its transcript.
- `hook:wakeup-hooks`: A timed wakeup outside a live loop is refused, and a turn cannot end with one still pending.
- `hooks-test:run`: The guards' test suites that were asked for (all, the changed ones or one) are known to pass or fail, with the run's other checks on guards and tools, and a pass is recorded for the content tested where it vouches for it.
- `hooks-test:slot-wait`: A turn is free at one of the machine's limited places for a compiler.
- `hooks-test:suite`: One guard's test suite, or one part of it, is known to pass or fail against the guard under test.
- `hooks-test:tool-build`: A tool of ours that the suites run (the guard or the gate program), with as a rule at most one of its crates changed since it was last compiled, is compiled, or its compile error is told.
- `lint-fix:lint-fix`: One named crate has had the linter's automatic fixes applied and been formatted, and is known to lint clean under the strict rules or is told what remains.
- `lint-fix:lint-joined`: The crates of one family among those named have had the linter's automatic fixes applied.
- `lint-fix:lock-wait`: No other run holds the tree's build output any longer.
- `lint-fix:slot-small`: A turn is free at one of the machine's limited places for a compiler working on one crate alone, or failing that at one of its other places.
- `lint-fix:slot-wait`: A turn is free at one of the machine's limited places for a compiler.
- `look-script:run`: The one number that a named script counts, over a process decision's records or over the lines the logs gained in the last seven days, is printed after its fixed words, and nothing is written.
- `make:arbiter-bundle`: What the round arbiter needs to rule on one tripwire or round cap is gathered: the rounds marked new, repeated or reversing, the edits, the cascade and the oscillation.
- `make:arbiter-ruled`: The round arbiter's ruling on a trigger, or on a batch of them, is recorded.
- `make:builder-checks`: The changed work in a builder's tree is known to pass or fail the checks that need no compiling, and each changed crate's tests that reach the change or are declared readers of the tree (not the crates built on it), with every red reported and a conflict with staging in a code file refused.
- `make:builder-done`: A task's work, confirmed to hold exactly what the builder's checks passed, is applied onto staging's tip, committed and handed to the landing lane, or it is refused or its unresolved conflicts are named.
- `make:builder-next`: The next task for a free builder tree is named with its brief command, the run list's passed-over tasks with their reasons and the pool's count against the builder limit, or why there is none.
- `make:builder-steps-cost`: For one day, or what the last three days' tellings came to, each builder step's total time and held memory over all builders are told against what its row states, with how often it ran, longest first.
- `make:builder-trees`: Each builder tree and the lane's tree is listed with the task holding it, since when, its build output's size and whether its work has landed, followed by the handed-in commits that develop does not yet hold.
- `make:decide`: The named task's plan section is bundled for the review it owes, or refused with every finding that must be fixed first; a task whose procedure replaces that review is told so, or has that procedure's own judgement asked for.
- `make:designate`: Which tasks and features may be handed out while usage is short is set, changed, cleared or listed with the reason for each, everything else but repairs, blocking filings and their follow-ups being passed over.
- `make:disk-sweep`: The disposable build output and scratch files on the machine that are due for removal are listed by part, and only with DRY=0 are they moved or deleted and the sweep logged.
- `make:docs`: The generated page of make targets matches the Makefile's own descriptions.
- `make:file-staged`: The coordinator's changes to its own files and to the named paths are committed and brought into staging, any other changed path being left alone and named.
- `make:format`: The Rust source of the settlement stages' crates, or of the one named crate or files, is in standard format.
- `make:guard-edit`: Edits to one named guard file are permitted for a limited period, with the reason recorded in the guard log.
- `make:guard-log`: The recorded guard firings that match the filters are listed, or one rule's firings are counted, alone or against another's.
- `make:guard-messages`: A changed guard's suite is known to pass or fail, and each of its messages that is past its budget or that no review has read is named.
- `make:help`: Every make target is listed with its one-line purpose.
- `make:hooks-test`: The named guard's test suite is known to pass or fail.
- `make:how-sure`: Two periods of hand-ins or two lists of figures are told apart as better, worse, the same or cannot tell, with the difference and its range and whether the work and settings were alike; with neither given, the smallest difference a trial could show is told.
- `make:lane`: The landing lane's present state is told: each waiting or batched hand-in, each open batch, the last landed batch, the open repairs and any difference between the runner's build and main.
- `make:lint-fix`: The named crates, with the machine's lint fixes applied and formatted, are known to pass or fail the strict lint, and in a builder's held tree to hold no function refused as too long, nor one split from it, above the lower length limit.
