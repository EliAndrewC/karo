# What the edits of each crate cost builds in compiling, and from what share a split is worth weighing (S2155)

**Figures.** measured 2027-01-02 (`windows.py` over the event logs' `build` lines, 2026-12-25T22:00Z to 2027-01-02T10:00Z; nothing compiled).
Older lines do not say why a crate was compiled.

## The answer

- **The bar is 0.45% of the minutes our crates compiled**, what the least cut ever built spared. It stands in a gap: on 2027-01-02 13 crates read 0.72% or more, and the next 0.32%.
- **Under it is no proof that a cut would not pay.** Only compiles that trace to an edit are counted: `karo_gate_lane` read 0.25% and its cut spared 1.02% (S2237), and `karo_held_git` read 1.29% where its cut spared 1.64% (S2363).
  The dependencies cut by S3789 and S3791 spared 1.00% and 1.40%, of crates that read 0.3% or less: that saving was in the waiting, which this does not see.
- **13 to 15 crates stand past it in any window**, of some 90. Nine of the 13 had been weighed by 2026-12-28. The other four never were: `karo_project`, `karo_gate_core`, `karo_queue` (one cut of it alone was, by 519 T35) and `karo_gate_measure_usage`.
- **Today five are due** (the 7 days to 2027-01-02T10:22Z, `ours.py`, which counts as the command does): `karo_os` 7.79%, over twice its share when S164 weighed it; `karo_project` 5.00%; `karo_gate_core` 1.69%;
  `karo_queue` 1.26%; `karo_gate_measure_usage` 1.09%. `karo_records` (4.34%), `karo_lane_facts` (2.80%), `karo_text` (1.95%) and `karo_lane` (1.54%) are past the bar and were weighed, and so were `karo_gate_rustc` (0.96%), `karo_tree_walk` (0.84%), `karo_base` (0.76%) and `karo_gate_plan` (0.72%).
- **A cut shows.** `karo_held_git` cost 6.58% from 2026-12-28 to 12-30; once S2363's cut was in every tree, 0.06%.

## Against the cuts on record

| the crate | its share before | the verdict | past the bar |
|---|---|---|---|
| `karo_held_git` | 1.29%, then 6.58% | cut, and it paid (S2363) | yes |
| `karo_gate_lane` | 0.25% | cut, and it paid: the flow test (S2237) | **no** |
| `karo_guard_command_rules` | 0.19% | left whole (S2263) | no |
| `karo_guard_run_state` | 0.10% | left whole (S2264) | no |

`karo_gate_lane` is missed because most compiles of its tests were put down to another crate's edit (147 of 269 minutes) or to no edit (88), and it is those crates that are charged.

## Limits

- About 42% of the compile minutes of `windows.txt` trace to an edit within one build, and 35% of those of `ours.py` (3,435 of 9,800). The rest are first builds, moved settings, and crates whose changed library another build had made.
- The minutes are single compiles', and overlap: nobody waited so long.
- In `windows.txt` a column is a window, its two figures a crate's own share and that of the crates above it. A crate renamed from `l7r_` is one there. The command counts today's names alone, in the total too: with the old names in the total its first run put `karo_project` at 2.16%.
- How much a share moves: `karo_text` went from 15.45% to 1.92% between windows of two to three days, so the command reads seven.

To run again: `python3 windows.py <git common dir>`, its windows at the foot of the script.
