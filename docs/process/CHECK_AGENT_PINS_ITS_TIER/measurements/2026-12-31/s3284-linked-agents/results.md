# S3284: the tier scan over a project that links the tools' agents (2026-12-31)

How: `agent_models::scan` run on `/diagram` (at e242911196) by a test written for it and taken out again, once with the tools' directory
unknown to it, which is the scan as it was, and once with it named. The counts are `linked.py`'s, on `/diagram`'s `develop`.

| what | before | after |
|---|---|---|
| findings of the scan on `/diagram` | 3 | 0 |
| agents of the tools it wanted a row for | 30 | 0 |
| agents of `/diagram`'s own judged | 22 | 22 |

`linked.py` counts 31 links: one, `tier-cycle.md`, leads to a file the running build no longer has, so no scan reads it. S3277's patch
takes it out.
