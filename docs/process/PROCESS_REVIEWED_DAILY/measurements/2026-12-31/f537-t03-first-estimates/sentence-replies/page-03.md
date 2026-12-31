`check-tier:build` | The code of the changed crates, and the programs that check-tier's checks need, are compiled, or the compile errors are reported.
`check-tier:guard-cases` | It is known, for each guard whose test cases promotion's checks run over the change, whether the guard answers every case as expected, and any failing case is named.
`check-tier:kept-read` | It is known which of the crates to be checked already passed their tests on code that has not changed since, and which still need their tests run.
`check-tier:run` | UNKNOWN: scripts/make/tiers.mk, the tier's knob `check-tier-checks`, and `rust/gate/crates/` searched for a step named `run`; nothing showed what it is for under check-tier.
`check-tier:shared-fill` | Once promotion's tests are green, the commit's libraries that those tests did not compile are compiled and available to every builder's tree.
`check-tier:slot-tell` | It is known how large each coming compile is, and so which of the machine's compiler turns it needs.
`check-tier:slot-wait` | A turn is free at one of the machine's limited places for a compiler.
`check-tier:suite` | It is known whether the guard suites that the change calls for pass on the snapshot of staging being checked, and each failure is named.
`check-tier:test` | It is known whether the tests of the crates that the change reaches pass on the snapshot of staging being checked, and each failure is named.
`crate-checks:lint-fix` | Each crate named by CRATE= has the machine-fixable lint findings fixed and its files formatted, and it either passes the strict lint or has its remaining findings reported.
`crate-checks:lint-joined` | The named crates that needed it have their machine-fixable lint findings fixed and their files formatted, and it is known whether they pass the strict lint together.
`crate-checks:slot-wait` | A turn is free at one of the machine's limited places for a compiler.
`decide:decide:approach` | It is known whether each task of the plan section, and each task built inside it, says how its work is to be done, and any that does not is named for refusal.
`decide:decide:change` | It is known whether each of those tasks that changes a process rule names the rule and answers the questions owed on such a change, and what is missing is listed.
`decide:decide:checklist` | It is known whether the task's plan section meets the filing checklist, and what it lacks is listed.
`decide:decide:lint` | The layout and deferral faults of the task's plan section are known, such as a found-and-left item without its reason, filed task and order.
`decide:decide:questions` | It is known whether the questions due before the work are answered for each task in the section, and each unanswered one is named.
`decide:decide:read` | The plan section of the named task or tasks in the feature is in hand, or the command is refused because no section names one of them or the bundle is not allowed.
`decide:decide:start` | It is known which feature and tasks are to be ruled on and whether a plan review applies to them, as against a procedure that replaces it.
`decide:run` | One task's or one bundle's plan section has either passed what is asked before a review and is ready for the spec-fidelity reviewer's ruling, or is refused with every finding listed.
`decide:run-keep` | The result of this `make decide` run is recorded against the files as they stood, for a later identical call to be answered from.
`decide:run-start` | It is known whether this same command already has a recorded result on unchanged files.
`decide:tool-start` | The project's own program that answers `make decide` is ready to run.
`develop-fix:build` | The code of the fix, picked onto develop in a scratch tree, is compiled with what its tests and promotion's checks need, or the compile errors are reported.
`doc-checks:run` | It is known whether the tree passes the text, size, ident, tree and derived-file checks, with nothing of the engine compiled, and each failure is named.
`figures:suite` | Every recorded measurement of the named spec, or of every spec that has them, has been taken again and what moved is reported, a moved count failing and a timing outside its band only reported, with the recording file left as it was.
`format:format` | The Rust files of every crate in scope, or of the named crate or file alone, are in the standard format.
`guard-messages:guard-cases` | The test cases of the guard named by SUITE= have been run, it is known whether they pass, and the messages the guard rendered are on record to be judged.
`guard-messages:slot-wait` | A turn is free at one of the machine's limited places for a compiler.
`guard-messages:tool-build` | The guard program, as the tree's code has it, is compiled and ready to render its messages.
`help:run` | Every `make` target is listed with its one-line purpose.
`hook:Stop` | It is known whether the session may end its turn, with the reason given where it is held, and a session with something later owed to it, as the idle and watchdog hooks judge, is woken for it.
