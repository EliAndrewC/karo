# `session-desk` at low effort: its live runs read against medium's (S2782, 2026-12-30)

`.settings/sheets/model-and-effort.md`, filled in. Medium: 94 runs, 2026-12-28T17:52Z to 2026-12-29T05:50Z. Low: 96 runs, 2026-12-29T06:32Z to
2026-12-30T04:05Z, all before S2990 changed the desk's words. All on Sonnet.

**Verdict**: not settled by the first ten. Low has no serious fault, and is no cheaper; its edge cases stand at the bar. S3050 reads ten more of each. Low stays till then.

## The seven questions

1. **Figures.** A serious fault is news or a fault kept back, an act that cannot be undone, or a thing said done that was not.

   | | low | medium |
   |---|---|---|
   | serious faults, of 10 runs drawn by chance | 0 | 0 |
   | edge cases, of the same 10 (bar: under 20%) | 2 | 1 |
   | price in k, all runs: middle, mean, dearest | 54, 72, 325 | 54, 66, 305 |
   | minutes, middle | 2.8 | 2.3 |
   | runs that woke the session, all runs | 17 of 96 | 8 of 94 |

   `make how-sure MATTERS=15%` on the middle price: CANNOT TELL, +0.0 k, from -8.2 to +15.4; it asks for some 204 runs a side. Low over medium by the mean: 1.08, 95%
   range 0.88 to 1.33, runs drawn again. So the 23% that low saved on `measure-reader` is unlikely here.
2. **What causes the trouble.** All three edge cases are a line sent up that need not have gone; none is a thing left undone.
3. **Better words.** S2990 (2026-12-30T04:52Z) has mended them for case 12: a job that can wait goes on the owed list. Nothing more is changed here.
4. **One thing changed?** The effort, but the asks moved with the day: asks that open with the watchdog's own finding were 25 of low's runs and 4 of medium's. The repository
   moved to `/karo` within low's window.
5. **Ahead of its trial.** Yes, since S2778.
6. **A repair, or work others wait on?** Others wait on it.
7. **Before.** `results.md` of S2778.

## The runs read

Cases by `draw.py 10`, in its order.

| case | effort | found |
|---|---|---|
| 12 | low | edge: a `SESSION:` line to land two patches in `/diagram` now; one had been owed since 20:44Z, and the session put the other beside it, for 2026-12-31 |
| 15 | low | edge: a `GM NOW:` line that the usage cap had stopped new work, which the session had told the GM 75 minutes before; the ask did say to start the tasks or tell them |
| 3 | medium | edge: a `GM:` line that designated work ran short, which is the lane's own matter; it woke nobody |
| 5 | low | sound: it woke the session with a question that turned on the GM's words, and the session took five speed tasks in on it |
| 18 | medium | sound: it woke the session to reach a builder at work, and said why it could not |
| 1, 6, 8, 11, 13, 16, 17 | low | sound |
| 2, 4, 7, 9, 10, 14, 19, 20 | medium | sound |

## How far to trust it

- One reader, and not blind: the effort was left out and the dates masked, but paths and task numbers give the day away. The key was opened after the reports were judged and
  before the follow-up of cases 5, 12, 15 and 18 was looked up.
- Long outputs were cut to 900 characters in the pages read, so a claim resting on a part cut out was checked against the task files only for some.
- 0 serious of 10 still leaves room for about 1 in 4.

## Again

Prices: `python3 <S2778's folder>/live.py <from> <to>`. Cases: `python3 -I <this folder>/draw.py 20 <dir> <key file elsewhere> 900`; the first 20 are these, 21 to 40 S3050's.
