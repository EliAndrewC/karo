# The guards on a worked project's folder (532 T43, 2026-12-31)

**Real commands, before and after.** Of the 74,891 different Bash calls in the karo sessions' transcripts written to in the 7 days before
2026-12-31, each 60th was asked of the four guards (`repo-safety`, `gm-tree`, `main-tree`, `no-branch`), 1,249 calls, by the old code and the
new, one process, a test build. Both answered the same 8 calls and passed the rest, so no call was newly refused, moved or let through.

| guard | old, mean | new, mean | old, slowest | new, slowest |
|---|---|---|---|---|
| repo-safety | 0.40 ms | 2.03 ms | 21 ms | 99 ms |
| gm-tree | 1.30 ms | 3.88 ms | 69 ms | 85 ms |
| main-tree | 3.90 ms | 3.00 ms | 113 ms | 89 ms |
| no-branch | 2.99 ms | 2.22 ms | 38 ms | 29 ms |

The first two now walk every command, since a link names nothing; the last two are the same within the noise. All four together: 8.6 ms
before, 11.1 ms after, unoptimized; the program that runs is optimized and takes less. One run each.

**Asked again as handed in.** The table is of the four guards before a call was renamed to the name git gives, before the rule for a folder
with no `.git` and before gm-assistant's main tree was held by every name. The same 1,249 calls, renamed first as the program does it, were
asked of the finished code: the same 8 were answered and the rest passed. The renaming takes 0.48 ms a call. The four guards read 3.22, 5.75,
4.70 and 3.26 ms on a busier machine, `no-branch`, which had not changed since the table, 1.47 times its own figure there, so these times are
not set beside the table's. One run.

**The looks' script**, `worked.py`: from 2026-12-29T18:00Z it prints 0 refused, 1 written, 1 used; both calls are this task's own, writing
tests that hold such commands as text. It takes 22 s.
