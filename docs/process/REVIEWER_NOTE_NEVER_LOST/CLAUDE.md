Every note for the process reviewer keeps an id, and a mark says where it stands until something answers it

An item is a quoted passage of the GM's in the notes, or a section of them that quotes none. A note kept elsewhere before
`one_place_for_notes` is an item too: a row found by its source and its quoted words, with no id written beside it.

- `every_item_ledgered`: each item in the notes has an id written beside it, and every item has one row in `docs/process/coverage.jsonl`:
  its `id`, the file its words stand in (`source`) and their opening (`anchor`). Its words stand in the notes, or behind a pointer as
  `GM_ATTRIBUTION_NAMES_HIS_WORDS.note_pointer_followed` asks.
- `row_never_removed`: a row is never taken out. An item with nothing to ask is marked `no-ask`, with why.
- `marks_in_shared_store`: where an item stands is a mark in `karo-note-marks/marks.jsonl` of the git common directory, which every tree
  shares and nobody checks in or edits by hand. An item with no mark counts as not begun.
  - `make note-mark` adds one: `full`, `unmeasured`, `partly`, `not-begun`, `waits`, `overtaken`, `dropped` or `no-ask`, each with what it needs.
    What the mark rests on must be found: a rule, a list's question, a file or a commit.
  - No line is changed or taken out, and an item's last mark counts. `UNDO=<note> WHY=` writes the mark before the last again. A mark
    that takes an item out of `full` or `unmeasured` needs `WHY=`.
  - What an item leaves open stands elsewhere, since the notes are a record and nothing takes work from them: in a task whose file names the
    item, or in a question for the GM, which the mark names in `ON=`. `overtaken` quotes later words of the GM's that settle the item. `dropped`
    says why we let the rest go without any; where the GM plainly asked for it, they are asked first. No tool refuses a mark that names nobody:
    `make look-script SCRIPT=docs/process/REVIEWER_NOTE_NEVER_LOST/measurements/2026-12-31/s3370-notes-ended/unended.py` counts them.
    `make note-marks` lists each item, waiting or met in part, whose named task has closed: whether that task did the item's part is read, and it is marked again.
  - `TAKE="<files>"` takes in files of marks; one bad line refuses its whole file.
- `pointer_names_the_note`: a decision that answers a note says `Answers RN-233 with <rule>` in the `history.md` entry that made the
  rule, and a question list says `Answers RN-233` in the question's From line. `make note-marks` lists each mark of an
  item addressed wholly or partly whose page does not point back, and each pointer that the item's mark does not name. An item marked `waits`,
  `overtaken` or `dropped` is asked for no pointer back. Whoever parts the two is told: `make note-mark` names each half missing on the note it
  marks, as a new mark keeps nothing of the one before; and `make builder-checks` names each note, wholly or partly addressed, that rests on a rule, a
  question or a file the work takes away, for its builder to mark again. None of this refuses anything.
- `asked_at_filing`: `make file-staged` asks the check of the notes where a filing touches the notes, the ledger or what they point at.
  What a refusal does to the filing is `LANDING_TAKES_FINISHED_WORK.filing_holds_back`'s.
- `one_place_for_notes`: a new note is written in `docs/process/reviewer-notes.md` or its parts alone, and other files point at it. No
  tool holds this.
- `coverage_judged_when_asked`: whether what an item's mark rests on speaks to the item is judged by the `note-mark-check` agent, by
  `make coverage-bundle`, 8 items a bundle (`BUNDLE_ITEMS`, a GUESS); no landing waits for it. It is given the items
  marked `full` or `unmeasured`, or those named by `IDS=`. It rules `CAPTURED`, `PARTIAL` with what is left, or `MISSED`, and `make
  coverage-checked` adds the ruling to the store, which changes no mark by itself.
  - Whoever marks an item `full` or `unmeasured` asks for it in the same work, a builder too: the item counts as addressed once the agent,
    not its marker, rules it `CAPTURED`. `make note-marks` counts those `not judged since their mark`.
  - The agent is shown what the mark names and no more. So the mark names every rule that answers a part, and the file where a part is
    answered or declined with its reason: a `results.md` under `measurements/` is then given whole.
  - After a `PARTIAL` or `MISSED` an item is sent again only once each part left is answered, or declined with its reason, in a page the
    new mark names. Until then it is `partly`, on an open task.
- `measurement_units_named`: a bundle gives each cited decision's files whole, but only names its generated `refs.json` and the
  units under its `measurements/`, but for a file that a mark itself names. The agent rules on the decision and its `measurements.jsonl`, and opens no other.

`karo-gate check process-coverage` refuses a breach of either of the first two rules, in `make quick` and at the push. No refusal here has
an escape: each names the line and its fix.
