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

The crates whose tests are asked about, their tests counted with their other lines:

- `rust/gate/crates/author`: 1299 lines, 14 tests
- `rust/gate/crates/checks`: 25255 lines, 410 tests
- `rust/gate/crates/cohort`: 3967 lines, 57 tests

# The steps

- `make:owed`: The open items the session owes are listed, each with its id, its trigger and when it was owed.
- `make:pace`: What the tasks finished over a period compiled, waited and repeated beyond their own change, with the session's turns, refused stops and promotion's delays, is told against each figure's limit; the runner's own call also keeps the result and sends what is past a limit to a reader.
- `make:plan-delta`: The plan sections that have changed are gathered together as one bundle, ready for a reviewer.
- `make:plan-section`: The task's own section of the plan is told and, while question 2 of a process change is unanswered, so are the history entries to read first for its rule.
- `make:plan-verdict`: The reviewer's verdict on the changed plan sections is on record for that task or feature, including, where a round arbiter's accept is named, an accept past the cap on review rounds.
- `make:pool-hold`: The named picks are on record as held for the GM's go, each until the end stated for it, and are passed over with that reason until lifted or started, or the holds that stand are listed; where asked, newly filed tasks are also held as they are filed.
- `make:process-refs`: The named process decision's reference file, and that of every other decision its references affect, lists where it is cited, which outside files name it, and which paths, features and tasks its own files name.
- `make:promotion-fix`: The repair of a red promotion has passed promotion's own checks with current develop merged in and develop has moved to it, or nothing has moved and every red or conflict is told.
- `make:quick`: It is known whether the whole tree passes the checks of its documents, text and derived files that compile nothing.
- `make:rule-history`: It is told what was tried before at a process rule: the rule's words, what a change to it owes, and the related history entries to read; or, for searched words, every rule card and history entry that holds them.
- `make:rust-compiles`: It is known whether each named crate, its tests included, compiles.
- `make:rust-test`: It is known whether the tests of the modules being changed pass.
- `make:split-count`: It is known how many of the tracked files, process decisions and open tasks belong to the factory, to the map project and to the project settings, how many are unplaced, and what ties the two sides together, or the asked-for list of these.
- `make:task-add`: What a builder found and left undone is filed as a task.
- `make:task-files`: Every task kept as its own file, for one feature or else all standalone and feature tasks, is listed with its id, whether open or closed and its title, and each malformed one is named with what is wrong.
- `make:task-time`: It is told, for every task landed in the window across features, how long it took and held things up, broken down by category and by command or program, as shares of the task and of the window.
- `make:task-time-turns-and-tokens`: It is told, from the usage log, what the tasks done on develop in the window took in time, tokens and turns, what that went on and what held them up, what used the week's allowance, and which tasks or hours have nothing logged.
- `make:ttt`: A page, with its link and a line for each task, reports what the tasks finished between two times took in time, turns and tokens, where the builders' time went, and step by step what happened in the typical and slowest tasks.
- `make:under-load`: It is known how many of a hundred runs of one crate's one test, twenty at a time beside a full machine, failed or were cut off, and what the load was, with none of those runs left running.
- `make:wait-reply`: The plan review's reply has arrived.
- `make:word-origin`: The commit that brought a given word into the files is known, with its date and subject, or on request the commits whose messages hold it.
- `pace:tool-build`: The program that `make pace` runs has been compiled from the tree's sources as they stand, as a rule with at most one of its crates changed since it was last compiled.
- `plan-section:plan-section:read`: The plan sections of the task, decision, step or heading asked for have been read from its feature's plan, or the archive of finished sections.
- `plan-section:plan-section:start`: The program that prints the plan section has been started for the call and is ready to read the plan.
- `plan-section:run`: The caller has been shown exactly the plan sections of the task, decision, step or heading asked for (with those they cite or the task's question lists where asked), and, while a process change's second question is unanswered, the history entries to read first for its rule.
- `process-looks:run`: Each due look at a process change has had its figures taken and recorded in its decision's record on staging, and whatever needs an agent's judgment (a hand fix's rule, unmeasured effects, a figure past its line or one no command prints) has been asked for.
- `promotion-fix:build`: The crates that promotion's checks need compiled for the repair, in the builder's held tree, are compiled, or what does not compile is named.
- `promotion-fix:run`: The committed repair of a red promotion has passed promotion's own checks with develop merged in and develop has moved to it, or nothing has moved and every red, conflict or other ground for refusal is named.
- `promotion-fix:slot-tell`: The machine's limit on compilers has been told of a build about to start: whether it has anything to compile and whether it may take the small place or needs a full one.
- `promotion-fix:suite`: The test suite of a guard or hook that the repair's checks ask for has run, and its result is known.
- `promotion-fix:test`: The tests of the crates that promotion's checks ask about have run on the repair, and each failure is named.
- `promotion:builder-steps`: Every step that builders pay for has been held against the list of such steps: one the GM had taken out is refused, one with no row, past its row, refused by its reader or figures, or never read is named to be filed as a task, and once a day the coordinating session is told of each step past twice its stated minutes or memory.
- `promotion:hooks-changed`: The test suites of the hooks whose own sources, scripts, suites or fixtures changed since develop have passed, or their failures are named.
- `promotion:rust-changed`: The tests of the crates whose own files changed since develop, and of crates built on them that name an altered public item, have passed, or their failures are named.
- `queue:run`: The caller has been shown all work the scheduling policy would hand out now, in order with the reason for each place, then each task holding something the GM called out in the last 7 days that stands behind other work, then the next pick for a builder.
- `quick:quick`: The project tree has passed the checks of its documents, text and derived files that compile nothing and been recorded as locally green, or each fault is named.
- `rust-compiles:check`: Each crate named, tests included, is known to compile, or the run is red for one that does not.
- `rust-test:build`: The test programs of the crates whose tests are to run are compiled from the sources as they stand, or what does not compile is named.
- `rust-test:kept-read`: It is known from the crates' source files as they now stand which of their earlier green results still hold.
- `rust-test:lock-wait`: No other run holds the directory this tree's crates are built in.
- `rust-test:run-keep`: The run's output and result are kept for the code the check left, so that a later call on the same code can be answered with them.
- `rust-test:run-start`: It is known whether a kept output or a run already going answers the call, and where neither does, the run has been started.
- `rust-test:shared-began`: The tree no longer holds its own compiled copy of any library that its task has stopped changing and that the builds shared between trees have with the same text, so that the shared one is used.
- `rust-test:slot-small`: A turn is free at one of the machine's limited places for a small compile.
- `rust-test:slot-tell`: Whether each compile about to start is to take a small or a large share of the machine is known, with the reason, from what has changed since it was last built.
- `rust-test:slot-wait`: A turn is free at one of the machine's limited places for a compiler.
- `rust-test:test`: Whether the tests asked for pass is known, with each failure told, for the Rust crates whose sources, test program or declared reads changed since their last green run; the others' green results still stand.
- `rust-test:times-back`: Each source file that a checkout wrote again, with the content its last build read, carries that build's file time again.
- `rust-test:times-kept`: The file time of each source as the build read it is recorded, so that it can be given back to a file later rewritten with the same content.
- `rust-test:tool-build`: The project's own tool that the command needs is compiled and matches the code it is to answer for, where as a rule at most one of its crates has changed since it was last compiled.
- `rust-test:tool-start`: Which build of the project's tool answers for the tree is known, and that tool is started and ready for its command.
- `rust:slot-wait`: A turn is free at one of the machine's limited places for a compiler.
- `rust:tool-build`: The project's own tool that the command needs is compiled and matches the code it is to answer for, where as a rule at most one of its crates has changed since it was last compiled.
- `split-count:split-count:ties`: The ties from one side to the other among the factory's, the map project's and the project settings' files are known by kind, each with its file and line, from the content of the tracked files.
- `static:cover-run`: Which lines of the Rust crates' code their tests reach is known, and any short of the required coverage is told, for the crates whose inputs changed since their last green result.
- `static:lint`: Every lint finding in the Rust crates is told, or each is known to be clean, checking those whose inputs changed since their last green result.
- `static:run`: Every static check of the project has passed or failed, with all the failures reported together.
- `task-add:run`: A new task is filed under the next free id as a file of its own holding what was given and the questions it must answer, or the filing is refused with what is wrong or missing.
- `task-add:task-add:asks`: The new task's title and details are read, the feature it belongs to is known, and which of the project's questions it must answer is worked out, with anything missing or wrong noted for refusal.
- `task-add:task-add:checks`: The one newly written task file has passed the checks on what was written, or the filing is refused with what failed.
- `task-add:task-add:holds`: Whether a like task is already filed is known and told, and the new task's hold and priority are settled from its feature and its words.
- `task-add:task-add:lists`: The question lists that apply to the task's types and sort are attached to its text, with the research it owes.
- `task-add:task-add:read`: The tasks already filed are known, from the project's task files and lists.
- `task-add:task-add:rule`: The process rule the task names is found, and its figure, need and purpose entries are each accepted or noted as missing or wrong, for the one task being filed.
- `task-add:task-add:start`: The command's program is running with the words of the filing it was given.
- `task-files:run`: Every task that is a file of its own, for one feature or all of them with the standalone ones, is listed with its id, open or closed state and title, and each malformed file is named with what is wrong.
- `test-times:slot-wait`: A turn is free at one of the machine's limited places for a compiler.
- `test:rust/gate/crates/author`: The authoring tools' crate (claiming work and anchored edits): whether its unit tests pass is known, their program having been compiled in a step before this one, with each failure told.
- `test:rust/gate/crates/checks`: The crate of text checks and the spec lint: whether its unit tests pass is known, their program having been compiled in a step before this one, with each failure told.
- `test:rust/gate/crates/cohort`: The crate of the push's checks and gates: whether its unit tests pass is known, their program having been compiled in a step before this one, with each failure told.
