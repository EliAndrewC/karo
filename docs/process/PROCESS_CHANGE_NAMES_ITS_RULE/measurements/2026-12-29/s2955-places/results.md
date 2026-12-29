# Why builders still open their rule's pages after S2550 (S2955, 2026-12-29)

`split.py` of `TASK_USAGE_LOGGED` (`2026-12-28/s2536-tokens`), then `places.py` here, over the builders begun from 2026-12-28T21:00Z to 12-29T21:00Z whose
task names a rule:

```
189 builders whose task names a rule; 0 of them shown where to write
168 of 189 (89%) read its history or ident.json
46 of 189 (24%) read a page and never wrote in it
card: 117 read it, 93 of them wrote in it; 17 wrote in it with no call that only read
history: 157 read it, 143 of them wrote in it; 10 wrote in it with no call that only read
ident.json: 152 read it, 131 of them wrote in it; 11 wrote in it with no call that only read
```

- S2550's `own.py` gives 134 of 189 (71%) on the same runs: it leaves out the calls that `split.py` classes as editing, as code or as git.
- **When**: 97 of the 143 that a stricter count by call finds opened a page before their first edit, 46 only after it.
- **The bound**: that a reader also wrote does not show that it read for the place alone. The looks of S2955 tell: builders shown the places who
  read on, read for the words.
