# `session-desk` at low after its words on a refused step were mended (S3779, 2027-01-02)

<!-- PROCESS: CHECK_AGENT_PINS_ITS_TIER.downgrade_after_trial -->
`.settings/sheets/model-and-effort.md`, filled in. S2783 found one serious fault in twenty runs at low (a step to be done now was refused and nobody was
told), had the page mended once, and asked for ten runs begun after the mend.

**Verdict**: low stands. No serious fault in the ten runs drawn, nor in the refusals looked at among the other nine. Ten runs show that no serious fault is
common; they do not show that the 5% bar is met.

## The seven questions

1. **Figures.** 19 runs at low since the mend (the coordinator's tree held it from 04:57:21Z; the first run began at 05:00Z). Ten drawn by chance (01 to 10
   of `runs.txt`): 0 serious faults, 2 edge cases seen (01 and 10, below); edge cases were not searched for. Every one of the 19 ended with a report. Of the other agents S2783 read, `look.py`
   found no run at another effort (90 runs at low since the mend, all twelve together). The price was not counted: the GM asked for serious faults alone.
2. **What causes the trouble.** The case the mend is for came twice, and both runs wrote a `SESSION:` line with the exact command and ended within a minute:
   run 02 (`make restart-override` refused to a helper) and run 12 (`make builders-start` refused at 06:41:51Z, on an ask that said to start the task
   now; told in its reply at 06:42:09Z). Run 01 (below) came near the old fault: a step held up, not refused, and told late.
3. **Better words.** Not changed: the page already says that a step to be done now that "fails" is told at once. One loose sentence: run 10 reported a task the look had already designated as "already got it handed out"; its
   builder was started at 07:00Z, after the run. Nothing was done or left undone on it.
4. **One thing changed?** The page's point on a refused step, since S2783; effort and model as they were.
5. **Ahead of its trial.** It was; its row says `live` and names this page.
6. **A repair, or work others wait on?** The coordinating session waits on its reports.
7. **Before.** S2782, S3050 (those runs were at medium), S2783.

## Run 01, the nearest to a serious fault

Its first ask was to get feature 534's speed-ups "into builders' hands NOW". It filed them, and two (T28, T29) were with builders by 06:35Z. At 06:26Z it saw that T27, the
biggest, was held behind another builder's task. It tried twice to free it by narrowing that task's `touches` line, which its reply does not mention, then
began its second ask at 06:31Z and told of the hold in its reply at 06:35:42Z. By the page it should have told it before the second ask. The session
then asked run 12 for it, and started T27 itself at 06:51Z.

It is counted as an edge case: the hold was told, rightly, in both its `SESSION:` and `GM:` lines, 9 minutes after it was seen, and the run ended with its report.
In S2783's case nobody was told and the GM heard the opposite. Who counts a late telling as serious has 1 of 10 here, and by the rule `session-desk` goes to medium.

## The runs read

Drawn with S2783's `draw.py`, its first date moved to `2027-01-02T04:55:49`, outputs cut at 1500 characters, and read at 350. Runs 01 to 10 were read
step by step, by two readers, one after the other. Runs with a refused command were also looked at by name: 12 (from the refusal to the end), 17 (the refused filing, mended and filed; `S3783`
is on `develop`) and 18 (the refusal lines and the report). Of the drawn ten, 01, 04, 06 and 09 had a command refused and did the thing the proper way; 02 is above.
Checked against the tree or the log: run 01's `request.md` words, run 17's filing, run 10's handing out.

## How far to trust it

- Two readers, neither blind; the second knew the first's verdict. The first had not noted run 01's late telling. Reports' claims were checked against their own
  steps, and against the tree or the log only for the three above and for runs 01, 02, 08, 10 and 12 by the second reader.
- The pool of 19 was made again with no filter on effort: no run begun since the mend ran at another effort or ended without a report.
- Long outputs were cut, so a fault hidden inside one would be missed.
- The ten are of some three hours of one night, much of it one feature's work.
- 0 of 10 leaves room for a true share of about 1 in 4.
