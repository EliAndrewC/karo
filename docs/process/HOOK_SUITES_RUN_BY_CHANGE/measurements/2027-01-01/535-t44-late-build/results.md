# The late build and the repeated asks of project-tools (535 T44, 2027-01-01)

22 cores, a load of 39 to 53. Each run a copy of the tree's `scripts/` and `tests/hooks/test-project-tools.sh`.

## Under load, with every build starting late

- As the tree stands, at a load of 48 to 53: 62 cases green, 62 s, no wait on a lock over 3.7 s (a `settle` that writes its two times).
- With `sleep 2` planted at the head of `tool-source.sh side`, so that each build begins 2 s after its start, load 44 to 47: 62 of 62 green. The suite waited 0.3 s at 08992aaf97. Both read before r829 was merged in, so on a `settle` of the lock alone.

## Git starts of one run, old and new

A `git` first on `PATH` that logs its words and runs git. Old: 08992aaf97, 61 cases; new: 62, with the added one.

| | old | new |
|---|---|---|
| `cat-file -e <sha>:<crate>/Cargo.toml` | 352 | 9 |
| `cat-file --batch-check` of one look's crates or of a whole list | 0 | 79 |
| all git starts | 839 | 571 |

`look.py <start>` prints the figures of this task's look: 12 green runs of the day before the change, middle 101 s, 8 red in a hundred.
