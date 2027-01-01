# The processor's power cap and its speed, 2026-12-28 to 2027-01-01 (S3486)

Measured 2027-01-01 over the 30,158 lines of the memory sampler that hold a cap (2026-12-28T07:42Z to 2027-01-01T06:58Z), all of them read.

- `caps.py <the samples' folder>` gives `results.txt`: the median speed under each cap at a load over 40 (0.65 GHz at 17.5 W, 1.38 at 25, 2.15 at 38); how many spans side by side stood at mean caps so many
  times apart; and how often a notice of a low cap would have been given, by its length and its share of low samples. At 20 minutes and 0.8 of the samples: 16 stretches in four days, nights included.
- `past-looks.py <the samples' folder>` gives `past-looks.txt`: of 113 clock figures that a look had judged, 86 had caps on record on both sides, and 7 of them would be `cannottell` by the new rule, each a pass under a higher cap.
- `caps-judged.py <from>` is the look's own count: CROSSED, the times that a look let stand against the cap; NIGHT, low-cap notices given in the night hours; CAPPED, the looks that held a cap.
