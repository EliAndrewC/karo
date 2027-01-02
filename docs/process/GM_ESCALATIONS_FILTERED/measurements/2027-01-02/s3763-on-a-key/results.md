# The week's points with what builders on an API key spent (S3763)

Got on 2027-01-02 by the changed `make week-usage SINCE= UNTIL= [BUSIEST=6]`, built from the task's tree, over the real log and transcripts. Every
launch on a key is counted and none sampled.

| stretch | plain: before, after | `BUSIEST=6`: before, after | tokens a key paid for, in millions | points' worth | points read |
|---|---|---|---|---|---|
| 2027-01-01T16:00Z to 2027-01-02T01:40Z | 0.41, 1.48 | 0.53, 1.56 | 98.20 | 10.29 | 4 |
| 24 hours to 2026-12-28T17:41:16Z | 1.67, 1.78 | 3.11, 3.11 | 26.70 | 2.64 | 40 |
| 24 hours to 2026-12-29T04:02:33Z | 2.29, 2.29 | 3.41, 3.41 | none | none | 55 |
| 24 hours to 2026-12-31T03:33:36Z | 0.67, 0.67 | 1.67, 1.67 | none | none | 16 |

- **Why the second moved**: builders ran on the keys in the night of 2026-12-28, 00:00Z to 04:00Z, by `~/.config/l7r/key-starts.log`. None of those is
  one of its six busiest hours, so the other figure stands.
- **By another reader**: `look.py` beside this, which shares no code with the command, gives 98.20 million for the first, with no launch lost.
- **The price**: 9.54 million weighted tokens a point in the first, the middle of 10 days, from 7.03 to 12.81; at the two ends the figure would be
  1.86 and 1.21 in the plain form.
- **Launches**: 213 of the lane's, all matched to a transcript. Of 238 by hand, 30 began one of their own and one went on with a session; 207, of
  2026-12-20 and 21, have none, since those transcripts are deleted, and a stretch over them has no number now.
- **Time**: 29 and 31 s for the first stretch, 11 to 15 s for the last, which has no launch on a key, by the tree's unoptimized build at a load of 30. What
  the two differ by is the reading of the launches' transcripts, 311 files; an hour whose line keeps the key's share needs none of it.
