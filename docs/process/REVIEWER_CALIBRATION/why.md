An adversarial review agent can fail either way: it can pass work that later proves wrong, or find fault with everything it is
shown, so that its findings are applied or waived as noise. Neither is seen from one review. So each reviewer's leaning is a
figure, read from the records the reviews already leave - the review ledger, the round arbiter's rulings and the task lines'
regression marks - by the same measures and the same lines for every reviewer, so that it can be tuned on evidence. Every line
is a GUESS: no measurement has set one, and `ident.json` holds each with its `measurement` null.

- **`one_ident`: one measure for every reviewer.** Whether a reviewer is too harsh or too lenient is to be a figure measured
  the same way for every reviewer, so this ident records every reviewer's and the command reads every reviewer the ledger's
  `check` column or a round ruling names. It stops at the reviewers those records name, since it reads nothing else: an agent
  whose runs write no ledger row is not read. The seeded-flaw test, which gives a self-assessment's assessor a
  known flaw, is not read either: the GM asked for that test to be built before
  there was a use for it (`F479/request.md`, amendment 3, 2026-12-07), and reading its outcomes here would be a
  use he had not asked for (`history.md`'s first entry).
- **`too_harsh`: findings that change nothing, or that the arbiter overturns.** A wording-only fix is a ledger row of class
  `paperwork` (the ledger's class for a wording or record finding, against `geometric` and `judgment`) whose `acted on` says it
  was fixed, by its words (`fix`, `fixed`, `rewritten`, `reworded`, `amended`, `applied`, `relabeled`, `corrected`, `redrawn`).
  The ledger is read for it because one row holds a finding together with what was done about it, so the fix is counted to the
  reviewer that raised it. An overturn is read from the round ruling's `reviewer` field alone, `upheld` or `overturned`, which the
  round arbiter's ruling form asks of a capped round's `accept` (ROUND_ARBITER_RULES_AT_TRIPWIRE's): an `accept` closes the unit
  whether its reviewer was right or not, so the ruling alone tells neither. A ruling's reviewer is its `unit`'s word before `|`,
  else its `trigger`'s after `round:`. `HARSH_WORDING` and `HARSH_OVERTURNED`, each 0.25, are GUESSes no measurement sized. Past
  either the reviewer's reading is `too harsh` (`too harsh and too lenient` where `too_lenient` holds too), and nothing more
  happens (`acts_on_nothing`).
- **`too_lenient`: a high pass rate while what it passed regresses.** A run is one (date, check, subject, wall) of the ledger, and
  it passes when every row of it is class `nothing`, since the verdict cell's words differ by check (PASS, CLEAR, FAITHFUL, clean)
  while the class column is every row's. One row is read past its class: a row filled in from the reviewer's own reply whose
  verdict is a clean one, as a CLEAR plan review's is, counts as `nothing` whatever class it holds, since old rows of that kind
  say `judgment`. A row written by hand keeps its class. A regression passed is a task line's `[regresses: <ref>]` mark naming a
  change that a passing run's subject names: a task by its `<feature> T<n>` words, a commit by a word of 7 or more hex digits
  (git's default short sha; a GUESS against false matches) that is a prefix of its sha or has it as one. The side needs both, a
  high pass rate while problems surface later in what it passed. `LENIENT_PASS`, 0.9, and `LENIENT_REGRESSIONS`, 1, are GUESSes.
  The marks of every task are read, a feature's or a standalone one, open, closed or archived, by the reader that every
  other count of the task lines uses. A mark is a tag at the head of the line, where `make task-add REGRESSES=` writes it, so one
  that a title only quotes is none. No run of the command has tied a mark to a reviewer, so the side has never been able to read
  a reviewer lenient.
- **`min_runs`: a share is read only over enough runs.** `MIN_RUNS`, 20, is a GUESS no source sizes; under it a reviewer's
  figures are printed and its reading is `too few runs (under 20)`.
- **`unread_said`: a gap is printed, never filled.** A figure the records cannot give, guessed, would move a reading; so what
  the records cannot give is
  printed under "What the records cannot give", each with its count: the ledger's rows above its measured table (they carry no
  class); a capped round's accept whose ruling says neither `upheld` nor `overturned` (every one before the field), counted in
  no overturn share; the arbiter's `ask` rulings, which name no reviewer in a field; a `paperwork` finding whose `acted on`
  reads `applied or filed as ...`, counted apart as `cannot tell`; a mark tied to no passing run, or whose tag cannot be read,
  listed by name; and the seeded-flaw test's record, not read.
- **`remeasured`: read again as the work moves.** 100 landed tasks a measurement is a GUESS. The count starts at the last
  `measurements.jsonl` line's base commit, exact to the landing. `make process-owed` counts a landing by its box ticked on
  `develop`, whatever the tick commit's subject: a box is ticked in several ways, each with a subject of its own.
- **`acts_on_nothing`: a reading is reported, not acted on.** While every line is a GUESS, a reviewer sharpened or softened on
  a reading would be tuned on a guess; acting on nothing keeps a wrong line's cost to a misreading, not a mistuned reviewer.
  Instead of tuning a reviewer read too harsh or too lenient, read its findings by hand, and move a line only on a measurement.
- **`step_judged_by_numbers`: what numbers can settle is not asked.** A trial of 2026-12-31 put a step of the plan review before 20 known faults, found no gain,
  and put it to the GM all the same, since it "changes the reviewer's job". The GM, 2027-01-01 about 1:40 AM ET: "W.r.t. the plan reviews step, do not
  we have existing threshold numbers which should be able to settle this? Do we need to update the instructions for this kind of thing to
  refer to those numbers as the determinant?" So a builders' step and a reviewer's go by the same sum (`BUILDER_STEP_WEIGHED.worth_weighed`).
  The lines are sealed before the runs, since a line chosen with the marks in view can be set to either side of them. The gain asked for, and whether the cases
  named could show it at all, are settled then too, else OUT could be certain before the first run. That leaves a
  small trial's chance standing: a step worth just that gain is often not shown on so few cases and falls OUT, and the command says so, a new trial on more cases being open to it. That price is taken, since each step of a
  reviewer is paid at every review. The gain is read case by case, since both
  pages judge the same ones. Minutes are set against minutes alone: no rate between tokens and time is set (`NO_SINGLE_MEASURE_IS_THE_AIM`), so points of the week
  stand apart. A `gain` of 0.2, which 20 cases can show, and the 0.25 of `HARSH_WORDING` for plans sent back are GUESSes to start from, written
  by each trial for itself.
  - The GM described the trial on 2026-12-23: a tree at the point where the builder was working, "different versions of these prompts and checklists", and afterwards "how well it seems to be working
    into the future". Cases from before the rewrite "might not respond to the same prompts"; its features closed on 2026-12-25. Cases that a step was written from show only that it fits them.
