# S3669: a review record read by its fields

In `/karo/.worktrees/b4` on 2027-01-01. 22 cores, load 44 to 50. The record: a copy of `karo-plan-reviews/standalone-tasks.json`, 16,605,213 bytes, sha256 `ade4ccb172b9`.

WHAT IT HOLDS, as compact JSON, in bytes (`jq`): `block_reviews` 4,905,402; `earlier` 3,524,254; `process_rules` 1,853,327; `tasks` 1,658,954; `blocks` 686,112;
`second_reads` 564,757; `rule_rounds` 281,908; `second_plan_reads` 33,045. An ask of one task reads `blocks`, `tasks`, `second_plan_reads`, `second_reads` and `rule_rounds` whole, one
entry of `process_rules`, and of `earlier` the entries that stand on a text of this tree.

THE READING ALONE, old and new, in one optimized program of some 130 lines (`main.rs.txt`, `Cargo.toml.txt`), its new half copied from `status/kept.rs` and its libraries the
versions of `rust/Cargo.lock`. Old: all parsed, the judged fields copied. New: the record cut at its fields in one pass, the fields asked parsed. Neither half makes the digests or takes an
entry of `earlier`, which both programs do after it:

| | old | new |
|---|---|---|
| instructions (`valgrind --tool=callgrind`, one run each) | 389,930,572 | 211,175,079 |
| user seconds, three runs by turns | 0.06, 0.15, 0.23 | 0.04, 0.05, 0.09 |
| system seconds | 0.07, 0.10, 0.17 | 0.02, 0.04, 0.06 |
| page faults | 21,908 to 21,911 | 8,056 to 8,060 |
| peak resident, MiB | 75 | 33 |

Reading the file and nothing else: 7,587,567 instructions, 4,151 page faults. A first form cut each map in a pass of its own, and so passed over `earlier` three times: 288,263,959.

SHARE OF AN ASK: 179 million fewer of the 2,450 million that `e0e89f7155` spent (`../S3659-ask-items/e0e89f7155/`), 7 of 100. That ask also freed the parsed record's parts for up to
72 million, which this program does not count.

WHAT IS LEFT OF THE THREE THINGS S3669 NAMES: the plan and its archive cut whole into sections, 132 million, 89 of them `plan_text::heads` in `karo_os`. See the decision's entry.

NOT COUNTED: the whole ask, old against new. No build with S3659 or this work is kept by develop yet; `make callgrind REF=<a kept build with both> CMD="meets-staging asks"` against
`e0e89f7155` gives it with nothing compiled.

Asks out of time by `asks.py` of S3567: 5.2 of 100 from 2026-12-31T17:20Z (1,077 asks), 7.7 of 100 from 2027-01-01T10:00Z (441 asks), read at 17:22Z.

WHERE THE WHOLE ASK WENT, by the profile of `e0e89f7155` (`callees.py` of S3588), in millions of instructions, each with what it calls:

| part | before | taken out by |
|---|---|---|
| `status::held::read_base`: the record parsed, read at its texts (digests 333, sections 132, blocks 47, copy 43) | 940 | S3669: 179 |
| `cited_rules::unanswered`: code cut into tokens 186, the trial's answers 161 | 357 | S3659: 161, and part of the 186 |
| `lane_log::parsed`: the lane's log parsed, in a second thread | 260 | |
| `small::small_change`: the changed lines counted | 192 | |
| `inside::built_inside`: the pool's hand-ins parsed | 163 | |
| `status::held::finish`: the blocks in scope judged | 139 | |
| `tick_held`'s others: cited scope 27, archive 18, procedure 15, the rest 16 | 76 | |
| `note_marks::show::undercut`: the GM's notes | 64 | |
| `approach_refusal` | 59 | |
| `fix_hold_landing` | 53 | |
| `open_tasks::whole` | 37 | |
| `hand_in_refusal` 15, `project::boxes` 14, `unknown_held` 21 | 50 | |
| the start, the dispatch and what is under 14 | 60 | |
| all | 2,450 | 340 and more |
