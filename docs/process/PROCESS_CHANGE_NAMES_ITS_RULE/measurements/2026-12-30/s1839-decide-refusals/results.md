# The refusals of `make decide` by cause (S1839, 2026-12-30)

`python3 -I refusals.py 2026-12-29T00:00:00Z 2026-12-30T05:30:00Z`, over the transcripts of the pool's builders:

```
878 runs, 255 refused, in 149 builders
  80   43 alone  history entries not named
  76   24 alone  a question on a process change open
  62   62 alone  a review finding that names no harm
  34   17 alone  no process rule named
  23    4 alone  an answer that names nothing to look up
  22    3 alone  part A open
  20   10 alone  the form of the field `rule`
  19    8 alone  the form of a deferral
  14    2 alone  a figure or count with no label
   9    2 alone  words given as the GM's
   5    5 alone  another cause
ended by S1839, of those alone: {'history entries, no reviewer to read the answer': 34, 'a deferral with no order alone': 5}
```

- **What followed.** After 62 of the refusals for a review finding, 57 next runs passed; after 80 for history entries, 65. A file of code was
  written between the two runs in 3 of those 80, not always because of the refusal; most of the answers added a list of names after "another trouble".
- **What is ended**, counted where the cause stood alone: 34 for entries that no reviewer reads, 5 for a deferral's order, and most of the 10 for
  the form of the field. The 62 for a review's finding are told by `make wait-reply` before the run: how many that ends is not known, since a
  builder may read past it. 8 of the 62 had a `**Mended.**` line already.
- **The bound.** A command that only quotes a refusal in its output is counted where the words open a line. Tasks moved to another number are
  taken by the number they were briefed under.
