# S3140: what builders read and never use, and what sent them there

**Figures.** measured 2026-12-30 (a scratch script over the builder transcripts, not kept in the tree; its rules are given here).

## Which cases

142 finished Opus builder sessions started 2026-12-29 and 12-30 (UTC) in the `b*` and `light*` trees (finished: its
`make builder-done` handed in). 20 were taken at even steps through them by start time, 12-29T19:23Z to 12-30T21:26Z. Left out:
unfinished sessions, Sonnet builders, the system prompt and tool list (the starting context, never re-judged here), and
sub-agents. Their middle: 25.5 turns, context 21,152 tokens at the first turn and 203,075 at the last. 1,048 items (each tool
result and each attached CLAUDE.md).

## What is counted

An item's weight is its characters times the turns after it arrived ("carried"): 154 million character-turns, against 96
million token-turns of context in all. At 3.3 characters a token (S2536's GUESS) that is about half of everything carried
(GUESS). Shares below are of the 154 million.

USED, by rule: a file read and later edited; or a word new to the builder in that item (a name with `_ . / :` or a digit, or 11
letters or more) named in a later call or text; or a line of 30 characters or more quoted later. UNUSED: none of those.

## How far the rule holds, by eye

24 items over 1,500 characters from 3 of the sessions, judged by the builder of this task: the rule agreed on 19. Of 15 it
called used, 14 were. Of 9 it called unused, 5 were; the other 4 were used without a long word passing on (a section rewritten, a
grep hit opened under a shorter path, figures copied, a "no review owed" line acted on). So "unused" is overstated, and no share
of lines unused is claimed: the script's line-level figure (90%) counts every line that only informed, and was not checked.

## What was carried, and how much of it went unused

| what | share carried | in items nothing later used |
|---|---|---|
| source and data printed by shell | 51.5% | 4.8% |
| pages printed by shell | 23.7% | 4.1% |
| make output | 12.5% | 5.8% |
| `make plan-section` | 8.2% | 0.9% |
| all else | 4.1% | 1.3% |

- Whole items nothing used: 16.7% at most. The waste is not mainly things never needed.
- Outputs over 8,000 characters: 75.9% carried; over 16,000, 34.7%. Few of either were wholly unused (9% and 6%).
- Calls printing 3 or more files: 22.7%. Items of turns 1-3: 29.9%. Lines of 40 characters or more already taken in: 4.1%.
- `make plan-section`: 63 calls in all 20 sessions; `LISTS=1` 31 of them in 15 sessions, 4.1% carried.
- Calls printing a decision's `history.md` or `history/`: 93 calls in 18 sessions, 8.2% carried, 30% of that in unused items.
- `docs/instructions/builder/common.md`: 3.8%, every session, by design.

## What sent the builder there

The first earlier text naming the call's file, make target or name, in this order: the brief, then what came back since.

| cause | share carried | in items nothing later used |
|---|---|---|
| another output, or a file it read | 54.8% | 8.0% |
| its brief (and the commands it gives) | 20.5% | 3.1% |
| named nowhere before (its own) | 8.5% | 2.5% |
| an instruction page or CLAUDE.md | 7.8% | 1.8% |
| a refusal or failed check | 7.3% | 0.8% |
| attached by the harness on a file read | 0.7% | 0.6% |
| its own search or git | 0.4% | 0% |

This is the rule's reading, not checked by eye; a name in two earlier texts goes to the first.

## Filed

- S3142: reading chains, as calls printing 3 or more files (22.7%).
- S3143: what the brief sends, as `make plan-section` and its `LISTS=1` print (8.2%).
- S3144: decision history pages (8.2%), sent by other output (4.4 points) and instruction pages (1.9).

The shares overlap and each counts its whole call, so none is what a cut would save.
