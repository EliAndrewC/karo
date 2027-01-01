## An order that outlives the constitution (2026-12-19, 496 T08; written down by 496 T11)

- **Weighed**: whether any line should say which document wins once the constitution, which had placed itself first, was gone (row GV-01 of
  `specs/496-retire-spec-kit/inventory/d-defects-and-fidelity/opening-and-governance.md`).
- **Rejected**: dropping the rule with the file, as the row first had it: no other document was found that gave an order.
- **Taken**: `gm_words_first` and `owning_decision_next`, the session's ruling in the GM's place, for the reason in `why.md`'s
  `owning_decision_next`; his words are those of 2026-12-18 (`specs/496-retire-spec-kit/request.md`). The page it was written on adds
  `wrong_one_corrected`.
- **Reopens**: the GM's word.

## An ident of its own (2026-12-25, 528 T84)

- **Weighed**: which decision owns this order: `RULES_KEPT_WITHOUT_CONSTITUTION`, `GM_ATTRIBUTION_NAMES_HIS_WORDS`,
  `DECISION_RECORDED_WHERE_MADE`, `DEFECTS_FIXED_WHERE_FOUND`, or an ident of its own; and the name `PROCESS_DECISIONS_ARE_CANONICAL`, which
  a second reader of the survey gave the same rule.
- **Rejected**: `RULES_KEPT_WITHOUT_CONSTITUTION`: it says where a rule stands, and its own history left this order out as a different
  question (`docs/process/RULES_KEPT_WITHOUT_CONSTITUTION/history.md`, "An ident of its own").
- **Rejected**: `GM_ATTRIBUTION_NAMES_HIS_WORDS`: it asks that a rule called his names the record of his words, and does not
  say what those words outrank.
- **Rejected**: `DECISION_RECORDED_WHERE_MADE`: it says when a decision is written down, whatever another document says.
- **Rejected**: `DEFECTS_FIXED_WHERE_FOUND`: it is about when a fault is mended, and does not say which of two documents
  holds it.
- **Rejected**: the name `PROCESS_DECISIONS_ARE_CANONICAL`: the GM's words come before the decisions, so it would name
  the second step alone.
- **Taken**: this ident. No behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T07-32-00Z/` - the order is written on one page; the survey of 2026-12-24 lists 7 pairs of decisions
    that contradict each other and 11 that state one rule twice, all 18 still to be settled by 528 T92 and T93.
- **Reopens**: 528 T93 finding a pair of decisions that this order cannot settle.

## Twenty-two places where the rules disagreed or spoke of what is gone, from one read of all of them (2026-12-31, S3374, `wrong_one_corrected`)

- **Weighed**: a further attempt after 528 T92 and T93, which settled the 18 pairs of the survey of 2026-12-24, not enough because other: rules changed
  since then, and the change that made a text untrue mended its own rule and not the others that repeat it. **The cause**: one rule is said on several
  cards, and nothing shows the author of a change the cards that repeat it.
- **Taken**: each text brought to what the code does, read first, since the code is what a reader meets. The list is kept at
  `specs/open/standalone-tasks/measurements/S3374-rules-read-together.md`. No rule asks anything new.
- **Rejected**: a tool that compares two cards: whether two sentences contradict each other is a reading, and this one took one reader once.
- **Rejected**: striking `bare_closing_refused` of STATIC_RUNS_PER_TASK with its target: its guard still enforces it, until S3375.
- **Reopens**: another read of all the rules finding as many again.

## The messages, lists and comments that still named the removed `make closing-checks` were brought to what make has (2027-01-01, S3544, `wrong_one_corrected`)

- **Weighed**: a further attempt after S3375, not enough because left by plan (a step of a job cut into steps): S3375 took the name out of the
  static-runs guard and filed the rest as S3544. **The cause**: a removed command's name is repeated in places the removing change does not touch, and
  nothing looks for it: left standing here, S3548 mends it.
- **Taken**: the name struck from the builder brief's CHECKS line, the audit register's `CHAIN` (a target make does not define is dropped there,
  so nothing is judged otherwise), `docs/process/MECHANISM_ARRIVES_WITH_AUDIT/why.md`, the comments and four pages of `docs/process/audits/`; the rows of
  `tests/hooks/expected-suites.tsv` estimated again by `make expected-suites SUITE=static-runs-hooks`.
- **Rejected**: editing the rows of `expected-suites.tsv` by hand: its header lets only a count be raised by hand.
- **Rejected**: taking it out of the cases that assert the command is judged no longer (`tests/hooks/test-static-runs-hooks.sh`,
  `static_runs_hooks/tests/closing.rs`): they need the name to say what they assert.
- **Reopens**: a message, brief or list found naming `make closing-checks` as a command to run.

## A change that removes a make target is refused while anything still names it (2027-01-01, S3548, `wrong_one_corrected`)

- **Weighed**: a further attempt after 449 T213, T218, T225 and S3374, S3375, not enough because nothing enforced the rule: each stale name was met by
  whoever ran the command. **The cause**: removing a target shows its author none of the places that name it.
- **Taken**: a second ask of `check make-lists` (`removed_targets.rs`), which `make builder-checks` already runs when a make file changes, so no
  new step of every builder. A name of one word is read after `make` alone; a longer one also quoted whole or beside a target in a list.
- **Rejected**: a step of its own in `builder-checks`: a second start of the gate and a second diff for the same trigger.
- **Rejected**: every bare occurrence of the name: it takes script and module names for the command.
- **Measurements**: `measurements/2027-01-01/S3548-replay/results.md`.
- **Reopens**: a stale name of a removed target met after its removal was handed in; or more than 5 lines marked `removed-name-ok`.
