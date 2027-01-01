# Whether a trial needs one fixed compile timed over and over (S3493, 2027-01-01)

Tasks an hour are hand-ins, the pool's `done` lines. Two questions: does the sampler already tell what such a compile tells, and does "builders over its time" agree with tasks handed in?

- `timed_and_reckoned.py`: the 352 compiles of S2505's probe (`compiles.tsv`, one every two minutes, 2026-12-28T16:03Z to 12-29T04:19Z; its `results.md`
  had used two hours of them) beside the memory sampler's lines and the pool's log. 345 had a sample near.
- `week.py`: every sample that holds the processor's speed, 2026-12-28T07:30Z to 2027-01-01T06:30Z. Both read logs that are kept about a week.
- **Reckoned**: 6.5 s x (1 + the per cent of the time that work waited for a processor / 12) / GHz. The 12 is `machine_load`'s, fitted on other steps
  and other days; the 6.5 is the middle of these same compiles, so the level is fitted here and how it goes up and down is not.

| of the timed compile, by stretches of | 30 min (24) | 1 h (12) | 2 h (6) |
|---|---|---|---|
| its middle time against the reckoned one, rank correlation | 0.96 | 0.99 | 1.00 |
| builders over the timed one against tasks an hour | 0.60 | 0.54 | 0.71 |
| builders over the reckoned one against tasks an hour | 0.66 | 0.63 | 0.71 |

Hour by hour the timed middle and the reckoned time: 7.0 and 5.9, 4.2 and 5.3, 8.5 and 8.6, 10.4 and 10.4, 10.8 and 12.6, 15.9 and 14.1, 6.8 and 5.8,
5.8 and 5.4, 5.6 and 5.5, 13.3 and 11.1, 20.0 and 21.9, 21.6 and 23.5: the widest apart by 26%. One compile alone goes less closely (0.82).

| over four days, stretches of 2 h with 3 builders or more and a hand-in (30) | rank against tasks an hour | moves by itself | stretches a side to show a fifth |
|---|---|---|---|
| builders | 0.51 | - | - |
| the reckoned time | -0.05 | 39% | 70 |
| builders over it | 0.55 | 32% | 50 |
| tasks an hour | 1 | 55% | 145 |

- **No probe is run**: the samples give the same figure for nothing, and for the hours before a set too, when no probe would have been started.
- **It explains and does not judge**: of two stretches it names the one with more tasks 70 times in 100, where a coin would 50.
- **It moves sooner, but not soon**: about a third of the stretches that tasks an hour need, and still 50.
- At 21:03Z on 2026-12-28 the limit fell to 18 W: the compile took 15.9 s for 10.8 with half the builders,
  and as many tasks landed. So the look parts the speed from the wait and
  gives each side's limit. The speed is not the limit's alone: it is the mean of all cores and falls as more of them work (the plan review, by live
  samples at 18 W: 1.24 GHz with 0 to 2 builders, 0.65 with 5 to 6).
- **The tool over live hours**: S2505's six and twelve builders read 9.0 and 11.3 s, where its steady 25 W minutes alone timed 7.5 and 11.7. The places'
  trial of 13 to 10 (set 2027-01-01T04:04Z), 20:00Z to 00:04Z against 00:34Z to 04:04Z, all before the set: 26.0 to 52.8 s, 1.18 times by the wait and 1.72
  by the speed.
- **Limits**: one laptop, and a compile that reads next to nothing from the disk. Stretches with no hand-in are left out. Settings moved within the four
  days, so "moves by itself" holds what they did too and is, if anything, too high.
