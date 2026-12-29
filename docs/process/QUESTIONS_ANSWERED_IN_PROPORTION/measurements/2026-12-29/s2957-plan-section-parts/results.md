# What `make plan-section` prints, by part (S2957, 2026-12-29)

Question: why did the price of `make plan-section` rise after S2554 left out the lists nobody had begun, and which part can be cut?

**Answer.** The questions were still over half of it: 15.1 of 25.9 thousand of price a builder. The largest part, those on a process change, was
kept on every plain call, and 189 of 307 builders then asked `LISTS=1`, which printed everything again.

| part | k of price a run |
|---|---|
| questions on a process change | 8.2 |
| other lists | 4.2 |
| questions, cut from a call by grep or sed | 1.3 |
| forms of an answer, form of the trigger, names of lists not begun | 1.4 |
| what was tried before | 4.0 |
| the section | 3.8 |
| other | 3.0 |

Of the plain calls that printed the process questions, 274 had no answer begun and 25 had one: the change leaves them out of the 274.

**What to expect.** The same calls replayed under the change give 8.8 thousand for the parts that hold questions, and 1.8 more (GUESS) for the builders
who never asked `LISTS=1` and now have to: some 10.6 against 15.1.

## Method

`parts.py 2026-12-28T21:00 2026-12-29T21:00` beside this file, over the transcripts of the builders begun in that day that ran the command: 307, with
752 calls. The price is counted as S2536's `things.py` does. The look at S2554 read 22.5 over 316 builders, those that never ran it among them.

## What it does not show

- What a builder would do differently: the replay moves no call and adds only the missing ones.
- Whether answers get worse. The figure `unbroken` of the trigger watches that.
