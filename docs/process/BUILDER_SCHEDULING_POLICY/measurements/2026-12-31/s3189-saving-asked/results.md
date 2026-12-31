# What a filing is asked it will save (S3189, 2026-12-31)

**The answer.** Asked of any filing whose words give a cost in minutes, hours or tokens, or whose types say it saves, the question meets 61 of the
last 500 standalone filings (`python3 -I asked.py <root> 500`): 31 by their type, 30 by their words alone. Of those 30, read by their titles, 4 save
(S2886, S2894, S3076, S3201) and 26 tell what a fault cost, which `BENEFIT=no:"<why>"` answers in the same refusal as whatever else is owed.

- **Past cases.** The six tasks that S2456 read a saving from by hand (S2277, S2278, S2274, S2275, S2409, S2417) all name a cost in minutes: 6 of 6 asked.
- **The refused steps** (`builder-steps.json`, 2026-12-31): 3 rows stand refused, at 22.4, 4.9 and 0 min/day, and none names an open task. So the rows gave
  no open task its benefit.
- **What a percent of a week is**: 2,833 M tokens of price in the week of S2860 (`CHECK_AGENT_PINS_ITS_TIER/measurements/2026-12-29/s2860-test-mends/results.md`),
  so some 28 M.

## The open tasks, once

`python3 -I benefits.py <root> without` gave 26 before (two of S2451's kind have theirs in the title) and 0 after. One reader gave them theirs from their own text, each with
its source, nearly all GUESS. 10 more, typed as no saving, name a cost that their work takes away: S2512, S2529, S2459, S2414, S1427, S3076, S2244, S1057, S1301, S3201.

- **0 where the saving is none of time or tokens**: memory (S847, S1145), a source kept findable (S1262), a test brought back (S995), a review added (S2589).
- **Said once where several tasks are one saving**: `check process-idents` on S2288a, not again on S2391a, S2391b and S2391c.
- **Left without**: S2886, whose step S2462 has taken out since; S2409, which adds a row and saves nothing; and 40 others whose figure is what a fault cost once.

## What came

`said_came.tsv` of S2456: 12 of 33 finished tasks said over 3 times what came. `python3 -I benefits.py <root> said` names the last 20 finished tasks that said a
saving in figures; what came of each is read from its report and the logs, by the look at S3189.
