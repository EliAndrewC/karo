A reviewer's adversarialness is read by one measure for every reviewer, too harsh or too lenient against GUESS lines

**Run by** `make reviewer-calibration [JSON=1]` (`rust/gate/crates/review_ledger/src/reviews/calibration.rs`), by hand; `make reviewer-step FILE=` (`rust/gate/crates/trials/src/measure/reviewer_step.rs`), for a trial.

- `one_ident`: this ident alone records a reviewer's calibration; a reviewer's own decision points here for it.
- `too_harsh`: a reviewer reads too harsh above `HARSH_WORDING` (0.25) of its findings fixed with no visible change, or above
  `HARSH_OVERTURNED` (0.25) of its capped-round rulings that carry a `reviewer` field being `overturned` (a ruling with no
  field is in no share).
- `too_lenient`: a reviewer reads too lenient above a `LENIENT_PASS` (0.9) pass rate with `LENIENT_REGRESSIONS` (1) or more
  `[regresses: <ref>]` marks naming a change a run it passed names; the marks are the tags at the head of every task's line,
  open or closed.
- `min_runs`: under `MIN_RUNS` (20) runs a reviewer reads `too few runs`, neither harsh nor lenient.
- `unread_said`: what the records cannot give is printed as such, with its count, never guessed into either measure.
- `remeasured`: once 100 tasks have landed on `develop` after the last `measurements.jsonl` line's base, `make
  reviewer-calibration JSON=1` is run and its line added with its date, command and base; `make
  process-owed` counts them and says when it is due.
- `acts_on_nothing`: no reading tunes a reviewer while every line is a GUESS; the step that first acts on one (an agent file's
  instructions changed on it) is declared here before it acts.
- `step_judged_by_numbers`: a step put into a reviewer's prompt, and one that stands there and is to be taken out, is judged by numbers written down before
  the runs, never by the GM's leave. `make reviewer-step FILE=<its numbers.json, kept with the trial>` is called before the first run, when it seals
  them, and after the last, when it gives the word; lines once sealed are not sealed again. OUT: no gain in the known faults caught that `make how-sure`'s sum calls BETTER; or no more minutes of
  mending saved a week than builders wait for it; or the share of sound plans sent back risen past its line. Faults of another
  kind count, in the minutes alone, where 2 or more were looked up and seen to do harm. CANNOT TELL, and the page left as it is: not OUT, but
  under `min_runs` runs on sound plans. Else TAKEN. Points of the week are told apart and outweigh nothing; the GM is told the price of a step TAKEN at a point a week or more.
  That it changes what the reviewer does is no reason to ask them. A step they asked for in words stands on those. Words of a page or of a checklist that are to
  make a reviewer find more, or other, faults are a step; words that only say the same more plainly are none.
  Its cases: `model-trial prepare` lays each in a copy of the repository cut at the commit the reviewer read, which holds no later fix; the change is from after 2026-12-25, when the
  process decisions had been rewritten; and half of the known ones or more (a GUESS) are faults that nobody wrote the step from. A step TAKEN carries a `looks` trigger, with the new bugs of
  `make task-origins` for every ten tasks as a figure.
  This rule acts on a trial's runs, on no reading above.

  `"lines"`, before: `{"step": "", "known": ["<case>", ..], "sound": ["<case>", ..], "gain": 0.2, "sent_back_at_most": 0.25, "faults": {"what": "", "count": 14, "days": 7,
  "min_each": 30, "from": "<the file that holds the three numbers>"}}`: `gain` is the smallest share more of the known faults that would matter, `faults` those of the kind in real work.
  `"runs"`, after: `{"known": {"<case>": {"with": [1, 0], "without": [0, 0]}}, "sound": {<the same, 1 a plan sent back>}, "wait_min": <more that a builder waits a review>,
  "reviews_week": 0, "points_week": 0, "harmful": <as "faults", or left out>}`, `with` the page that has the step.

**No escape**: nothing is refused; the command reports.

Kept by hand, cited nowhere: `acts_on_nothing`, by whoever would tune a reviewer on a reading.
