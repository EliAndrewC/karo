A red puts out the changes that caused it and no others, and nothing where the cause is elsewhere or already mended

Validation checks a batch before `main` moves to it, may search a red one by running prefixes of it, and puts changes out. Promotion checks a
snapshot of `staging` before `develop` does: it charges no change and puts none out (`RED_BATCH_SEARCH.red_promotion_given_whole`), and the
rules that name it here say only what counts as a red there.

- `develop_asked_first`: before a change is put out, validation asks `origin/main` for a crate's or a hook suite's red. One it has is no
  change's. In promotion a test that failed twice is said in the lane's log at once, and `develop` is asked it by name while the batch's run
  goes on, in a tree of its own.
- `prefix_before_asked`: validation runs a red the record places on a change, a refusal's row included, just before that change too. Red
  there, the change is spared it, and the search finds which earlier change brought it.
  - It then runs it at that change too. Not red there, the change is spared it as well, and the later changes are searched.
- `asked_afresh`: a run that asks whether a red is there without the changes charged stands on no kept green.
- `cured_red_passed_over`: a prefix red only in tests, or in checks, that the whole set is not red in is no hit, and the search goes on.
- `failed_test_run_again_alone`: in promotion a test that fails, in any project's language, is run once more at once, by name and alone, in the program
  already built. Where every failed test of a program passes, the program counts as passed, its crate keeps no green, and each test is filed as a
  task or noted in its open one, put first if it was reported within 7 days (a GUESS). One that fails again is a red like any other.
  - The task names the commit each failed run was at and the changes that run held. Where a change the run did not hold has closed the
    test's own task since, and not withdrawn it, none is filed, and the lane's row says so.
- `asked_again_after_develop`: a test that failed twice and that `develop` holds and passes is run once more on the batch, alone, after its
  run. It passes: it is no red, it is reported as a test that failed and passed, and the batch is promoted unless something else holds it. A
  test `develop` does not hold is not run again so.
- `unrun_check_is_no_red`: a check of promotion's, or of `make develop-fix`, that another live run's lock refuses judged nothing: once that run has ended it is asked
  again. Promotion's runner first ends what a killed runner's check left running, before it moves the tree. A refusal naming no live run
  three times in a row (a GUESS) is the check's own red.
- `failing_line_names_change`: a refusal naming a failing line blames the change that last wrote that file, never one holding a document it
  cites.
- `refused_changes_ejected_together`: every change that validation's refusals name is put out in the one attempt, and what is left is asked
  the same checks again, but for the review gate, until they name none.
- `mended_red_starts_no_builder`: before a red of validation's costs a builder, its tests are run on `staging`'s tip, where such a run can
  answer it; where they pass, the repair is closed or never filed.
- `no_test_red_filed`: a promotion check that judges a rule and runs no test says by itself which findings hold `develop`; each other is a line of
  its green run, filed as one task, and `develop` moves. Today: the steps of a builder (`BUILDER_STEP_WEIGHED.asked_at_promotion`) and the tests on
  the real git. A failing test, a crate that does not build and wrong work on `develop` hold as ever.
- `limits_read_from_tree`: a list or number of its own file that a promotion check judges by is read from the tree it judges, never compiled
  in: `develop`'s build judges, so a mended list inside it would not count until it was on `develop`.
- `hand_eject_on_ruling_alone`: `make lane-eject` puts one change out of an open batch of validation's, never of a promotion,
  and only where a round arbiter's ruling names the batch and asks that task ejected.

The lane applies the rules itself, and none has an escape. A charge thought wrong goes to the round arbiter, `make arbiter-ask`.

Work built on an ejected change is `DEPENDENT_WAITS_FOR_REPAIR`'s; a refusal naming no change, `FOREIGN_RED_EJECTS_NOTHING`'s; a red
naming no unit, `RED_BATCH_SEARCH.unnamed_red_not_split`'s.
