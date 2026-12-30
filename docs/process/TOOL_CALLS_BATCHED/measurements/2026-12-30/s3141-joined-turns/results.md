# Which turns of a builder could have gone with the one before (S3141), 2026-12-30

Read-only over the pool trees' transcripts: every builder started since 2026-12-30T04:50Z that ran its hand-in, 95 of them with 2,169 turns (one
more had ended by the last run). `python3 -I pairs.py 2026-12-30T04:50`, `found.py` the same, `reruns.py 2026-12-30T04:50 <file>`. `pairs.py`
follows the rule of `make ttt` (`turns` in `story.rs`): a turn could have gone with the one before where it uses no name that one first showed.

**Put right by S3156, the same day.** `pairs.py` had counted no name as new, so every reading turn after another was told as joinable. The
rows of reading turns below are of the mended script, at 22:39Z: 106 builders, 2,468 turns. First told, over the 95: 661 in all, 323 reading
turns, 74 of them second turns, 141 of ranges. The rows of edits never asked for new names and are as they were, over the 95.

| by that rule | turns | task ids among them |
|---|---:|---:|
| all that could have been joined | 500 | |
| a reading turn after a reading turn | 130 | 52 |
| of them the second turn: the opening read, then the code | 0 | 0 |
| of them a read of line ranges (S3151's `ranges.py`; 26 waited for a number) | 74 | |
| an edit after an edit | 53 | 28 |
| tests or checks run after an edit, with a further edit | 42 | |

- **The opening.** The prompt named the task by its id alone, and the builder's instructions had it read the title in the same message as the
  rules. So the first turn could look for nothing, and the second did: it waited for the title, and was never
  joinable by the rule. What shows the loss is S3156's `first.py`: 0 of 104 builders looked for the code in their first turn.
- **Search, then read.** The ranges come from line numbers that the search showed: they did wait, and no batching
  would have joined them. By `found.py`, which the fault did not touch, in 67 turns of 48 builders every Rust range held a line that the search before had found, so that one search printing
  whole functions would have given both; 160 lines at the middle one. `common.md` told builders to take the two steps. `git grep -W` prints the
  function around a match, and was in 1 to 3 of some 2,200 calls that search. Without a driver for Rust git takes a method for a part of its whole
  `impl`: with `*.rs diff=rust` the output for one method fell from 13,138 to 5,936 bytes, for another from 3,398 to 812.
- **Edits after edits** are mostly two halves of one large change, or a script that counts and is no edit: `pairs.py` takes any script typed
  into the shell for one. No step of ours leads to them.
- **Not joined but asked again**: 77 of 229 runs of `make decide` were refused, 82 of 295 of `make builder-checks`, 42 of 161 of
  `make builder-done`. S1839 landed on the first within these hours, so its effect is not yet all in these figures.

Not shown: that a builder told the title reads the code in its first turn, or that it takes the one search. No builder was started to try it,
which a builder may not do; the looks of the trigger count both.
