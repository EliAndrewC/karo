# The pattern compiles left in `check process-idents` (2027-01-01, S3519)

Program: an optimized build (profile `tool`) of HEAD 8f3c7245b63 before the change, over this tree, `valgrind --tool=callgrind`, one run
to its end: 13.25 G instructions (`inclusive-old.txt`). `karo_text::regex::build` 0.71 G in all. `looks::form` 0.43 G, nearly all of it 617
compiles of figure patterns. `measurement::check` 0.43 G, of which 56 compiles 0.23 G: the declaration patterns and its one static pattern.
`suite::calls` 0.27 G, which is its command pattern run over lines (0.23 G of match collecting), not compiled: it is compiled once a run.

**The change, counted by its code**: no declaration pattern is compiled, and a figure pattern that is plain words around one number group is
not. By a `grep -E` of the same shape over the 620 `figure` strings of the `ident.json` files, about 435 are of that shape and 185 are not.

**Not timed, and the new code not profiled**: the task's 10 minutes of timed trials were spent on the profiles of the old code.
