# S2767: the turns from a builder's last hand-in on

Measured 2026-12-29 by `split.py` over the pool trees' transcripts of fix builders of 15 turns or more, by when each started. Two turns are
the least there can be: the hand-in and the final message.

| started | builders | mean | went through | their mean | not through | their mean |
|---|---:|---:|---:|---:|---:|---:|
| 2026-12-28 02:58Z to 22:15Z, before S2543 | 364 | 3.40 | 302 | 2.86 | 15 | 18.20 |
| 2026-12-28 23:54Z to 2026-12-29 19:00Z | 142 | 3.73 | 115 | 2.60 | 12 | 17.58 |
| from 2026-12-29 19:00Z to 21:55Z | 51 | 2.73 | 44 | 2.84 | 1 | 10.00 |

The rest of each row handed nothing in, or ended within five turns of a hand-in whose end its output does not show.

- **What the turns past two did**, from 19:00Z on: 21 turns of 10 builders edited the report, 12 turns of 10 looked at it or copied it in a call
  of their own, 2 of one wrote it whole, 4 did neither.
- **Before S2543**: 106 turns edited it, 86 wrote it whole, 63 recorded a refused dispatch as dropped at the Stop, 53 looked at it.
- **The bound**: a hand-in went through where its output says `committed as`, `committed there` or `staging moved`; output sent to a file and
  not shown counts as not known. The last window holds builders still at work.
- **By the target's new row**: `make builder-turns SINCE=2026-12-29T19:00:00Z`, of this work's own build at about 22:15Z, 60 builders: 2.78 ± 0.17
  after a hand-in that went through, 2.32 ± 0.29 by the old row, which counts 0 for a builder that never asked `make decide`, as a small change
  need not.
