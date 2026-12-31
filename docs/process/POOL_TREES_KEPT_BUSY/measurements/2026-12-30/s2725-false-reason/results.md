# Why empty places were read as designated work run dry with nobody told (S2725, 2026-12-30)

**Figures.** measured 2026-12-30 (`untold.sh 2026-12-28T19:24:54Z` beside this file, over `karo-lane/lane.jsonl` and `builder-pool.log`)

| stretches of `run-places` that open with "no task can start", under a designation, since S2605's landing | |
|---|---|
| all | 252 |
| told by a `run-short` that holds the names last given | 221 |
| not told | 31 |
| of those, a builder's tree came free after the pass began and before the stretch ended | 31 |

The trees came free 0 to 67 s after the pass began, 11 s at the middle. For each, every place was full or nearly so as the pass picked; a
builder handed in while the pass went on with its notices; and `empty::said` counted the places after that, with the reason the pick had
left. The next pass filled the place. So enough designated tasks could start, and `run-short` was right to say nothing.

**Case.** 2026-12-29T20:40:22Z: the pass begins with six at work. 20:40:33Z: S2892 hands in and b2 is released. The pass writes one place empty
and "no task can start". The next one starts S2946 in b2.

**A second fault, of the reading alone.** A move is stamped with the time its pass began. 12 of the 221 are stamped less than a minute before the
change of names they already hold, so a reader who goes by the clock counts them as not told. `untold.sh` goes by the names.
