# Which slow tails vary too much for a mend to be told (F537.T21, 2026-12-31)

**Asked**: of the 20 slow tails that lose most, as `../f537-t15-tail-figure/after.txt` lists them (read 2026-12-31), how many vary by more than they lose, and how many by more than half of it.

- 4 of 20 vary by at least the whole loss: before the change a fall to 0 s was called no help. After it, none is until 17 days have gone by.
- 7 of 20 vary by more than half of it (`make:quiet-job`, `promotion:rust-changed` and `builder-checks:slot-wait` besides): these are read again where the fall is within what they vary by. The other 13 are judged at once, as before.
- `look.py` counts, in the runs' own rows, the tasks called no help at their first reading though they vary by more than half. On 2026-12-31 it told 0: no task that a run filed had yet been read again.
