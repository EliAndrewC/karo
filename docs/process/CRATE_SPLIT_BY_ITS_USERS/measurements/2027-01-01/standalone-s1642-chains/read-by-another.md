BLOCKED

**Figure.** The best single cut, `karo_gate_lane_batch` on `karo_gate_lane_tier`: the record 73 of 8,132 minutes, made again 71.6 of 8,132, by a reader of the event logs
and a scheduler of my own in Python (`/tmp/rba/mine.py`, `/tmp/rba/lay.py`), over the whole period. It leaves out what the record leaves out (2,747 red, 1,474 with no crate of today's).

- The gap of the builders' builds: 6,382, 4,693 and 1,689 minutes, the same three. No build is counted twice.
- From nothing on 8 places: 528 s and 521 s, the same; the longest chain 276 s, the same.
- Generic code made from another of our crates: 0.59%, made again 0.60%, by a count of my own over the 89 libraries of `/ext/builds/check/debug/deps`. That is another build than the record's.

**Cases.** The first, middle and last of the builds that the best cut shortens, by my replay, read in the event logs. Each is a green build in which both crates were compiled, as it is called.

- First, ended 2026-12-26T00:02:23Z, tree `check`, begun by an edit of `karo_records`: laid 117 s, 112 without the dependency.
- Middle, ended 2026-12-28T10:10:17Z, tree `b6`, begun by an edit of `karo_held_git`: 54 s, 53 without.
- Last, ended 2027-01-02T05:14:29Z, tree `check`, begun by an edit of `karo_check_rounds`: 85 s, 81 without.

The one use behind the cut was read too: `direct::completed`, called at `lane_batch/src/run/names.rs:84`, is the only use in code of `lane_tier`. What it rests on is in crates that
`land_hand_in` already names, so it can move there.

**Conclusion.** The chains, the build from nothing and S3789 follow. Two things do not.

1. **"dyn Trait ... can only take out generic code that one crate makes again from another's" is not so, and the rejection rests on it.** A trait object or a passed function also
   takes a dependency away: the lower crate states what it needs, and a crate above both hands it in. That is the way it would shorten a chain, which is what the task's title asks. The
   0.59% measures the other effect, repeated machine code, and says nothing of chains.
   - A candidate stands in the record's own table: `land_run` on `land_filing`, 60 minutes (0.73%), uses `file_staged::file_rows` alone, at three calls (`carry_filed.rs:198`,
     `pool_filed.rs:117`, `rows_filed.rs:162`). `land_hand_in` and `land` name both crates and could hand it in. Whether that is worth its code was not looked at.
   - Right would be: dyn Trait against repeated code is declined at 0.59%; dyn Trait to part two crates is bounded by the cut table, and is either priced for `land_run` on
     `land_filing` or said to be unanswered. `history.md`, `declined-rust-compile-levers.md` and S1642 repeat the wrong reason and need the same change.
2. **"One cut is worth trying" is told as the outcome of the eleven, but the others were not worked out, and what would reopen them is already so.** `history.md` reopens on "a dependency over 0.45%
   in its `real.js` that rests on a function or two". `land_run` on `land_filing` is that today, by the record's own row.
   - "They cannot be added up, since most lie on the same chain" hides how much they do add. Laid with the three that rest on least dropped together (`lane_batch` on `lane_tier`,
     `land_run` on `land_filing`, `checks` on `process_checks`), the week spares 162 minutes, 2.0%, of the 184 their rows sum to. The five of the table together spare 175 of 302.
   - Right would be: one cut is filed first as the cheapest; the two next are open, with the 162 minutes for the three together, and are filed or declined each for a reason of its own.

**Notes, which do not block.**

- "At most" holds only if a library above starts at the metadata of the one below. Where it waits for the whole library, the record gives the gap (3,014 minutes) but not the cut: S3789 is then 170 of
  9,872 minutes, 1.72%. The truth seems nearer the metadata: of 2,102 builds where the two differ by over 15 s, 935 ended sooner than the whole-library chain allows.
- My replay finds 887 builds shortened by more than 0.05 s where the record says 790; the minutes agree, so nothing turns on it.

**Mended.** (1) The record, `history.md`, `shared-crate-cuts.md` (the paragraph moved there) and S1642 now decline dyn Trait against repeated code alone. To part two crates it is to be tried, on `land_run` and `land_filing` and on `checks` and
`process_checks`, filed as S3791 with their 96 minutes. (2) All three that rest on least are filed, and the 162 minutes of the three together are given, made again by `together.js`. The other eight over the line are said to be not worked
out, and `history.md` reopens on one of them that is found to rest on a function or two. The note on waiting for the whole library stands on this page.
