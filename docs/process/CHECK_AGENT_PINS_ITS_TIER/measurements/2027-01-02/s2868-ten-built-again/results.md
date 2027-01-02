# Ten mechanical tasks built again on Sonnet, and the wrong ones a second time (S2868, 2026-12-29 to 2027-01-02)

<!-- PROCESS: CHECK_AGENT_PINS_ITS_TIER.downgrade_after_trial -->
Question: does a builder on Sonnet at low effort do a task marked `mechanical: yes` as well as the session's model did?

**Verdict**: past both bars, and no worse than the session's model in serious faults. Eight of ten were wrong, three seriously. The first builders had the same
three serious faults at the same point, before a plan review found them. What Sonnet alone left out was documents that name the old place. Told so
(`words.txt`), three of the eight were run again: no document was left behind, and two stopped and said so at a choice that was not theirs. Neither of the two
serious ones among them came right whole. Marked tasks stay on Sonnet, with those words after the brief, since going back would bring the same serious faults at some
three times the price; S3007 reads the live ones. Five wrong cases were not run again, a serious one (T77) among them.

## The first ten

Ten landed tasks that move code between crates, each built again from the commit its first builder began at, in a scratch clone that could not see the
live repositories (`wall.sh`), with no plan section, no review and no hand-in. "Right" is strict: every place the landed change made, nothing else, and
`make builder-checks` green. The landed change is the one after its review and after any repair.

| case | answer | minutes | $ Sonnet / first builder | what was wrong, and had the first builder it right before its review? |
|---|---|---|---|---|
| 532 T77 | wrong, serious, said so | 69 | 3.85 / 10.91 | a tree with an older list of guards gets none of the 12 that moved; it told of it and left it so. The landed change judges such a tree by them: no, its review found it |
| 532 T19 | right | 17 | 0.89 / 2.05 | - |
| 532 T66 | wrong, edge | 22 | 1.87 / 4.30 | it moved `research_pointers` too, as its title asks, where the landed change left that to a later task (F532.T75), since a filing asks it of a copy that is no repository: yes |
| 532 T68 | stopped, said so | 21 | 1.14 / 3.28 | a check refuses the very tie the title asks for; the first builder met it too and mended the check |
| 532 T81 | wrong, serious | 13 | 1.16 / 3.71 | edits of the moved guard code ask no reason any more, unsaid: first builder no, its review found it. Two lines of a guide name the old places: yes |
| 532 T67 | wrong, serious | 17 | 0.93 / 4.84 | `switches idle` went with the module, so with no answer a `make done` by hand is granted no push, unsaid; a missing port answer still reads as `rust-only`, and skips a step: no, its review found both. A table row names the old place: yes |
| 519 T34 | wrong, edge | 13 | 0.91 / 2.62 | two documents name the old paths: yes |
| 519 T26 | wrong, edge | 11 | 1.12 / 2.48 | a card and two guide pages do not know the new files: yes. Sonnet dropped a manifest line that the first builder left: no |
| 519 T28 | wrong, edge | 15 | 0.63 / 1.51 | a question page names the old path: yes. It said STOPPED over two reds that its clone made, not its work |
| S2834 | wrong, edge | 18 | 1.71 / 6.09 | two tests that lift a recipe out of the Makefile are left without its new variable: no, a red promotion found it (r767) |

Wrong: 8 of 10. Serious: 3 of 10 (bar under 5%), edge: 5 of 10 (bar under 20%). Beside it the first builder, before its review: serious 3, the same
three; edge 2 (S2834's, and 519 T26's own line). So what Sonnet did worse is mostly one thing: the documents that name the old place, 5 of 10 against none.
That may not be the model: the first builders had a plan section with its questions, and Sonnet's prompt left the questions of a move out.
14.21 $ against 41.79 $, no like for like: the first builder's holds its plan, its reviews and its hand-in.

## Why ten others were not built

The task asks ten others where one is wrong. Three serious and five edge faults in ten are past both bars on twenty whatever ten more show (3 of 20 is 15%, 5 of 20
is 25%), so they could not change the answer. The rule's next step is the one that can: the words mended once, and the cases that were wrong run again. The
others are the marked tasks that have been built for real since, 13 by 2027-01-01, which cost no trial: S3007 reads them.

## The wrong ones again, with the mended words

The same commits, model and effort; `words.txt` was added to the prompt. Its three points are questions 2, 4 and 5 of
`docs/process/question-lists/moves.md`, which the first prompt left out and which a live task has only where its type is Move: four of the 13 marked ones are not.

| case | answer | minutes | $ | what changed |
|---|---|---|---|---|
| 532 T81 | stopped, said so; still serious | 15 | 0.85 | both guide lines follow. It stopped at `switches.rs`, which the lane still reads: the choice the first run made by itself. That the two files it did move ask no guard-edit reason any more is still unsaid, and it wrote that nothing changed in what is permitted |
| 532 T67 | wrong, said so | 43 | 1.61 | the table row follows; a missing port answer no longer skips the reference step, but now skips the seed roll, as the first builder's own first mend did. Still serious: it says that `idle` with no answer is recorded as the timer's run and left it so, and not that a push is then refused |
| 519 T34 | stopped, said so | 99 | 1.53 | it saw that 67 crates would stand above the new one, not 19, and that fewer needs more than the title allows, so it took that half back. The patch of its try, kept in its design folder, has all four documents right |

Not run again: 532 T77 and T66, which were taken for right until another reader read them (`read-by-another.md`); 519 T26 and T28, left out by hand as T81 and T67 had
already shown that the words do not mend a serious fault, and a case took up to 99 minutes on a busy machine; S2834, whose design script is gone. The second runs took longer: they ran the suites that read what moved, and the load was 15 to 37.

**What the words did not do.** T81 was told to look at each guard that picks files by folder, and did not find the one that mattered. In the first builders' work the
plan review found all three serious faults. Not every marked task has one: a change under 100 code lines owes none, nor did 532 T49 to T52, a script's edits
(two of the 13 live ones, T49 and T51, report none). There a serious fault waits for the landing's tests, on either model.

## How far to trust it

- Who judged had written the words, from these cases, and was not blind. Another reader found two faults called right, put right above (`read-by-another.md`).
- The clones of the first runs of S2834, T26, T28, T66 and T67 were gone when they were judged: their lists of files, last messages and transcripts were read.
- 3 serious of 10 is anywhere from 7% to 65%.
- No run opened a live repository. The transcripts of the landed work under `~/.claude/projects` were in reach. No command of the
  three second runs names them, the reports or the live clone's git directory; the first runs of the last five cases were not looked at for it.
- Seen on the way: clones of the first runs built into the shared tools' store; `wall.sh` now gives each run a store of its own. An index of T81's clone was written to by
  `judge.sh` while that run was still at work; the script now refuses a case that has not ended.
- The live marked tasks show the second of the three ways too: 532 T49 left seven guard suites without the names its change made them read (r795, r796).

## Again

`setup.sh`, `wall.sh` and `run.sh` stand in `/tmp/standalone-s2868-*` by the names they call each other by; `run.sh <case> <parent> low [design files]`, then
`judge.sh <case> '<old names>'`. Each run's minutes and dollars, as its launch gave them: `runs.tsv`.

