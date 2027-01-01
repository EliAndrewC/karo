## Two tasks' entries on one decision are both kept (2026-12-27, S2210)

- **Weighed**: a further attempt after 451 T300 and 495 T29, not enough because the first's added blocks open no `## ` section and the second's
  merge by entry took one list of the two in an `ident.json`. S1587's stop on passages both changed is kept. What refused 178 of 479 hand-ins from 2026-12-26 17:07Z to 12-27 03:00Z, read from the builders' transcripts. A conflict was the
  commonest, 76 of them; next a process rule not judged yet, 40, and questions not answered, 14. Most conflicts outside Rust sources were one
  thing: two tasks each wrote an entry at the end of a decision's `history.md` and a look into the `triggers` of its `ident.json`.
- **Taken**: `conflict_ruled_or_stopped` keeps both entries, and merges the triggers by whole entry as it did the untested tests. Replayed on the
  81 such conflicts from 2026-12-26 17:07Z to 12-28 01:47Z it settles 78, no entry lost, and 39 of the 99 stopped hand-ins would not have stopped,
  29 of the 76 above.
- **Rejected**: the same for any Markdown file: where a section belongs in a guide is a choice, while a history's entries stand each alone. A look both
  sides changed differently still stops, and so does a passage of a Rust source (S1587).
- **Reopens**: a merged history or trigger list lacks an entry one side wrote.

## A withdrawn task's staged move is filed (2026-12-27, S1879)

- **Weighed**: a further attempt after 464 T95, 477 T328, not enough because the rule was too loose: each passed the files of one command, and
  464 T95's `Reopens`, another command that stages for the filing, came true. `make task-withdraw` stages a task's
  move from its open file to its closed one and commits nothing, and `make file-staged` refused that move as unfinished work. On 2026-12-26
  the withdrawal of S1870a took two stopped tries and two commits (e05e404011, d73fab4a76). `make task-move`, which stages too, is S2270's.
- **Taken**: `filing_spares_tick` passes the move where HEAD holds the open file, the index does not, and the closed file there says `withdrawn`.
- **Rejected**: the withdrawal leaving its move unstaged: the closed file, untracked, would then be left out of the filing. Every staged path
  of a task passed: a deletion with no closed file beside it would be filed as a withdrawal.
- **Reopens**: a filing takes a staged task file nobody withdrew, or refuses a withdrawal's move.

## One setting given one value twice takes the later entry (2026-12-28, S1976)

- **Weighed**: `make tiers small-change-lines=100` ran twice on 2026-12-26, at 15:27:09Z (fddb30206e, on `staging`) and 15:28:24Z
  (7c445c4725, on the coordinator's tree, whose record lacked the first). The two differ in the reason and the time, and the second
  stopped the filing of that tree's later commit, 6631c42208, until a merge by hand.
- **Taken**: `keyed_files_by_key` covers the two settings files that commands write, `.settings/switches.toml` and `step-back.toml`. Two
  entries that differ in `why`, `who` or `utc` alone are one decision, and the later is taken. Two different values still stop, and two
  settings added side by side are both kept.
- **Rejected**: `make tiers` reading `staging`'s value first: the reason given second would be lost, the switches with commands of their own
  would need the same, and two trees that set a value before either files would still stop.
- **Reopens**: a filing stops on a settings file whose two sides hold one value, or a merge leaves a setting at a value nobody gave last.

## An end that does not verify says the way on (2026-12-28, S1982)

- **Weighed**: a first attempt, beside S78's for the filing. `carry_verified` named what failed and no step, in `make carry` and in its form
  that commits nothing. To send its reader to run the carry again, to take the pick back, or to say first when nothing is missing.
- **Taken**: `carry_verified` says where to look, when nothing is owed, and otherwise the mend and the command that verifies it.
- **Rejected**: the carry run again alone: with nothing mended it ends the same way. And the mend asked with no look first: this check has refused
  three right resolutions at hand-ins (477 T90, 477 T537, 494 T56), where a change written in would have stood twice.
- **Rejected**: the pick taken back: it is a commit, and `HISTORY_NEVER_REWRITTEN` holds.
- **Rejected**: `MOVED=` and its fellows for `make carry` too: no such end stands in the lane's logs or the builders' reports to 2026-12-28.
- **Reopens**: a reader follows the printed way and the carry still does not verify with a change truly missing.

## An index left behind is put right (2026-12-28, S2024)

- **Weighed**: twice on 2026-12-26 a note's earlier version stood staged with nobody having staged it, S2000's and S1996's, and the filing
  after it was refused. A first attempt at this trouble. The cause is in git: `feature.manyFiles`, which the pool sets, skips the hash at the index's end, and by
  that hash alone a `git status` sees that the index changed since it read it. One that ran across a filing's commit wrote its old copy
  back. Reproduced on git 2.53.0 with a status held by a slow filter: an earlier version staged with the hash skipped, none with it written.
  That a status did it on 2026-12-26 is inferred: nothing logs one.
- **Taken**: `index.skipHash` is set to false beside it (`rust/gate/crates/task_tree/src/builder_tree/large.rs`), which takes the cause away;
  and `filing_spares_tick` puts such an entry right, for one left before the setting or by another program.
- **Rejected**: every `git status` run with `--no-optional-locks`: sessions and git's own tools run it too. The filing's repair alone: a
  commit made by hand meanwhile would still take the old version in.
- **Reopens**: a filing says it put an index entry back more than once a week (a GUESS), or puts back one somebody had staged.

## Entries, findings, rows and notes that stand alone are kept from both sides (2026-12-28, S1280)

- **Weighed**: a further attempt after 451 T300, 464 T118, 477 T501, 493 T24, S124, S1976, 495 T29, S2210, 461 T73, 477 T65, 477 T90 and S1982, not enough because other:
  each mended the kind it had met. S2210 kept two entries added at the end of a
  history, and stopped where `staging` had rolled that history over meanwhile, which git reads as one passage both changed. 493 T24 passed over
  the list of builders' steps as a person's decisions. **The cause**: such a conflict is one of place, and the rules asked git's lines.
- **Taken**: `conflict_ruled_or_stopped` merges a history by entry over its file and parts, and keeps findings of an audit page, rows that list code,
  folded-in notes beside a filled plan section, and names in a Makefile's list. `keyed_files_by_key` takes in the builders' steps, by field within a row.
  `carry_verified` holds an entry wherever it stands, and a resumed hand-in writes each `refs.json` anew.
- **Rejected**: sections of any Markdown file, as S2210 has it. Code: `mod` lines and test cases too. A verdict on one step that both sides gave differently.
- **Rejected**: a rule for `plan-review.json`, asked by the filing: S1518 took that file out of git.
- **Reopens**: a merged history, audit page or step's row lacks what one side wrote, or holds it twice.
- **Measurements**: `measurements/2026-12-28/s1280-stopped-carries/`: of 316 carries that stopped from 2026-12-26 to 12-28, 47 pass by the rules as they
  stood and 72 by these; of the 104 of 2026-12-28, 1 and 22. The 13 histories merged lost no entry and doubled none.

## The list of git tests and the settings' names are merged by key (2026-12-28, S2674)

- **Weighed**: a further attempt after 493 T24, S2210 and S1280, not enough because other: S2210 mended the kinds it had met, 493 T24's test of files with no rule passed over all of `rust/` as written
  by hand, and S1280 saw the list of git tests too late. **The cause**: that one passage, behind which a list that many tasks change is asked for no rule.
- **Taken**: `keyed_files_by_key` takes in `git_starts_standing.txt`, by crate and module, a comment going with the row below it, and
  `knobs/built_in.json`, by name. The test now names each file of `rust/` with no rule, manifests and `fixtures/` aside, so a new one is asked for.
- **Rejected**: the lower of two numbers for one module: a number is a count of tests, and the two sides' tests together may be neither.
  A rule for `make-forms.json` and `tool-registry.json`: records inside a list or an object, and neither has stopped a carry.
- **Reopens**: a hand-in stops on one of the two files where each side changed rows of its own, or on a file of `rust/` the test names as by hand
  whose records stand alone.
- **Measurements**: the three stops on record, replayed: S1776 (settings' names) and S2314 merge; S2415 stops still, rightly, since one side
  raised a module's number and the other took its row out.

## Every list of an `ident.json` is merged by entry, and a look by figure (2026-12-28, S2527)

- **Weighed**: a further attempt after S2210 and S1280, not enough because other: S2210's looks read 41 and 13 stops a day, nearly all from before
  S1280 landed at 20:42Z on 2026-12-28; of the 19 stops after it to 02:36Z none is of a history or an `ident.json`. Two forms were left.
  A line of `enforcement` added beside one the other side reworded (S2292), and one look whose two sides reworded different figures (S2532).
  **The cause**: S1280's, a conflict of place asked of git's lines. S2210 took two lists of the file and left the others to them.
- **Taken**: `conflict_ruled_or_stopped` merges every list of the file by entry, and a look both sides changed by its fields and figures. An entry
  with no name (an event, a value, a line of `enforcement`) that both sides took out, each writing another, stops: they may be two rewordings of one,
  and by whole entry alone both stayed, in the events S2210 had merged.
- **Rejected**: a value told by its name: five decisions hold one name twice, for two files. One figure both changed: a choice (T15's stop of 2026-12-26).
- **Rejected**: one entry rolled over by both sides into parts of two numbers (S1805): a merge would have to rewrite a part that is in no
  conflict, for 1 stop in 332.
- **Reopens**: a merged `ident.json` lacks an entry or a figure one side wrote, or holds two wordings of one entry.
- **Measurements**: `measurements/2026-12-28/s2527-ident-lists/`: 62 of the 63 `ident.json` conflicts of 332 stopped carries merge, none lost or doubled.

## The waits of a task's file are merged as a set (2026-12-28, S2764)

- **Weighed**: a further attempt after S1280, S2210 and S2527, not enough because other: each mended the files it had met, and S1280 took
  a task's file for its folded-in notes alone. Four hand-ins stopped on a `waits-on:` line to which two sides had each added other ids. **The cause**: S1280's, a
  conflict of place asked of git's lines, here one line that holds a whole list.
- **Taken**: `conflict_ruled_or_stopped` merges `waits-on:` and `touches:` by entry, and lays the result on all three sides before the text merge.
- **Rejected**: `type:` and `questions:`, lists as well: a type is chosen as a whole and the questions follow from it. `make carry` still leaves such a file to a person.
- **Reopens**: a task's merged list lacks an id one side added, or holds one a side took out.
- **Measurements**: `measurements/2026-12-28/s2764-waits-lists/`: the four on record merge, no id lost or doubled.

## The agents' models merged by agent (2026-12-29, S2875, `keyed_files_by_key`)

- **Weighed**: a further attempt after 493 T24 and S1976, not enough because other: each listed the files of its day, and
  `.settings/agent-models.json` came on 2026-12-28 (S2635). It holds a row a line, and git stops on two changed side by side.
- **Taken**: `keyed_files_by_key` takes in the table, by agent. One agent set differently by both sides still stops.
- **Rejected**: a merge by field within a row: a model, its effort and its reason are one decision.
- **Reopens**: a set or a hand-in stopped on the table where each side changed other agents.

## Two tasks' new make targets in one row are both kept (2027-01-01, S3413, `conflict_ruled_or_stopped`)

- **Weighed**: a further attempt after S2210, not enough because a case was left: a passage both sides changed still stops, and a row of
  `scripts/make/CLAUDE.md` holds the targets of a whole make file. **The cause**: two tasks that each add a target write one line; it stopped 14
  hand-ins from 2026-12-27 on.
- **Taken**: `conflict_ruled_or_stopped` merges the targets' cell as a set, and takes another cell from the side that changed it. Of the 14
  stops, 11 are settled so; the other 3 could not be made again.
- **Rejected**: a line for each target: the table is read whole by whoever looks for a target.
- **Rejected**: only targets in their order: the row that stopped ten of the 14 was out of it, and no check keeps it (found by the plan review).
- **Rejected**: the same for any table: a cell of prose in lowercase words would be merged by guess.
- **Measurements**: `../POOL_TREES_KEPT_BUSY/measurements/2027-01-01/s3413-changed-so-far/results.md`.
- **Reopens**: a merged row lacks a target one side added, or holds one a side took out.

## What a Rust source declares is kept from both sides (2027-01-01, S3561, `conflict_ruled_or_stopped`)

- **Weighed**: a further attempt after S1280, S3413, S2527 and S2764, not enough because a case was left: S1280 rejected `mod` lines and test cases
  and gave no reason, and 29 of the 169 hand-ins stopped on a Rust source since 2026-12-27 met such a file. **The cause**: S1280's, a conflict of
  place asked of git's lines; the order of imports, modules and whole items says nothing.
- **Taken**: `conflict_ruled_or_stopped` merges imports and `mod` lines as a set, and keeps whole items both sides added at one place where no
  name is on both. A passage that holds a declaration right under an attribute or a comment stops: one alone does not show its `#[cfg(test)]`, which would
  go to another module (found by the plan review). A merge that leaves a use with no import stops and names it. Of 319 stopped hand-ins 13 more pass; of S3413's 86 pairs
  foretold by nothing, 3 whole and 5 in part. The rest need a person.
- **Rejected**: lines next to each other, each changed by one side, in 52 tasks: S1587 stops them, as two such edits can say two things.
- **Rejected**: match arms, struct fields and statements: their order can matter.
- **Rejected**: make files: their 9 stops are recipes and help text that both sides rewrote.
- **Measurements**: `measurements/2027-01-01/s3561-declared/results.md`.
- **Reopens**: a merged source lacks a name one side declared, holds one twice, or does not compile for it.

## A task's file is merged by who writes which part of it (2027-01-01, S2579, `task_file_by_id`)

- **Weighed**: a further attempt after S1548, not enough because a case was left: it chose the right file, and the conflict there stayed. Its look read 9
  stops against 5; 24 by 2027-01-01, none in the wrong file. S1280 and S2764 took the folded-in notes and the `waits-on:` line, 12 of them. **The cause**: a
  filing writes into a task's file while its builder fills the plan section there, and git asks for an unchanged line between the two, where only a blank one stands.
- **Taken**: `task_file_by_id` keeps both sides' header fields, what stands above the plan section and the section, and a whole paragraph one side only added.
  7 of the 12 left are settled. An added paragraph is left out only where the other side put in the same one; a passage partly put in by both stops.
- **Rejected**: a copy told by the merged text alone: a line that stood there before counted as one, and the new one was lost (found by the plan review).
- **Rejected**: an added paragraph kept in any prose: S1587 stops those, and elsewhere nobody files into a page that another is writing.
- **Rejected**: no filing into a file whose task is being built: the GM's words on it have to reach the builder.
- **Rejected**: two shapes, one stop each, where nobody had to choose: S3591. The other 3 are a choice.
- **Measurements**: `measurements/2027-01-01/s2579-task-files/results.md`.
- **Reopens**: a merged task's file lacks a line one side wrote, or says one thing twice.

## The look at merged task files follows a late note into the task split off for it (2027-01-01, S3689, `task_file_by_id`)

- **Weighed**: a further attempt after S2579, not enough because of a plain bug in its look script: at S3647's hand-in it called a folded-in note lost. **The cause**:
  the script read the one file the task landed in, while the tick takes a note folded in late out into `S<n>a`.
- **Taken**: `stops.py` counts such a note as present where a task file the same landing added holds its whole words and names the host it was folded into.
  Since 2026-12-25 the figure reads 6 in place of 11: the 5 taken off are all the split notes there were (S1870, S1991, S1992, S2014, S3647).
- **Rejected**: any line of an added task file: each new file carries the same form's lines, and one of them would stand in for a line that was lost.
- **Rejected**: the merged commit read in place of what landed: a line lost between the two would go unseen.
- **Measurements**: `measurements/2027-01-01/s2579-task-files/results.md`.
- **Reopens**: the look calls a line lost that stands in the landing, or passes over one that does not.
