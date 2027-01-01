A check runs at the latest stage that can hold it, and earlier only where what slips past keeps breaking `develop`

The stages: the builder's own checks, the hand-in to `staging`, promotion of `staging` to `develop`, validation of `develop` for `main`.

- `earlier_only_if_develop_breaks`: a check moves to promotion or to the builders only where the faults it finds keep reaching `develop`
  and breaking it for others, not because validation is slow or finds them first. A proposal states how often the fault has broken
  `develop` and what the check costs each run; without that, mend validation instead. It weighs no test of the code a builder changed: the builder always runs those, whatever they
  cost. Those are the tests of its own work, the code it changed tried on what the task is about; completeness waits: coverage, lint and every other suite a shared file reaches,
  which is promotion's. Applied by judgment, no escape.
- `correctness_at_promotion`: promotion asks only whether the changed code is correct: the tests of each crate whose own inputs changed (a
  file its tests declare they read is one, so is code below it that its tests are of, `tests_of`; a comment is not) and the suites of the hooks whose own sources changed, the code of other hooks
  that a suite starts among them (`HOOK_SUITES_RUN_BY_CHANGE.own_hook_at_tier`). A suite of a
  guard changed in Rust is put off, or if it ran on tools older than the change run again, to the first promotion whose tools hold it;
  one whose suite file changed too is always put off, also where only `develop`'s tools lag `develop`. A red takes no
  change out: one builder mends it (`RED_BATCH_SEARCH.red_promotion_given_whole`). No escape. Beside it stands one more check, that no builder step was
  added unweighed (`BUILDER_STEP_WEIGHED.asked_at_promotion`).
- `callers_at_promotion`: promotion builds and tests as well each crate that names a public item the change altered or took away, in a crate
  it builds on, also where a file that crate's tests read moved too: a red there is mended as any red of a promotion (`RED_BATCH_SEARCH.red_promotion_given_whole`). In doubt before the hand-in: `make rust-test CRATE=<dir> ONLY=<module>`.
- `dependents_at_validation`: any other crate only built on a changed one is neither compiled nor tested before validation, which runs
  every crate but those `HELD_CODE_LEFT_UNCHECKED.held_code_left_out` leaves out.
- `make_lists_in_builder`: where the work changes a make file under `scripts/make/`, `make builder-checks` also refuses a target it adds
  with no row in `scripts/make/CLAUDE.md`, and a gate command a recipe newly runs that stands on neither list of those that ask for make
  and those that need not (`rust/gate/crates/core/make-forms.json`). So too, where it moves a program's `VERBS` or either list, a verb it
  adds to a program of the gate on neither such list (`OPERATIONS`, or `BARE` of `rust/gate/src/tests/operations.rs`) or on both, one it
  takes out and leaves listed, and one the launcher's `gate_program` does not hand to that program. It compiles nothing and reads only the
  moved lines; promotion holds every line. Instead: add the line the refusal names. No escape. A test of any other declared read is met at
  promotion.
- `merge_rules_in_builder`: where the work adds a file, `make builder-checks` also refuses one that has neither a rule by which two versions of
  it are merged (its kind, or a line of `.gitattributes`) nor a reason that none is needed, in `rust/gate/crates/core/merge-reasons.json`. It
  compiles nothing and reads only the added files' names; promotion holds every file. A project with no such list is asked nothing.
  Instead: add the line the refusal names. No escape.
- `lint_at_validation`: only validation lints, and the batch's one fix-up mends the red. A builder sent to repair a lint red lints, with
  `BUILDER_LINT=1`.
- `comments_compile_nothing`: where a builder's whole change is comments, documents or records, `make builder-checks` runs only
  the checks that compile nothing. So too in a light tree for a deletion its hand-in takes
  (`LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back`). A setting under `.settings/`, and anything that cannot be read, counts as code. A change
  misread as comments: `make rust-test CRATE=<dir>` runs the tests.
- `green_confirmed_at_hand_in`: a hand-in runs no test, compile or lint. It is refused, nothing done, unless `make builder-checks` stands
  green for exactly this tree, an open task's own file and a task filed since aside, and for the code of each crate the work changes. A batch's or a lane's repair is asked for its crates' green
  alone, a tree too old to keep greens for none. One that goes on after a stop is asked for the code edited since, a guard's suite too, and refused while the
  tree's last check is red over exactly what it holds. Instead: run the command the refusal names, hand in again. No escape.
- `untested_code_refused`: a changed file of a kind that the project's `.settings/project/build.toml` does not know, and code that stands in no
  package the tools test, is refused at the hand-in, and turns promotion's test run red; so is a whole test run that finds no package in a
  project with code. Never passed as nothing to test. Instead: name the file's ending or folder there, under `code` or `other`, or put the
  code in a package. No escape.
- `documents_moved_keep_green`: where only documents under `specs/` or `docs/` changed while `make builder-checks` ran, the crates keep
  their green, and it asks the checks that compile nothing again by itself, three more times at most. Code or a setting that
  changed leaves no green.

Coverage's place is `COVERAGE_FLOOR_FULL.landing_tier_only`; what a new builder step must answer is `BUILDER_STEP_WEIGHED`.
