# S3588: the texts an ask cuts again, and what is left

In `/karo/.worktrees/b3` on 2027-01-01, one `meets-staging asks` of the same dirty tree by each program, both built `--profile tool` by
`make scratch-build` with line tables. Instructions by callgrind, one run a side, the git processes it starts not counted; `callers.py`
lists who calls a function and at what cost. Memory and processor seconds: three runs a side by turns, at a load of 49 on 22 cores.

| | old (a8668896d8) | new |
|---|---|---|
| instructions | 3,198,082,649 | 2,713,578,541 |
| peak memory, MiB | 269, 270, 269 | 294, 294, 293 |
| user seconds | 1.05, 0.92, 0.87 | 0.86, 0.89, 0.88 |
| system seconds | 0.76, 0.70, 0.76 | 0.74, 0.70, 0.77 |
| what it said | 1,438 bytes | the same |

485 million instructions gone, 15%. The seconds show no sure gain: two of three pairs fall, by less than the old program's own scatter. The
memory is 24 MiB more: each text cut is held with its sections and blocks till the ask ends.

The tree's state moves the count: the old program took 2,743 million with the tree clean, and 3,198 with the work in it.

By part, in millions, old (clean tree) and new:

| part | old | new |
|---|---|---|
| `tick::text::block` | 159 | 15 |
| `plan_text::built_here` | 103 | 12 |
| `status::kept::at_texts`, with the first cuts of plan and archive | 628 | 605 |
| `lane_log::parsed` | 257 | 257 |

TRIED AND TAKEN OUT: a parse of the nine fields that `DoneLines::fold` reads in place of the pool's whole lines: 276 million against 257.

NOT A COST HERE: `sha256::hex`, 318 million of the old count. No line of the profile is `compress_ni`, so callgrind ran the rounds in Rust, some
4,400 instructions a block, where this machine's SHA instructions take some 150 (`sha256.rs`). S3574's figure of 315 million was the same.

STILL THERE, by `callees.py`: the record's parse (353), the pool's lines (257), plan and archive cut a third time, joined, by `Splits` where a
block of the section was edited (209), what the ask held let go at its end (183), and some 570 in no part named. S3604 goes on from here.
