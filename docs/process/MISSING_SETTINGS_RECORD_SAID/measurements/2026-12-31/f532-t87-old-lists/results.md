# Trees that hold a guards list of `SubagentStart` alone (2026-12-31, F532.T87)

`old_lists.sh`, beside this page, over `/diagram`, `/karo` and the trees of each: **0**. On 2026-12-29 the task line counted 11 under `/diagram`.

The recipe that ran `l7r-guard dropped drop` still stands in `/diagram/.worktrees/light4` to `light14` (`grep '^dispatch-dropped:' scripts/make/*.mk`),
which hold no `guards.toml`. They call their own `scripts/hooks/l7r-guard.sh`, which looks for a program named `l7r-guard`. The kept tools hold
`karo-guard` and no `l7r-guard` (`ls ~/.cache/l7r-tools/*/l7r-guard`: none), so the arm removed here was already out of their reach.
