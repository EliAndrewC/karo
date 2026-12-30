# Reads of line ranges that waited for the search before (S3151), 2026-12-30

`python3 -I ranges.py 2026-12-30T04:50`, read-only over the pool trees' transcripts at 2026-12-30T22:45Z or so: 102 builders that ran their
hand-in, 2,409 turns. The script follows `turns` of `story.rs` and `gave_lines` of `given.rs`; it is a copy in Python, and not the program itself.

| turns | count |
|---|---:|
| told as joinable before the change | 495 |
| of them a reading turn after a reading turn | 130 |
| of those, with a line range | 74 |
| of those, now told as a wait for the line numbers | 26 |

- **S3141's figures were too high.** Its `pairs.py` adds the answer before to the text already seen before it looks for new names, so no name
  was ever new to it: 323 reading turns, 141 of them ranges. `make ttt` never had that fault. With the one line put right, over 101 builders,
  127 reading turns are left, and its count of builders whose second turn used no new name falls from 74 of 95 to 0 of 101.
- **Read by eye**, the 26: in two, S3019 turn 7 and T09 turn 5, the number seems to be another file's. An answer of a search of one file names
  no file, so where one turn searched several, a number is held to any of them.
- **First tried**: any number of the answer within any range of the turn, 36 turns. Some 10 of them read from line 1, which needs no search,
  and some held the number of another file.
- **Left as joinable**, 48 turns with a range: the range came from elsewhere, or from line numbers that a listing with no `:` showed.
