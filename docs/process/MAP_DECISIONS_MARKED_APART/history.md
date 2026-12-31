## 2026-12-30: A citation of a decision that another project holds is no claim here (F532.T28)

- **Weighed**: a further attempt after S2950, not enough because other: it let such a citation pass `check process-idents` by a list, and left the claims, which do not read that list. They took each one for a claim of
  this repository, owed a check against a decision whose text is not here, and wrote the map project's decision into the index.
- **Taken**: the claims read `.settings/project/decisions-elsewhere.json` too. A decision on it is left out of what a claim cites, and a citation of nothing else is no claim. One on no list and with no folder is still told.
- **Taken**: let go: nobody judges whether the code here still follows the map project's decision that it cites. The two repositories stand apart, and a judge here has no text to read.
- **Taken**: `refs.json` and `docs/generated/make-targets.html` stay as they are: the first is made of files this repository tracks and names no path of the other's, the second repeats the make files' own words, written by hand.
- **Rejected**: every citation with no folder here passed over: a decision's name written wrong would go unseen in the claims.
- **Reopens**: a row of `docs/process/claims-index.json`, written after this, that names a decision with no folder here, 1 at a look.

## 2026-12-29: A push, a landing and a sync-in ask the project for what only a project has (S2936)

- **Weighed**: a further attempt after S2837 and S2932, not enough because other: S2837 mended the Rust tests and S2932 one hook suite, and left the push itself asking for the map
  project's checks. The cause is the one F532.T24 names: the tools were written for one project, so they name its things as if they were always there. S2908 has the other suites.
- **Taken**: `marked_stay_behind` for the push, the landing's first pass and the sync-in: a check of the project's own work is owed where the project has a list of that kind, a
  gate script or a make target where its tree has the file or the rule. A list that is broken, or lacks the line, leaves the check owed.
- **Taken**: let go: a project that loses a gate script, a make target or a whole list is asked for it no more, and nothing refuses that. The looks count them in the map project.
- **Rejected**: the cases alone taken out of the two suites: every push of the tools' own repository would still be refused.
- **Reopens**: a gate, list or target of the map project's gone with no task that says so, 1 at a look.

## 2026-12-29: The make recipes' suite asks only of recipes that stand here (S2932)

- **Weighed**: a further attempt after S2837, not enough because other: it mended the Rust tests and left the hook suites. The cause is the one F532.T24 names: the tools were written for one project,
  so their tests name its things as if they were always there. S2908 has the other suites.
- **Taken**: `marked_stay_behind` for `tests/hooks/test-makefile-layout.sh`: six cases of the map project's recipes go, and the exemptions only its recipes had. The own-build case (S1921) runs `research-backlog`.
- **Rejected**: the cases moved to the map project: it has no suite that holds its recipes to `UNBUILT`, and each case asks of a recipe that stands here.
- **Reopens**: a case of that suite that fails for a target no make file here has, 1 at a look.

## 2026-12-29: New ties are refused no longer, since the two stand apart (S2901)

- **Weighed**: a further attempt after F532.T06, not enough because other: it was for the time before the split, and said no end. The GM, 2026-12-29: "when we do that split,
  we shouldn't then check every single time forever to see if the split is still done".
- **Taken**: `new_tie_refused` is gone, with `check split-ties`, its step in `make builder-checks`, what `make pace` filed, and the looks at F532.T06 and F532.T08. The split is
  made (F532.T40): code of the other repository does not compile, whoever calls it.
- **Taken**: let go: a new name of the maps in the tooling's code is refused by nobody, nor is a new code file that `.settings/split/` puts on no side. `make split-count` still counts both, for the open tasks that take them out or count
  over both repositories: F532.T28, F532.T30, F532.T41, F532.T48 and F532.T53. It runs when it is asked for.
- **Rejected**: the check kept for names alone till F532.T30 closes: it is the check at every task that he asked to be rid of.
- **Reopens**: F532.T30 finds more names in code that runs than F532.T48 and F532.T53 left.

## 2026-12-29: The factory's tests read no file that only the map project has (S2837)

- **Weighed**: a first attempt at this trouble, which F532.T39 found and left. The cause is the one F532.T24 names, in the tests: the tools were written for one project, so their tests read its files as if they were always there.
- **Taken**: `marked_stay_behind` for tests: a made-up project (`l7r_project::testkit::shop`), and the tests of the map project's own files moved to `rust/maps/tasks/src/own_lists.rs`.
- **Taken**: a question list whose page is not in the tree is no list. A page lost by accident is caught by the test that holds the lists against the tree.
- **Taken**: `.settings/split/elsewhere.json` names what the factory's code still spells and its tree may lack, till F532.T53 takes the names out.
- **Rejected**: the tests skipped where the project is absent: they would say nothing in the factory's own repository.
- **Reopens**: a test of the factory's red in its repository for a file it does not hold, above 5 at a look.

## 2026-12-29: The agent census is asked of the measurements, no longer of the record's commands (S2826)

- **Weighed**: a further attempt after F532.T98, not enough because it freed the census's code of the maps' crates and left its verb in the dispatch of `rust/gate/crates/record`, and after F532.T97, which handed that dispatch to the project's commands, the census with it. The cause is the one F532.T24 names: the tools were written for one project, so its code was called as a library.
- **Taken**: `marked_stay_behind` for code: `measure agent-census` in `rust/gate/crates/measure/src/measure.rs`; `record` builds on `trials` no more.
- **Taken**: it keeps its turn on the machine (`MEMORY_BOUGHT_WITH_TIME.record_takes_turns`): its line of `heavy-commands` is `measure agent-census`, and `scripts/gates/l7r-gate.sh` names the places' directory to `measure` too.
- **Rejected**: the old verb kept beside the new: the one recipe that ran it moves with it, and `record` would be tied to `trials` still.
- **Reopens**: a verb of `rust/gate/crates/record/src/record.rs` that serves any project, 1 at a look.

## The landing asks the project for its cohort, its engine's files and its work budget (2026-12-29, F532.T26)

- **Weighed**: a further attempt after F532.T09 to F532.T25, F532.T60, F532.T64, F532.T66, F532.T67, F532.T68, F532.T71 and F532.T75, not enough because each moved other code. The cause is the one F532.T24 names: the tools were written for one project, so its code was called as a library.
- **Taken**: `marked_stay_behind` for code: `rust/maps/landing`, three lines of `.settings/project/landing.toml`. A listed program that fails stops the landing.
- **Rejected**: the calls into `claims` in the same change: too large for one builder. F532.T79 takes them.
- **Reopens**: a landing stopped by one of the three programs, 1 at a look.

## The landing and the hand-in ask the project for its claims (2026-12-29, F532.T79)

- **Weighed**: a further attempt after F532.T26, not enough because it left the claims for want of room, and after the tasks it names, which moved other code. The cause is the one F532.T24 names: the tools were written for one project, so its code was called as a library.
- **Taken**: `marked_stay_behind` for code: seven more lines of `.settings/project/landing.toml`, answered by `rust/maps/landing/src/claims.rs`; a filed closing asks `close-owed` of `tasks.toml`, which stood.
- **Taken**: a program that cannot start stops a landing, and at a hand-in is said and passed by, so that its own mend can be handed in. An answer of `claims` that is no pass is shown, for a program that failed looks the same.
- **Taken**: the memo of a clean commit's claims (S1847) goes: each closing judged is a program of its own, 0.3 to 0.5 s more for a commit that differs under `specs/` alone.
- **Rejected**: a line for each command of `l7r-gate claims`: `claims` takes its words.
- **Reopens**: a landing or a hand-in that says one of the seven failed, 1 at a look.

## The round arbiter asks the project for what the maps add (2026-12-28, F532.T25)

- **Weighed**: a further attempt after F532.T09, F532.T10, F532.T11, F532.T14, F532.T18, F532.T19, F532.T22, F532.T24 and F532.T68, not enough because other: they moved map code, names and general helpers, and the arbiter called code that is
  truly the maps'. The cause: a factory tool called the project's code by name, for want of one way that any caller can ask for it.
- **Taken**: `marked_stay_behind` for code: seven names in `.settings/project/bundles.toml`, each a program given one JSON object. The maps' is `rust/maps/bundles`.
- **Taken**: how a round's findings stand to the rounds before it is any review's, so it goes to a crate of the factory's, `round_marks`, which the record's bundles use too.
- **Taken**: a listed program that fails refuses the bundle or the ruling; a part left out unsaid would be ruled on as if nothing were owed. An accept is answered before its ruling is written, since a ruling is binding and cannot be made again.
- **Rejected**: one program that writes the whole bundle for the maps: the rounds, the edits and the cascade are the same for any project's reviews.
- **Rejected**: `bundle` and `owed` moved to `rust/maps/`: a crate's side is told by the list, not by where it stands (plan D8).
- **Reopens**: a bundle or a ruling refused for a listed program, or a part of the maps' found in the arbiter's own code.

## 2026-12-29: The project's switches out of the crate that judges a push (F532.T67)

- **Weighed**: a further attempt after F532.T24, F532.T64 and F532.T66, not enough because each moved other code; `make switches` stayed a module of the gate's `ci` crate. The cause is the one
  F532.T24 names: the tools were written for one project, so its code was called as a library.
- **Taken**: `switches` is a module of `rust/maps/checks`, started by the line `switches` of `.settings/project/commands.toml`. The verb stays the gate's, so every caller asks as it did.
- **Taken**: a program that gives no answer is exit 2, and nothing is skipped by it: `map-skip` lets the step run, and `gate.mk` reads the port as `unreadable`, by which `make done` runs the seed roll and the reference step both.
- **Taken**: `switches idle`, the idle timer's mark, stays the gate's, as `ci/idle.rs`: every project's gate asks it.
- **Rejected**: the module moved whole, the idle mark too: with no answer a `make done` run by hand is recorded as the timer's, and grants no push.
- **Reopens**: the switches asked for and no answer given, 1 at a look.

## 2026-12-29: The pointers to the research leave the gate, and a filing asks the project of a copy (F532.T75)

- **Weighed**: a further attempt after F532.T64 and F532.T66, not enough because they moved checks asked of a whole tree, and this one is asked of a copy that is no repository; and after F532.T09 to F532.T24, not enough because each moved other code. The cause is the one F532.T24 names: the tools were written for one project, so its code was called as a library.
- **Taken**: `marked_stay_behind` for code: `research-pointers` is a line of `.settings/project/checks.toml`, and `spec-rows` beside it answers a filing of one feature directory of a copy.
- **Taken**: what a copy holds is the project's to say, `spec-rows-files` and `spec-rows-names` of `names.toml`. The names go in one file: a file each took 2.6 s to make and remove for the 7,486 pages of the record.
- **Taken**: no answer holds the directory, said apart from the findings, so that one that stood before never cancels it.
- **Taken**: the copy knows the sources' names too. Before, a pointer to a source that stands was a finding.
- **Rejected**: the copy made a repository, so that the whole tree's check could be asked of it: a filing would pay for the tree.
- **Reopens**: a filing held because `spec-rows` gave no answer, 1 at a look.

## 2026-12-29: The research a task does, as it is filed, briefed, ticked and closed, is asked of the map project's program (F532.T71)

- **Weighed**: a further attempt after F532.T60, not enough because it took a task's start alone and left the tick, the filing and the brief by name; and after the tasks it names, which moved other code. The cause is the one F532.T24 names: the tools were written for one project, so its code was called as a library.
- **Taken**: `boxes`, `filed`, `briefed` and `close-owed` in `.settings/project/tasks.toml`; the first three are `rust/maps/tasks`, the last a verb of the implementation check that stood already.
- **Taken**: an answer that is neither a refusal nor one that reads stops the tick, the filing, the brief or the close.
- **Rejected**: `rust/maps/tasks` built on `claims` for `close-owed`: the verb answers it with no new dependency.
- **Rejected**: the three shared modules moved now: open tasks still call them. F532.T81 takes them.
- **Reopens**: a tick, a filing or a brief stopped because the program was not built, 1 at a look.

## 2026-12-29: What the checks of a renamed tree read is renamed with them (F532.T74)

- **Weighed**: a further attempt after F532.T38, not enough because it ran `make rust-test` alone on its copy, where neither the launcher, nor the list of sizes, nor the audit entries' `covers: ` lines are read by their names.
  The cause: a name was judged by where it stands, never by what reads it.
- **Taken**: a program of the project's that the tooling starts by a name made from its folder is renamed with the tooling, since the launcher could not find it else.
- **Taken**: a file that stays keeps its name where others write it, and a record's lines that a check finds a file of today by are renamed (`record fields`).
- **Rejected**: a row of `kept names` for each such file: the next record with an old name would be missed again.
- **Rejected**: the launcher reading each program's name from its `Cargo.toml`: it is asked at every call of a hook.
- **Measurements**: `specs/*/features/532-factory-own-project/renaming.md`, "The checks on a renamed copy".
- **Reopens**: a check that is red in a renamed tree and green in the tree it was made from, or one that reads another number of files there.

## 2026-12-29: The reds of a renamed copy that F532.T74 left untraced (F532.T92)

- **Weighed**: a further attempt after F532.T38 and F532.T74, not enough because T74 left four suites and `rust lint` without a cause. The cause is the one T74 names, a name judged by where it stands and
  never by what reads it: here a text that the map project's code writes and the factory's reads.
- **Taken**: `l7r pool` and `DIAGRAM_SKIP_RENDER` are `kept names`. Every quoted string with an old name was compared before and after; no other is read across.
- **Taken**: `test-make-only-hooks.sh` takes the main checkout of its own repository, not a path written out.
- **Taken**: found beside it, red under the old names too since F532.T26: the made-up trees of the review gate's and the cohort gate's suites lacked `.settings/project/`, so both gates read a question not answered as `integrated`.
  They copy it now (`project_copy` of `tests/hooks/makefile.sh`).
- **Taken**: how a copy is to be set up, in `renaming.md`: two of the four suites were red for the trial's own settings.
- **Taken**: `rust lint` run to its end on the renamed copy. It is red, and it is not yet known which of its findings are the renaming's: F532.T99.
- **Rejected**: the program told to find such texts by itself: `DIAGRAM_ALLOW_MAIN` stands on both sides too and is the factory's, so a person has to say.
- **Measurements**: `specs/*/features/532-factory-own-project/renaming.md`, "The checks on a renamed copy".
- **Reopens**: a suite red in a renamed copy set up as `renaming.md` says and green in the tree it was made from.

## A promotion in another project asks for no list and refuses no read that only the tools' own tree is held to (2026-12-30, S3179, `marked_stay_behind`)

- **Weighed**: a further attempt after S2936, not enough because it mended the push, the landing and the sync-in and left the promotion's own checks, which no other project had run yet. **The cause**: the one
  F532.T24 names: the tools were written for one project, so they name its things as if they were always there.
- **Taken**: `make builder-steps` passes, and says so, in a tree with neither the tools' launcher nor a list. The tools' own tree without its list is refused as before.
- **Taken**: the old commit ids of a rewrite of `main` (`history-rewrite-*`) are no record of `records_laid_at_once`: nothing adds to them and a landing reads them, so the project's test may declare them.
- **Taken**: a kept guard's launcher names its binary when asked, as the gate's does; it ran the guard with no words and printed its usage. The suites themselves run by S2839.
- **Rejected**: the check left out by the runner for such a project: the runner would have to know whose list it is, and a call by hand would still be red.
- **Rejected**: the read taken out of the map project's manifest: its test would then stand over a change to the ids it holds.
- **Reopens**: a promotion check of another project red for a file that only the tools have, 1 at a look.

## 2026-12-31: The look at the marks ends, since no decision here carries one (S2756)

- **Weighed**: F532.T01's look counts decisions on the wrong side of the mark. The marked ones left with the map project (d96f2db62b): none of the 203 here has
  the field, and the six whose summary names a map, an engine or a render are about the tooling.
- **Taken**: `about_maps_marked` keeps its words, and the trigger is taken out: two of its figures count what is no longer here.
- **Rejected**: the look moved to the map project: its count of marks would say only that nothing was added.
- **Reopens**: a decision about the maps written here.

## A hand-in asks the project alone for its claims' moved rows, and an answer that cannot be read is counted (2026-12-31, S3091, `marked_stay_behind`)

- **Weighed**: a further attempt after F532.T79, not enough because other: it gave the project's line to the common way and left the one for work that changes the writer of `refs.json`, which
  still called the tools' own `check claims-rekey`. F532.T66 took that command out of the tools the same day, and the test's stand-in tool answered any words, so nothing was red (S2912's hand-in was the first).
  **The cause**: the one F532.T24 names: the tools were written for one project, so they name its things as if they were always there.
- **Taken**: `claims-rekey` of the project's list is asked whatever the work changes. The tree's own build writes the touched `refs.json` alone, which are the tools' own.
- **Taken**: a claims answer that a hand-in or a snapshot batch could not read is a `claims-unread` line of the lane's log, where the batch said it on an output that went nowhere (F532.T27's figure).
  `make lane-events` counts one event's lines, in another project's log too, since the claims left with the map project.
- **Rejected**: the command put back into the tools: it would tie the checks to the claims again.
- **Rejected**: the runner's whole output kept in a file: the words would still have no command that counts them.
- **Reopens**: a `claims-unread` line, 1 at a look.
