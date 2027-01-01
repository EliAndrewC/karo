# S3440: what the cap of 100 tasks had made, read on 2026-12-31 (the tree at 166a034429)

By `sizes.py`, which counts the files of `specs/`:

- successors of features still open: 0
- open tasks in closed features: 0
- tasks past the 99th of an open feature: 0
- specs approved as an overflow: 14

- The largest open feature, 532, holds 98 task files, so its next filing but one would have been refused. The next largest holds 20.
- All the specs approved as an overflow are of closed features. The last, 527's, is of 2026-12-24; on 2026-12-25 general
  work became standalone tasks (498 T12).

**What taking it out costs against one changed number.** A higher number alone leaves the whole-feature move sharing tasks out at 50 each
(`TASK_FILL`), so it would still split a feature there, and it leaves the count, the fill, the claim of further successors and the overflow
approval to be built and tested for a case that could not come up. Taking them out is one piece of work, done once.

**Not counted**: how long a successor took to claim, and the tokens its spec cycle took.
