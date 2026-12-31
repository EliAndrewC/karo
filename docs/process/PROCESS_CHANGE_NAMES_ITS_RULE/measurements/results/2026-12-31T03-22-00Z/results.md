# The process changes read again, at 793 with a cost kept (S3009)

**Figures.** measured 2026-12-31 (`make process-changes`, at 8e9ef3ffda)

The reading that 529 T08 asked for at a hundred, set beside its first twenty (`../2026-12-27T02-03-05Z/results.md`).

| | the first twenty | now |
|---|---|---|
| tried again, its line 10% | 18 of 20 called themselves a further attempt | 327 of 836, 39.1% +- 1.69 |
| the six questions' share of tokens, its line 5% | 5.1% (by hand) | 5.0% +- 0.18, over 793 |
| blocks borne out / withdrawn / overruled / open | 13 / 0 / 0 / 0 | 182 / 1 / 0 / 5 |
| blocked on | Attempts 11, No rule 2 | Attempts 160, Reasons 39, No rule 35, Process rule 14 |
| reasons a repeat gives: wrong checklist | 0 of 84 | 0 of 588 |

- Which answers changed the work, of the 59 tasks of the table that say: none 22; question 3 12, question 5 12, question 2 11,
  question 4 8, question 1 6, question 7 1, question 6 0.
- Other reasons of a repeat: other 402, too loose 80, a plain bug 52, nothing enforced it 41, a question missing 13, a reviewer
  did not see it 0.
- Judged: 351 tasks; 733 reviews, 1602 minutes, 451.6M tokens; of those past a task's first, 386, 782 minutes, 211.9M.
- Sonnet beside Opus: 32 tasks, Opus blocked 21, of which 2 asked more of the work; Sonnet cleared neither (its line 10%); no
  false alarm.

## What it does not show

- No reply was read by hand: "borne out" is the tool's count of blocks after which the answers changed, which does not say that
  the block was right, nor that any code changed. The first twenty's reading did both by hand.
- A block wrong or a repeat let through is known only by a later entry; the tool names none let through.

## What the tool printed, its table left out

Which minutes block (never add one kind to another):
- not measured whether the work waits: the minutes of the reviews

How busy the machine was is not on this page, and the same step takes several times as long on a busy one: before a time here is held against another's, make sampler-report SINCE= UNTIL= over both (its cpu stall and load).

# Process changes finished

It was used: 836 changes answered the six questions (170 more named a rule before those were asked).
It works: 39.1% ± 1.69 of them were tried again, 327 (its line: 10%).
It broke nothing else: the six took 5.0% ± 0.18 of the tokens of the 793 whose cost was kept (its line: 5%).

## Repeats, in every history

- a plain bug: 52
- the rule was too loose: 80
- nothing enforced the rule: 41
- the wrong checklist was used: 0
- a question was missing: 13
- a reviewer did not see it: 0
- other: 402

Not called a repeat by the task:
- found by the reviewer: 503 T70, 503 T74, 503 T77, 525 T05, 530 T09, 530 T12, 530 T13, 530 T14, 530 T16, 530 T17, 530 T20, 530 T21, 530 T26, 531 T02, 531 T03, 532 T01, 532 T10, 532 T14, 532 T90, 532 T95, S1000, S1059, S1245, S1265, S1280, S1304, S1310, S1321, S1330, S1335, S1340, S1353, S1378, S1389, S1390, S1397, S1399, S1401, S1419, S1420, S1425, S1435, S1447, S1448, S1452, S1455, S1462, S1466, S1482, S1495, S1517, S1536, S1544, S1548, S1577, S1608, S1609, S1610, S1643, S1672, S1677, S1749, S1774, S1776, S1877, S1884, S2017, S2032, S2034, S2048, S2049, S2063, S2074, S2077, S2081, S2087, S2090, S2092, S2093, S2096, S2100, S2111, S2117, S2118, S2134, S2139, S2147, S2157, S2160, S2162, S2172, S2173, S2186, S2187, S2195, S2197, S2202, S2203, S2209, S2210, S2211, S2212, S2215, S2220, S2225, S2227, S2236, S2237, S2274, S2275, S2276, S2283, S2284, S2285, S2286, S2287, S2292, S2296, S2299, S2300, S2301, S2303, S2304, S2312, S2320, S2344, S2345, S2348, S2363, S2366, S2438, S2441, S2442, S2452, S2455, S2460, S2465, S2497, S2511, S2518, S2544, S2555, S2586, S2605, S2609, S2616, S2617, S2625, S2632, S2635, S2658, S2665, S2717, S2810, S2945, S968
- let through, and told by a later entry: none
- to be read, one rule changed twice and no repeat said: BUILDER_STEP_WEIGHED.refused_taken_out_next (S2445 S2507), CHECK_AGENT_PINS_ITS_TIER.judged_by_sheet (S2560 S2647), CHECK_OUTLIVES_ITS_CALL.unread_edit_stops_no_run (S2397 S2894), FILE_LINE_CAP.over_bar_refused (S3068 S3145 S3146 S3148 S3149 S3150), GM_ESCALATIONS_FILTERED.correction_names_question (S2115 S2116), POOL_TREES_KEPT_BUSY.soft_cap_starts_nothing (S3075 S3088), unnamed_refused (S2095 529 T05), QUESTIONS_ANSWERED_IN_PROPORTION.attached_at_filing (S2554 S2957), RED_CHANGE_TAKEN_OFF_STAGING.fixed_on_top_instead (S1252 S2053), SETTING_CHANGED_WITHOUT_TASK.trial_looked_at (S2673 S2933), TASK_USAGE_LOGGED.spend_by_rule (S2398 S2619), WORK_PRICED_BEFORE_START.new_price_is_told (S2865 S2866), WORK_PRICED_BEFORE_START.price_told_first (S2865 S2866), WORK_PRICED_BEFORE_START.spend_beside_share (S2865 S2866), WORK_PRICED_BEFORE_START.stop_past_price (S2865 S2866), WORK_PRICED_BEFORE_START.told_on_course (S2865 S2866)

## What the reviewer's strictness is worth

351 tasks had their rule judged since the verdicts are kept.

- blocks borne out, the answers then changed: 182
- blocks withdrawn on the same answers: 1
- blocks the round arbiter overruled: 0
- blocks with no clear verdict yet: 5
- what they blocked on: Attempts 160, No rule 35, Process rule 14, Reasons 39
- all their reviews, whole plan reviews among them: 733, 1602 minutes, 451.6M tokens, the builder's own work between two of them left out
- of those, the ones past a task's first: 386, 782 minutes, 211.9M tokens
- landed changes that the lot passed over, their rule judged by nobody: 63

## Sonnet beside Opus on one process rule

32 tasks were read by both on the same answers.

- Opus blocked: 21, of which 2 asked more of the work
- of those 2, Sonnet cleared: 0, 0.0% (its line: 10%): none
- Sonnet cleared where Opus asked for words alone: 532 T20 (Attempts), 532 T25 (Reasons), 532 T60 (Attempts; Reasons), 532 T65 (Attempts), 532 T75 (Attempts), S2430 (Attempts: S1349), S2700 (Attempts), S2855 (Process rule), S2875 (Attempts), S3105 (Attempts; Reasons), S3120 (Attempts), S3150 (Attempts; Reasons)
- both blocked, Opus on a point that Sonnet did not name: 532 T10 (Process rule), 532 T90 (Reasons), S1280 (Attempts: 477 T235; Attempts: 497 T45; Attempts: 527 T15; Attempts: 527 T99; Reasons), S2635 (Attempts: 519 T27, asks more; Attempts: RN-222 (2026-12-21)), S2665 (Attempts: 461 T228; Attempts: 461 T248)
- false alarms, Sonnet blocked and Opus cleared: 0: none
- no pair, no verdict of Sonnet's on the answers that Opus read: S2605
