# The first group's mapped cases moved to Rust (535 T11, 2027-01-01)

All of it on 2027-01-01 on 22 cores at a load of 32 to 46, so no figure is a calm machine's.

## Old against new

Waited seconds of `make hooks-test SUITE=<suite>`, the version at ecd3cf03a6 and the new one by turns, three times each:

| suite | old | new | middle, old to new |
|---|---|---|---|
| context-cap-hooks | 3.4, 8.3, 2.9 | 2.4, 2.1, 1.9 | 3.4 to 2.1 |
| finished-run-hooks | 33.4, 32.0, 19.4 | 22.1, 21.7, 13.4 | 32.0 to 21.7 |
| escalation-hooks | 12.1, 38.3, 10.9 | 16.8, 18.5, 11.1 | 12.1 to 16.8 |
| make-only-hooks | 51, 31, 13 | 13, 29, 33 | 31 to 29 |

`escalation-hooks` is no faster that these runs can show: what it waits for is sections the map does not name (F535.T30) and its real hooks and git.
`make-only-hooks` ended red in all six, both versions, on one message of the base that names a deleted target (`make procedure-close`), mended on
`develop` since; its 167 cases are 38, and its seconds are read from the times its logs were written.

`karo-gate.13` and `karo-gate.8` were run green once after the change, 126 and 38 s, and not timed against the old; `karo-gate.20` is as 535 T10 left it.
What the nine suites take in processor seconds was not summed again: F535.T25 does, after F535.T18 and F535.T20.

## Faults put in on purpose, one for each moved group

Each row of `cases.tsv` marked `move`, 30 of them. The 26 of the guard suites that are held by a Rust test were planted in one build, each behind a variable,
and the guard's tests run once for each; every one went red, and the sources were put back. In the order of the rows:

| row | the fault | a test that went red |
|---|---|---|
| context-cap 3, 4, 5 | the cap's boundary never seen | `a_builder_past_the_cap_is_refused_but_for_its_handoff` |
| 6 the resume | a resumed builder is never past the cap | `a_resume_of_a_builder_past_the_cap_or_landed_is_refused` |
| 8, 9 the split | no builder is a code builder | `the_guard_holds_a_code_builder_alone` |
| 12 redirects | no write is misplaced | `a_redirect_lands_only_under_tmp_or_in_the_handoff` |
| 13 no edit | the look finds nothing | `a_builder_far_in_with_no_edit_is_told_once` |
| make-only 1 | no run is refused | `every_cargo_subcommand_is_refused_but_a_question` |
| 1 the landing lint | none: the lint was deleted (449 T247), so no code could fail it | - |
| 2 | no program of ours is refused | `a_replacements_binary_is_refused_and_its_wrapper_is_not` |
| 2b a guard file | no write is a guard's | `mentions_and_suites_pass_and_the_roster_is_held` |
| 2b scratch | no directory is scratch | `a_guard_files_name_written_in_scratch_is_no_guard_write` |
| 2b 451 T63 | the walk places no write | `a_git_log_windowed_by_f_strings_is_a_read_and_one_writing_its_output_is_not` |
| 5 a rewrite | no entry point is wrapped | `an_entry_point_a_target_wraps_is_rewritten` |
| S1591 | no own build is seen | `the_needless_build_is_refused_and_a_reason_passes_it` |
| finished-run 3 to 7 | no report | `a_finished_run_is_surfaced_once_with_its_age` |
| 7b | no background run | `a_background_run_of_any_target_is_said_once_when_it_has_ended` |
| 6b, 6d, 6f | a run told is told again | `an_unwatched_run_refuses_the_turn_once_per_root` |
| 6g | no command names a file | `a_command_line_names_only_files_through_its_variables` |
| 6e | a tree told by the letters its path opens with | `in_the_develop_branch_layout_a_run_is_its_own_tree_s_and_the_common_dir_the_checkout_s` |
| 9, 9b | a verify gate waited for like any run | `a_verify_gate_is_told_to_wait_with_make` |
| 10, 11 | every run is the harness's | `a_run_its_still_running_builder_started_lets_the_turn_close_until_the_builder_stops` |
| escalation 3 to 7b | no review holds | `a_review_arms_the_filter_disarms_and_the_refusal_comes_once` |
| 7 the seams | any path is taken | `the_seams_take_only_a_fixture_path` |
| 9 | no words ask | `a_question_is_held_by_no_stop_and_a_dispatch_since_the_gm_settles_it` |
| 11 | no question is kept | `a_kept_question_is_put_to_him_and_its_restatement_is_no_new_ask` |
| 14 | no deferral is owed | `a_deferred_one_off_is_held_until_it_is_owed` |
| unfiled work, work under way | no sentence says work goes on | `a_promise_of_work_with_nothing_running_is_held` |
| a stand-in model's | no lapse is left open | `one_read_asks_all_three_and_each_is_told_in_its_own_words` |

The three of the bash launchers, by the suite itself: the store's key fault turned `karo-gate.13`'s "a library moved: a new key" and three more red; the
manifest reader's turned `karo-gate.8` red; a kept program's folder read as `rust` turned `karo-gate.13`'s "a call of it owns its folder" red, which
holds `karo-gate.20`'s row.

The fault of row 1's escape record, planted first, turned no Rust test red: that the log gets the reason of a `CONTEXT_OK` is asked by the suite, which keeps the case.
Two faults in how the walk reads an f-string option left the test of 451 T63's row green: that reading is the walk's own, held by
`an_f_string_option_whose_value_calls_nothing_is_that_option`, and the test's comment says so now. The fault in the table turned it red.

`look.py <start>` prints the figures of this task's look.
