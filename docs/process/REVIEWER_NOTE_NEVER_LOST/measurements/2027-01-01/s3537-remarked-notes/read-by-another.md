BLOCKED
**Figure.** Rulings on the 14 notes: the record 9 CAPTURED, 5 PARTIAL, 0 MISSED, made again 9, 5, 0, by reading the `RULING:` lines of the two agents' last
messages in their transcripts (8 and 6 notes), then the last ruling of each note in `make note-marks NOTE=<id>`; each is on S2661's mark of 2027-01-01T08:22:37Z.
The tokens (151,549 and 230,928) and the times (40.4 and 41.6 s) agree with the transcripts.
**Cases.** The first, the middle and the last of the command's list, each ruling laid beside the note's words and the evidence.
- RN-012 (`reviewer-notes/part-3.md`), PARTIAL: it is. `rule-text.md` question 8 asks for a look at others only "for a new way of working".
- RN-114 (`process-decisions/part-9.md`), CAPTURED: it is. Promotion ejects nothing, by `RED_BATCH_SEARCH.red_promotion_given_whole`, and the missing tokens
  and minutes are a figure, which the agent's rules do not count as PARTIAL.
- RN-231 (`reviewer-notes/part-19.md`), PARTIAL: it is. S2681 took out the trial's notes, and nothing reads answers over time since.
**Conclusion.** The counts stand. "Each PARTIAL note was then marked `partly`: RN-207 leaves its rest to S2181, the other four to S3539" does not follow:
1. No mark leaves its rest to a task in the way the tool reads. The five marks of 08:28Z hold the task's number only inside `left`; none has an `on`, which
   S3370's marks on RN-189, RN-190 and RN-227 have (`on: S2181`). `waited_out` in `review_ledger/src/reviews/note_marks/show.rs` reads `on` alone, so when S2181
   or S3539 closes with a part undone, `make note-marks` will not list the note. Right: mark the five again with `ON=S3539`, and `ON=S2181` or another open task
   for RN-207.
2. S2181 does not hold RN-207's rest. Its title names RN-207, but its body says "did part; left: RN-190 and RN-227", and neither part of the rest stands there.
   Right: write the rest into S2181, or give it to S3539.
3. Half of RN-207's rest was declined already, with its reason: `DECISION_RECORDED_WHERE_MADE/history.md`, S2170, "**Rejected**: a new question for a structural
   task: question 6 of `moves.md` asks who uses each part". The mark did not name that decision, so the agent's bundle did not hold it. Right: name
   `DECISION_RECORDED_WHERE_MADE.outside_practice_dated` in the new mark's evidence, and leave open only that nothing keeps the guidance on crate splitting current.
   The ruling stays PARTIAL for that, so the count does not move.

Note, not blocking: RN-126 and RN-134 are CAPTURED on a title alone, as the record says. Their words can still be read, by
`git show d96f2db62bb^:specs/closed/features/449-rust-codebase/port-talk-interrogations-draft.md`, sections 6 and 14.

**Mended.** All five marked again with `ON=S3539`; RN-207's rest moved from S2181 to S3539, its evidence naming `DECISION_RECORDED_WHERE_MADE.outside_practice_dated` and only the unkept guidance left open.
