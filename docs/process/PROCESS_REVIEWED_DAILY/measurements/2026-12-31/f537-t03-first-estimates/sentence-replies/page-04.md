`hook:SubagentStop` | An agent that tried to stop is held if a background command of its own still runs or a builder's task is not ready to land, and otherwise ends with its return and cost recorded and the review and plan holds that waited on it settled.
`hook:UserPromptSubmit` | The session has been told what bears on the new prompt (the lane's state, finished or stalled runs and agents, items owed and now due, the last idle test verdict), any idle test run is stopped, and the prompt is recorded.
`hook:batching-hooks` | A run of single bare reads has been refused or warned about, from the session's recent turns, and any other call is allowed.
`hook:builder-confine-hooks` | A builder's write that would land outside its own tree is refused, as judged from its brief and the tree assigned to it, and other calls are allowed.
`hook:builder-stop-hooks` | An agent stopping with a background command still running, or a builder stopping with its task not ready to land, is held and told what remains, and otherwise the stop goes through.
`hook:checks-hooks` | A check's dispatch, launch and return are recorded in the check state, a dispatch or write that the state holds is refused, and held plan text that a call changed is written back.
`hook:clone-sync-hooks` | An edit is known to be in the session's own tree on a current base, or is refused (a clean tree behind its base being brought up to date first), and a prompt has been told the lane's state and the tracked active-feature pointer.
`hook:context-cap-hooks` | A builder past the context cap has its calls refused and is told to write its handoff and stop, and everyone else is allowed to go on.
`hook:escalation-hooks` | A turn cannot close with review findings or questions for the GM that no independent check has filtered, or with a deferred promise not on the owed list, and lapses and owed items are recorded and said.
`hook:event-log-hooks` | Each hook event has one line in its feature's event log, saying what happened, when, in which session and at what cost.
`hook:finished-run-hooks` | The session has been told of any finished run or dead waiter it did not know of, and a turn cannot close over a gate, test or check run that nothing will wake it for.
`hook:gate-write-hooks` | A write into a tree whose own full gate is running is refused where the gate would see it, and other writes are allowed.
`hook:guard-file-hooks` | An edit of a guard file is refused unless it was declared deliberate, as is a Makefile recipe comment that would run a command, and reading a guard file has said what an edit will need.
`hook:idle-tests-hooks` | A session left idle has the expensive tests run on its changed tree and the verdict recorded, and a new prompt stops any such run and says the last verdict.
`hook:last-run-hooks` | A builder's slow check asked again on unchanged code is answered with the earlier run's whole output and exit code, and the builder is told that it was.
`hook:listed-hooks` | Every guard the project hands over for the event has judged the call, and it is refused, held, rewritten, annotated or allowed as they answered.
`hook:make-only-hooks` | A call that goes around a make target, or overrides what may not be overridden, is refused or turned into the target's form, and other calls are allowed.
`hook:pair-hooks` | A review dispatch whose work is not ready for it (no green gate for the content, unmet prerequisites, a round not yet due or allowed) is refused, and a turn cannot close with a refused dispatch neither sent again nor answered for.
`hook:pool-idle-hooks` | The coordinating session's turn is held where the lane or a hold on it needs that session to act, and a second lane wait, watchdog or spec cycle is refused.
`hook:readme-hooks` | A write that would create, change or remove a README in the tree without the GM's quoted authorization is refused.
`hook:source-block-hooks` | A change that would not keep the GM's marked original writing byte for byte is refused unless his instruction is given for it.
`hook:static-runs-hooks` | A task's third full static check since its last landing is refused, naming the checks for just the crates its change touches.
`hook:wake-calls-hooks` | The coordinating session's model calls since it was last woken are counted, from its transcript.
`hook:wakeup-hooks` | A timed wakeup outside a live loop is refused, and a turn cannot end with one still pending.
`hooks-test:run` | The guards' test suites that were asked for (all, the changed ones or one) are known to pass or fail, with the run's other checks on guards and tools, and a pass is recorded for the content tested where it vouches for it.
`hooks-test:slot-wait` | A turn is free at one of the machine's limited places for a compiler.
`hooks-test:suite` | One guard's test suite, or one part of it, is known to pass or fail against the guard under test.
`hooks-test:tool-build` | A tool of ours that the suites run (the guard or the gate program) is compiled, or its compile error is told.
`lint-fix:lint-fix` | One named crate has had the linter's automatic fixes applied and been formatted, and is known to lint clean under the strict rules or is told what remains.
`lint-fix:lint-joined` | The crates of one family among those named have had the linter's automatic fixes applied.
`lint-fix:lock-wait` | No other run holds the tree's build output any longer.
`lint-fix:slot-small` | A turn is free at one of the machine's limited places for a compiler working on one crate alone, or failing that at one of its other places.
