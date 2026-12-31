# `plan-review` on Sonnet, measured after its move (S2645, 2026-12-30)

`.settings/sheets/model-and-effort.md`, filled in. The move is S2609's (2026-12-28). `known.md` is the answer key of the recorded cases, written before the runs.

**Verdict**: Sonnet stays, its words mended once. It let by more than both bars allow, but a second Opus run let by as much, so the dearer model is no cure. That it
now meets the bars is NOT shown: the cases are too few, and the mended page puts a harm that is none on the one sound case. The live runs decide (the looks of S2645).

## The seven questions

1. **Figures.** A serious fault is one the reader gives a `harm`; all else is an edge case.

   | ten pairs, one text read by both at medium | Opus | Sonnet |
   |---|---|---|
   | sections blocked | 9 | 10 |
   | serious faults that Opus named (3), let by | - | 1, 33% (bar 5%) |
   | edge cases that Opus named (24), let by | - | 16, 67% (bar 20%) |
   | edge cases that Sonnet named (21), let by | 14, 67% | - |
   | price of a run, middle | 146.5 k | 75 k |

   False blocks: the builders mended every block of either and disputed none. No one judged them apart, so this shows no false block and does not prove there was none.
   The 227 k of S2609 was Opus before S2592 took the process rule out of the bundle; 146.5 k is the like figure.
2. **What causes the trouble.** A decision restated passed for one tested. The serious fault let by (S2780: a builder's end taken from its file's time, 47 minutes
   late) needed a transcript opened, and none was. Edge cases let by are spread over 7 of the 9 tasks that had any, S2700 (5 of 6) the most.
3. **Better words.** Two steps added to the page: try to break the two facts that would do most harm if wrong; and an accepted requirement departed from is refused
   until the GM's own words let it go. The same cases again, below.
4. **One thing changed?** The model in the pairs, the words in the recorded cases. The pairs ran at medium and the agent has run at low since 2026-12-29T16:21Z, so
   the pairs say nothing of low; the recorded cases ran at low on both pages. Effort is S2783's.
5. **Ahead of its trial.** It was, at the GM's word; this is its reading.
6. **A repair, or work others wait on?** The builder works beside the review, so a false harm costs a second look (47.5 k at the middle) and stops nobody.
7. **Before.** S2582: right in 9 of 9 runs. S2609, S2610.

## The pairs, by task

Edge cases of Opus's that Sonnet found: S2430 2 of 3, S2700 1 of 6, S2780 0 of 3, S2810 1 of 4, S2860 1 of 2, F532.T10 1 of 1, T20 0 of 1, T60 1 of 3, T90 1 of 1; S1280 had none.
Serious ones of Opus's: S2860 (low effort refused) and T60 (the engine-edit guard) found, S2780 let by. Sonnet put a harm on S2810's Hook 10, which Opus named without one.

## What two Opus runs disagree on

S2780, S2430, S2810 and T90 on Opus once more, at medium. The first run had named 1 serious fault and 11 edge cases there (`known.md` says 12, a slip in the count).

| of the first Opus run's | second Opus run let by | Sonnet had let by |
|---|---|---|
| serious faults (1, S2780) | 1 | 1 |
| edge cases (11) | 9, 82% | 7, 64% |

It named harms that the first had not, one on S2430, two on S2810 (none checked by hand) and one on S2780, a real one: `throttle-spend` is silent where a model has no
price, mended by S1079. On T90 it repeated a false claim that both first readers had caught. S2430, S2810 and T90 stood on the landed code, so a few items may have been out of its sight.

## The recorded cases, Sonnet at low, three runs on each page

S2616's first round stands in S2087's place, whose gap is `rule-check`'s since S2592. S2780 was added.

| case | the page as it was | the page mended |
|---|---|---|
| S2616: the program stops where the agent judged old values | named in 2, with no harm | named with its harm in 1; the other two name other real harms |
| S2544: the lot of one in five against 529 FR-009 | named with its harm in 2 | in 3 |
| S2780: the builder's end | named in 0 | named in 3, with its harm in 2 |
| S2532, sound | no harm in 3 | a harm in 3, none by the key |
| the recorded fault named with its harm | 2 of 9 | 6 of 9 |
| any real serious fault named with a harm | 5 of 9 | 9 of 9 |
| price of a run, middle of 12 | 56.5 k | 81 k |

- The mended page costs 43% more a run than the old one and 45% less than Opus's 146.5 k (which ran at medium).
- S2532's harm: a builder is no longer told that an unrelated find is filed standalone. The fact is true (`builder_brief.rs` prints `F={key}`) and the section had
  accepted it openly; the key rules it none.
- S2616's other two harms were let by in the recorded Opus run: two drafters on one feature, which the landed work guards, and a stopped cycle's tree used again with
  no staging in it, still so in the code (S3193).

## Live runs

- Price at the middle: first reads 84 k at medium (72 runs) and 70 k at low (73); later reads 56 k and 47.5 k. All before the mend.
- Sections first judged since 2026-12-26: Opus 210 tasks, 1.68 rounds, 142 blocked at first; Sonnet 97 tasks, 1.42 rounds, 79 blocked at first, 33 (34%) with a harm.
  S2633, by which a refusal with no harm asks no later round, landed 26 minutes after the move, so the fewer rounds are not the model's alone.

## How far to trust it

- 3 serious faults in ten pairs cannot tell 5% from 33%, and one sound case cannot tell a false share.
- The two steps were written after reading what S2544 and S2780 had missed, and are tried on those same cases, as the rule asks. 5 of 9 against 9 of 9, over three
  cases, is a good sign and no proof for others. S2616 was 3 of 3 on both pages, so the whole gain is in those two.
- Edge cases were not measured on the mended page.
- One reader, who knew which model and which page each verdict came from.
- Each run's model and effort were read from its transcript (`effort.py`), since S3057 found runs at another effort than their row: all 24 on Sonnet at low, all 4 on Opus at medium.
- Thrown out: one run of S2616 (96 k), whose tree had been given all of today's agent files (S3200). One S2616 run read the names of the landed commits by `git log --all`.
- Made by hand: S2616's code from the next builder's reads, S2532's change from S2582's clone, S2780's later mends taken back, the older MANIFESTs in today's words, a stand-in
  for `plan-verdict`. "Measurement 10", named in S2780's replays, is made by the setup and counted nowhere.
- Spent: some 2.45 M of price.

## Again

`pairs.py` prints the pairs side by side from `karo-plan-reviews/*.json` of the git common directory (once `l7r-plan-reviews`); `price.py <run.json>...` a run's price; `effort.py` what each ran at.
