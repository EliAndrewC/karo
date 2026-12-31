# The bundles searched for a cited task told NOT FOUND (S3009, the date trigger of S1766)

**Figures.** measured 2026-12-31 (find -L <d> -maxdepth 2 -path '*plan-*' -name spec-cited.md -newermt '2026-12-26T01:10:00Z', then grep -l 'names no feature or task' over them, <d> being /tmp/l7r-check/ and /tmp/karo-check/)

| directory | bundles built since S1766 landed | that name a standalone task | that say `names no feature or task` |
|---|---|---|---|
| `/tmp/l7r-check/` | 1961 | 50 | 0 |
| `/tmp/karo-check/` | 241 | 12 | 0 |

The search of 2026-12-26 named 1 of 95 bundles of standalone tasks, built before S1766. "Name a standalone task" is any `S<n>` in
the file, so it counts more bundles than cite a standalone task's decision.
