`builder-brief:run` | A builder's brief head has been printed for the named task or tasks, sized within its limits and marked for dispatch, with the task's tree held for it, or the request has been refused with the commands to run instead.
`builder-checks:base` | The commit that this tree's change is measured from is known.
`builder-checks:build` | The tests of each named changed crate that reach the change are compiled, or the compile errors are told.
`builder-checks:check` | Each changed crate where none of its tests reach the change has been compiled, and any compile errors are told.
`builder-checks:check:comment-form` | It is known from the Rust files under `rust/` whether any has a `///` or `//!` comment where only `//` is allowed, and each such line is named.
`builder-checks:check:feature-sets` | A change to a Cargo manifest under `rust/` that gives a library a second feature set is refused, judged from every manifest there as it is now and as it was at the base.
`builder-checks:check:make-lists` | A make target, gate command or moved verb that the change adds without its required line in the matching list is refused and named.
`builder-checks:check:md-size` | It is known whether any document the change touches is over its size limit, and one that is gets refused.
`builder-checks:check:process-idents` | The process decisions the change touches have their citations checked, with faults in the change's files told and their lists of citing files written up to date.
`builder-checks:check:spec-lint` | It is known whether the spec and task files the change touches are laid out as they must be, and each finding is told.
`builder-checks:check:split-ties` | It is known whether the change newly ties the factory's code to the project it works on, or adds a code file on neither side, and each such case is refused.
`builder-checks:comments` | It is known whether the change is to comments and documents alone, and so needs no compile or test.
`builder-checks:format` | It is known whether each changed Rust file parses, and any assert message that formatting would leave on a line of its own is named.
`builder-checks:green-tree` | The exact files of the tree being checked are recorded, so the hand-in can confirm that a green was given on them.
`builder-checks:lock-wait` | No other run holds the build output this run needs.
`builder-checks:make-start` | The requested make command has started and is ready to do its work.
`builder-checks:meets-staging` | It is known whether the work would conflict with staging's tip, and a conflict in code is refused before anything compiles.
`builder-checks:reach-pick` | The tests of the changed crates that reach the change are known.
`builder-checks:run-keep` | The finished run's output is kept against the code it answered for.
`builder-checks:run-start` | An earlier or ongoing run that answers for the code as it stands has been found, or a new run has started.
`builder-checks:slot-small` | A turn is free at one of the machine's limited places for a compiler.
`builder-checks:slot-tell` | A turn is free at one of the machine's limited places for a compiler, and what is being waited for has been told.
`builder-checks:slot-wait` | A turn is free at one of the machine's limited places for a compiler.
`builder-checks:test` | The tests of the changed crates that reach the change have run, and every failure is told.
`builder-checks:times-kept` | It is recorded which version of each source file the latest builds read, so a later run can tell which files have changed since.
`builder-checks:tool-start` | The program that answers the checks is ready to run.
`builder-done:apply` | The task's work stands on staging's tip, uncommitted, or the files with conflicts no rule resolves are left in the tree and named.
`builder-done:apply:detach` | The scratch reference and base needed to resume a stopped hand-in are recorded.
`builder-done:apply:pick` | The work's changes are applied on staging's tip, and any conflicting files are known.
`builder-done:apply:scratch` | The task's work is held in a scratch commit that it can be applied from.
`builder-done:apply:sweep` | UNKNOWN: searched `scripts/` and `rust/gate/` for `apply:sweep` and for a hand-in part named `sweep`; the name turned up in a timing test's sample lines, with nothing that says what it is for.
`builder-done:base` | The commit at staging's tip is known.
