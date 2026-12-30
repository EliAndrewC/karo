A change put out by mistake costs a revert, a repair and a builder with nothing to mend, while the real fault stays and reddens the next set.
What a check prints says where it is red, and the record says who edited the file; neither says who broke it.

- `develop_asked_first`: taking changes out cannot cure a red that stands without them, and a search that takes its base as green would lay
  such a red on the first change of the set.
  - Validation asks only what a run of the red's own crates or hook suites answers, however many they are. A lint, a coverage gap or a
    review's finding stays the change's; the question costs one short run, where asking those would cost a whole gate.
  - Promotion charges nobody by the answer: it tells whether the third run of a test can say anything (`asked_again_after_develop`).
- `prefix_before_asked`: an earlier change can alter a check's rule, or code a crate is built on, and the red then lands on whoever edited
  the file or the crate next. `main` is green there, so asking it says nothing. The run costs one crate's tests or the red checks, against
  an ejection, a repair and a second red batch.
  - The set's first change is not asked, since `main` stands just before it.
  - A later change can break a crate it never touches, through code the crate is built on. `main` and the state before the placed change are
    green then, just as they are for a red of the change's own. Only a run that ends with the change tells the two apart. The set's last
    change has none after it, and is not asked.
  - Validation asks a check's finding or a coverage gap by a whole gate, having no shorter run for one, and by one gate more where the finding
    is asked at the change too. It pays that here and not for `origin/main`, since the changes before are untested together while `main`
    passed its gate.
  - A refusal's row is asked by the first pass alone, or by `make quick` for a file's size, and only where the row names a file that stood before
    the change: nothing earlier can have brought a row on a file the change made.
- `asked_afresh`: a kept green is keyed by the files a test is built from and says nothing of the machine. A test that reads the machine can be
  red now while its green, hours old, stands. The search's own prefixes keep theirs: they rest on a `main` just asked afresh.
- `cured_red_passed_over`: the search asks whether the set's red is in the prefix, not whether the prefix is green. A change whose fault a
  later one mends would else end it, and could not be put out either. The rule stops at a build, a lint or a red whose output names no
  failing case, since such a red may hide the set's own behind it.
- `failing_line_names_change`: a message cites the rule it applies beside the line that breaks it, and whoever last edited the cited document
  is not at fault. Where a commit outside the batch wrote the file last, no change of the batch is blamed.
- `refused_changes_ejected_together`: taking a change out can bring to light a refusal it hid, and each one met by a fresh attempt costs that
  attempt's minutes. The review gate is left to the next attempt because it is the slowest of the first pass's gates, and asking it would
  lengthen every asking.
- `mended_red_starts_no_builder`: `staging` moves on while a set is checked. The re-run costs less than the builder that would find nothing.
  - Validation re-runs a red only where one step (lint, format, tests or coverage) run over the red's own crates, however many, answers all
    of it. A build, a hook suite's red or a review's finding goes on as it stands, because no such run answers it.
- `hand_eject_on_ruling_alone`: a batch can stop on a refusal that names no change while the cure is to take one out. The task must follow a word
  for ejecting in the ruling, in one clause. The runner makes the ejection, under its own locks.
  - Promotion has no such command: there the one builder of a red takes out what is wrong in itself.
