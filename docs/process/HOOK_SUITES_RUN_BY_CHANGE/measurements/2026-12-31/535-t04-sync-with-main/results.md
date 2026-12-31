# The sync-with-main suite, timed line by line and cut (535 T04, 2026-12-31)

All of it on 2026-12-31, on 22 cores that other work kept busy; no figure is a calm machine's. "Old" is the suite as `staging` held it at
1741c784f30, the launcher's repair r804 in it; "new" is this task's, on the same scripts.

## Where the time went

`make suite-lines SUITE=sync-with-main`, one case after another: 196.1 s, all green, load 58 at its start and 26 at its end.

| program | runs | seconds |
|---|---|---|
| a sync-in | 36 | 69 |
| a push | 20 | 64 |
| a stop (`done`) | 11 | 27 |
| all else: git, tar and cp of the fixture, waits | - | 36 |

Dearest cases: `case_11d` 26 s, `case_34` 16, `case_25` 14, `case_17` 14, `case_21` 12, `case_22` 11.

Inside one push of the plain fixture (6.45 s, load about 58, `bash -x` with the time on each line): `review-gate.sh` 2.4, `push-checks` 1.0, the
locked pull and push 0.5, `plan-gate.sh` 0.4, four more launches of the gate 1.0. That is the next cause: F535.T18.

Before all this, the search in `scripts/hooks/lib/engines.sh` cost 0.45 to 0.63 s of processor a launch, and 0.04 to 0.05 once mended. r804 found
and mended it first, so its gain is not this task's.

## Counted, which no load moves

The calls of the script written in the case files (`grep`, comments left out):

| | old | new |
|---|---|---|
| push | 49 | 21 |
| sync-in | 52 | 32 |
| stop | 13 | 12 |
| `mirror`, `follow`, `render-sync` | 18 | 18 |
| cases | 55 | 35 |
| checks that report | 309 | 242 |

One of the 21 pushes, the second of `case_11d`, was put back on 2026-12-31 after the timings on this page: each of those is of a suite with 20 pushes and 241 checks.

## Timed by turns

The whole suite in its 8 parts, old then new, all green.

| pair | old, wall s | new, wall s | old, processor s | new, processor s | load at each start |
|---|---|---|---|---|---|
| 1 | 42.4 | 40.5 | 229 | 137 | 26, 23 |
| 2 | 41.3 | 25.6 | 240 | 146 | 21, 20 |
| 3 | 76.9 | 60.7 | 293 | 316 | 20, 33 |
| 4 | 130.0 | 46.6 | 527 | 194 | 31, 40 |

Pair 3 is not to be used: this task's own fault runs ran beside its new half. One check of `case_27b` was tightened between pairs 2 and 3; nothing else in the suite
moved. Three pairs are too few for a figure of the gain in wall time. In each of the three the new suite took less, and its processor time was 60 % and 61 % of the old one's in the two at a like load (37 % in
pair 4, where the load moved). A fifth old run (153.5 s) has no new one beside it: the ten minutes allowed for trials were up.

**The bar.** The least wall time seen is 25.6 s, at load 20, so the suite is past 20 s here and no calm run was had. Its line in `tests/hooks/slow-suites.txt` stands at 25.6.

## What it should take

A guess, for the calm machine: a push or a sync-in needs a fetch, a merge and a push of a small repository, some 15 git calls of 5 ms, and one or two answers of the gate at 0.03 s, so about
0.15 s; 68 such calls come to 10 s of processor, with the fixture's 35 copies at 0.05 s about 12 s. The new suite took 137 and 146 s, some 12 times that. F535.T18 takes up the launches; what else
makes up the rest was not measured.

## Faults put in on purpose

Each put in alone, or with others that cannot reach the same test, and taken out again.

| fault | what went red |
|---|---|
| the seams heard where there is a Makefile | `case_27` |
| an unknown route taken as the free one | `case_27` |
| the gated conditions' refusal passed over | `case_27b` |
| the budget's refusal passed over | `case_22` |
| a closing status line not heard, in the push | `case_11d` |
| the hold not asked of a feature the push touches | `case_11` |
| the main checkout's origin written over | `case_01` |
| the stamp written under a `.git` that is a file | `case_05` |
| a sibling's roll cache copied; a tree's own written into | `case_01`; `case_27b`, once its check was tightened (it passed an empty file at first) |
| a row for the GM holds a landing | `this_trees_started_task_holds_and_another_trees_only_by_the_edits_the_push_carries` |
| another feature's ticks exempt a hold | `a_landings_ticks_exempt_no_other_features_started_task_of_the_same_id` |
| the push's row asks `open-features` something else | `the_push_runs_the_make_page_check_and_the_money_check` |
| a removed task's block kept by a merge | `a_removed_or_ticked_task_wins_over_an_edit_of_its_open_box_on_either_side` |
| a closing status read as open, and an open one as closed, in the first pass | `another_feature_in_progress_that_the_delta_touches_is_refused_unless_its_status_closes_it`, `the_feature_pointer_naming_a_feature_in_progress_is_refused` |
| the push asks every open feature, not those its delta touches | `case_11d`, its second push |
| a feature's directory named once for each file | `the_directories_a_push_asks_after_are_named_once_each` |
| take-tip's scratch worktree left | `done_files_in_conflict_are_merged_in_a_scratch_tree_of_their_features` |
| the stopped side's ticks dropped by the done files' merge | `a_merge_stopped_on_the_unarchived_done_files_is_finished_and_committed` |
| a pass still owed once its row is written | `the_owed_passes_are_reported_refused_and_kept` |
| an unknown tag passed over | `the_check_names_the_missing_tags_and_the_features_outside_their_placeholder`, once a feature with a known and an unknown tag was added to it |

The last one passed its fault at first: its one unknown tag stood alone, and a feature with no known tag is refused anyway. The case it took over (`case_24`) had the same gap.

`cases.tsv` is the map: 38 rows, a row for each thing a case taken out proved. `look.py <start>` prints the figures of this task's look.
