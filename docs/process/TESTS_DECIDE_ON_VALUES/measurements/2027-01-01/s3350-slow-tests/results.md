# The 79 slow tests that S3322 left, read with the load taken out (S3350, 2027-01-01)

**None of them is over 0.1 s any more.** The largest reading is 0.098 s, `work_that_runs_short_is_said_once...` of `lane_dispatch`, which nothing here changed; the next is 0.079 s. `tests.tsv` has each: its seconds as S3322 listed it at a load of 28, its reading now by `make test-times`
(`under` where the tool prints no time for it: it was far from the bar beside the crate's other tests, or was timed alone and is not
among the three slowest under the bar, which alone are printed), and its instructions in millions, run alone.

**Most were slow by the load alone.** Of the 56 rows first read with nothing changed in their crates, 4 were over: `purpose` 0.142 s, `saving` 0.117 s and a test of a filing's
questions 0.107 s, all of `task_add`, and the `spent` test of `rustc` 0.107 s. Of the crates read later, `lane_dispatch` had one over, at 0.159 s:
`a_pass_ranks_once...`, three passes of the runner and two tellings in one test. It is three tests now, of 0.038, 0.061 and under 0.010 s by `make rust-test`. The tool has a blind side: it times alone only what was slow beside the
crate's other tests, and a pattern that another test built hides there. So each row was counted alone too, which the load does not change.

| test | million instructions before | after | what was mended |
|---|---|---|---|
| `a_page_that_stands_is_never_written_over` | 1,472 | 2, and 565 in the command's own test | asked of `page::put`, not of whole reports |
| `a_builder_is_asked_once_and_an_answer_ends_it` | 948 | 393 | patterns of `plan/lint.rs` and `plan/bundle.rs` built only where they could match |
| `a_task_of_the_gm_s_words_says_what_it_is_for...` | 600 | 235 | the same of `task_add`, in `could.rs` |
| `a_step_is_filed_to_be_taken_out_once...` | 542 | 145 | `ran.rs` keeps a pattern once built |
| `a_look_keeps_the_figures_its_answer_rests_on` | 513 | 355 | `sums.rs` copies values for the median alone |
| `a_loop_on_main_passes_on_its_reason...` | 424 | 349 | ten forms of loop asked of the pattern |
| `a_plan_review_is_settled_too` | 417 | 260 and 198 | two tests, one for each way of telling |

`task_add` as a whole: 20 tests over 0.1 s before, 7 after, of 260 and 261. Five of the 7 run real programs; the other two are in `over.tsv`.

**Instructions are no bar.** 565 million took 55 ms, and 600 million 142 ms in a test that also starts programs: a count compares one test with itself.

**Wall time told nothing.** Ten runs of each alone at a load of 27 to 38 gave least times several times those of `make test-times`, and are not used.

**Not in the list, and left**: `over.tsv`, the tests over 0.1 s outside `e2e` modules that these crates hold beside the 79 (S3577).

Two tests, `a_carry_is_filed_and_one_no_program_filed_is_a_stop` and `a_task_with_code_keeps_its_kind...`, pass under `make` and fail where their test program is started
by hand, so the first has no count.

Scripts: `instructions.py` (the count), `rows.py` and `over.py` (the two tables from the saved output), `counts.py` (the trigger's count).
