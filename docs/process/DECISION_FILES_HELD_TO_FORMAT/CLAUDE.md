A process decision's files keep to one written format, held by a check and by a reader who did not write them

The format is `docs/process/process-format.md`, each standard named once there and marked `checked` or `judged`.

- `reviewed_by_another`: `check process-idents` refuses a breach of a `checked` standard in any new-layout decision. The `judged` ones
  are ruled on by the `process-format` agent, one fresh agent a decision, for each decision a change adds or alters, and never by
  the session or builder that wrote it. Instead of a refused text: mend it as the refusal or the finding says. Two breaches
  `make builder-checks` mends itself, in the files a change holds: a decision's rule written with the decision's name in that
  decision's own files, which it writes bare (a trigger's `target` keeps it, a command run as written), and parentheses in a `why.md`
  that hold task ids alone, which it cuts.
  `make rust-test` ends by naming what it will refuse of two more, a test that names no rule and a setting that cites no decision.
- `two_fix_rounds`: a decision's review is run and fixed at most twice, and its third run is the last, its findings settled by
  the format's stopping rule. Past it stands only a run the round arbiter rules.
- `later_run_reads_change`: the first run judges the files whole. A later one is given the last verdict and what changed since, and
  judges that change and the last verdict's broken items alone.
- `old_rules_kept`: a decision that replaces a `decision.md` keeps its rules. The format review rules each old rule KEPT, CHANGED or LOST;
  the last two are findings unless `history.md` records the ruling behind them.
- `new_citations_judged`: every claim citing the decision that owes a check goes to `process-drift`, those a change adds included.
- `old_decision_names_the_side`: where text and code differ, the code is at fault only if the old decision, or a ruling its history
  records, is quoted against it. Otherwise the text is mended.
- `tests_name_their_rule`: each test a change adds or edits, of the code citing a decision, names the rule it tests, that decision's or
  another's, on a comment line, `Asserts <IDENT>.<rule>.`, or is listed in that decision's `untested_by_design` with why. `make
  builder-checks` refuses any other. A test the change leaves as it stood, or moves, owes none, though its code gains a citation, nor
  does a test in a file that only states a decision's rule so. `check process-idents` refuses, on every run, a rule named in a test on
  any other line, and an entry of that list covering no test of code citing the decision. Instead of such an entry: take it out.
- `touched_lists_alone`: `refs.json`, a decision's generated list of what cites it, is written again by `make builder-checks`,
  the hand-in, the filings and the revert of an ejected hand-in, only for the decisions their change touches and those whose lists
  that moves in turn. `check process-idents` refuses a stale list. Instead of a hand edit: `make process-refs IDENT=<IDENT>`.
- `specs_left_out`: that list takes nothing from a file under `specs/`. A path there that the decision itself names stays.

No rule here has an escape.
