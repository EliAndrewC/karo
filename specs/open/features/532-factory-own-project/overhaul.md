# What the split has cost, and the talks with the GM (FR-036, SC-017)

Points are of the week's limit of the account in use. Each is an estimate: the shares are weighed by us (`move-steps-first-run.md`, "The price").

| when (UTC) | what | the week stood at | spent on this feature |
|---|---|---|---|
| 2026-12-29T00Z to 13:26Z | the packages' ties, the settings, the first practice run (T39) | 50% to 64% | about 10 points; about 12 since the feature began |
| 2026-12-29T13:26Z to 18:40Z | what the first run found (S2836 to S2841, S2844), the second run (S2835), T40's section and its review | 64% to 70% | not summed apart: speed-up tasks ran beside it, so at most 6 points |
| 2026-12-29T05:01Z to 06:08Z and 20:12Z to 21:55Z | T48, the script and its first package, by three builders | 75% at 20:00Z | not measured in points; in tokens, below |

**The running sum**, by the lines above: about 12 points to 13:26Z, at most 6 more to 18:40Z, and T48, which no reading of the week separates from what ran beside it.

**T48's tokens**, read from its builders' transcripts: the first wrote 98,604 out, the second 66,722, the third about 20,000; read from the cache 13.4, 16.0 and some 4 million.

**The script's first package** (T48, 2026-12-29), `rust/gate/crates/task_base`: 9 places in its code that named a branch before, none after (`make split-count TIES=one-project`); it builds and its 47
tests pass. No line of it was left to do by hand.

**The script over every package**, in a throwaway copy of c8aaf4c994 (`make split-names`): 1,742 lines changed in 385 files, 903 names left in 245 files, 62 files with both. The changed copy compiles, and
its 13,306 tests pass. About 7 minutes for the script and 5 to 7 for the compile. The names left:

| names | why the script leaves them | one of them |
|---|---|---|
| 255 | no row of `renames.toml` names it | - |
| 210, 132, 60, 19 | a file of data, a shell script, a make file, a workflow | - |
| 163 | a lookup that reads a task's id | `rust/gate/crates/plan/src/plan/lint.rs`, `T\d` |
| 25 | a constant that a check looks for in the file's text | `rust/gate/crates/core/src/via_make.rs` |
| 19 | a constant with a list inside a list | `rust/gate/crates/cohort/src/push.rs` |
| 20 | matched against in a pattern (14 there, 5 as a constant), or read when the code is compiled (1) | `rust/gate/crates/checks/src/checks/spec_paths.rs` |

**Faults of the script the trial found**, each mended, with a test:

| fault | how it showed |
|---|---|
| a constant kept the names of whichever test asked first | tests that passed alone failed together |
| a constant became a `static` where a check looks for `pub const` in the text | `make_files` found no `OPERATIONS` |
| a test in the made-up project was given that project's names, and compared with its own | `comments`, `cohort`, `land_carry` |
| the count called a string that code looks for a message, which is excepted | the plan review read two; 4 of 168 were such |
| a name the project does not give began with `/`, and git ends a call that lists a path outside its tree | `ci`'s `gated-check` ended in an error; `karo` itself, which names no such folder, would have met it at once |

No fault changed the plan, so none was a case for a talk. For the batches (T49 to T52): most of what the script changes is branches; a batch that would only change words may be closed as not needed (the GM,
2026-12-29, 3:15 PM ET), so fewer than four may do.

**The first batch** (T49, 2026-12-31), the guards' packages but `lane`, `queue`, `lane_facts` and `tree_walk` of `guard/shared` (T52's): 162 lines changed in 42 files and 157 names left in 56 files
(`make split-names`, its own count; `git diff --stat` after the format: 50 files, 418 added, 265 removed). `shared/queue` and `task_add` changed too, where a use followed its constant. About 10 minutes, the script 73 s of them;
11,310 tokens out, 101,199 written to the cache and 1.36 million read from it, to the end of the checks (the builder's transcript). The changed crates' tests pass, and `core`'s and `task_brief`'s. No fault of the script met.
Left, for T53: 61 no row names, 43 task-id lookups, 28 in a file of data, 15 constants a check looks for in the file's text, 5 lists inside a list, 3 matched in a pattern, 2 constants used in a pattern.

**Trouble met.** The first run's: `move-steps-first-run.md`. The second's: `move-steps.md`, "What would have stopped the move"; all of it is in the steps now.

**The talk about the price**, 2026-12-29: the GM had been told 3 to 5% of a week, and it was passed. At 13:36Z they wrote: "I'm disappointed we reached this much usage without being done. I guess our
estimates of both time and tokens were massive underestimates, huh?" At 13:37Z they were given the spend, later the figure of 13 to 15 points for the whole, and they went on: with the split past 68% (Q17), with a cap of
80% (Q18, about 17:50Z), and at about 18:33Z: "I guess you can coordinate with the host session to actually do the move and stuff."

**The third batch** (T51, 2026-12-31): `make split-names` over the gate's `arbiter`, `checks`, `ci`, `core`, `measure`, `measure_session`, `trials`, `review_ledger`, `review_worlds`, `rustc` and the programs
`measure` and `reviews`; T25's `bundle` and `owed` are no package's folder now. 37 files changed. **A fault of the script for the batches**: it took names out of the scans `agent_waves`, `derived_quick`
and `docs_mechanism`, which read files this repository holds and gives no name for, and `make builder-checks` stayed green while `check tree-scans` went red. Those three files were put back, for T53.
A batch runs `check tree-scans` with its own build before its hand-in. Points of the week: not measured.

**The last batch** (T52, 2026-12-31), over the packages of T18, T26, T27 and T60 (`make split-names`, on 4f5e9233538): 396 lines changed in 119 files, 244 names left in 107 files. By hand: one line the
script wrote that did not compile (`task_add/twice.rs`), 12 `NAMES MAIN:` marks, and the check names and `folders.made` in `karo`'s own `names.toml`, without which three scans of the tree were red.

**The lines left by hand** (T53, 2026-12-31): the names script run twice more over the whole tree, 1,104 and 81 lines, for the branches held in constants; then by hand the map folders and packages that code acts on, and the last places that
make or match a task's branch. Branches written out in Rust that runs: 106 before, 20 after, and the bare words in 8 more files, which the count does not see and the plan review found. Two messages told a project with no maps of a file it has not. Left: shell and make files (S3253),
and the map project's lists of agents and commands in Rust (S3254). Points of the week: not measured.
