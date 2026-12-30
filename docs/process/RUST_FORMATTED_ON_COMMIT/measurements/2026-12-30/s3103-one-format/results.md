# The red format questions since S2904, by what a mend reaches (2026-12-30, S3103)

Question: how often would a hand-in that mends the messages still have to refuse one?

`python3 -I count.py` over the transcripts, from S2904's landing (2026-12-29T19:42Z) to the count: 20 distinct listings of an assert's
message on a line of its own, in 1 day.

| what the listing held | listings |
|---|---|
| no `assert_eq!` or `assert_ne!` whose message formats a value | 16 |
| only such ones, which no mend reaches | 3 |
| such ones beside others | 1 |

So some 4 hand-ins a day would be refused. An `assert!` that no mend reaches (a match arm's, one too long) is counted with the 16.
A red found by the compile in place of the question waits for a slot and compiles, 0.43 minutes each (S2501's figure).
