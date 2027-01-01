# Each kind of launch's median and worst share read from the cache, and where two of a kind part (S3657, 2027-01-01)

`python3 -I spread.py 2026-12-31T15:00:00Z 2027-01-01T15:00:00Z`, the day of `../s3623-first-calls/results.md`. RN-071 asks for the share as
cache_read / (cache_read + cache_creation + input) of each start's first request. A start is warm where it read anything. Kinds with 20 starts or more.

| agent, launch and model | starts | median | worst | warm starts: median | warm: worst | tokens of the shared opening, and the warm starts that read it |
|---|---|---|---|---|---|---|
| builder, headless, Opus | 354 | 84% | 0% | 84% | 76% | 17,838 in all 353 |
| plan-review, subagent, Sonnet | 206 | 68% | 0% | 72% | 29% | 5,172 in 53; 5,231 in 30; 5,297 in 18; 2,307 in 8 |
| session-desk, headless, Sonnet | 157 | 62% | 0% | 62% | 45% | 9,605 in 70; 9,500 in 26; 9,929 in 18 |
| builder, headless, Sonnet | 80 | 84% | 0% | 84% | 83% | 17,954 in all 68 |
| measure-reader, headless, Sonnet | 74 | 0% | 0% | 68% | 57% | 2,516 in 14; 3,033 in 8 |
| complaint-count, headless, Opus | 64 | 70% | 0% | 77% | 52% | 3,511 in 32; 2,400 in 3 |
| step-estimate, headless, Opus | 46 | 0% | 0% | 11% | 9% | 789 in 11 |
| step-sentence, headless, Sonnet | 45 | 54% | 0% | 56% | 29% | 3,800 in 24; 3,430 in 7 |
| spec-fidelity, subagent, Opus | 22 | 20% | 0% | 83% | 19% | 9,776 in 7; 2,195 in 5 |
| rule-check, subagent, Sonnet | 22 | 36% | 0% | 37% | 34% | 2,307 in 12; 3,890 in 2 |
| round-arbiter, subagent, Opus | 20 | 0% | 0% | 77% | 20% | 9,280 in 2; 2,307 in 1 |

- **The worst of every kind is 0%**: its first start after the cache had run out. The worst warm start is the figure that tells one kind from another.
- **Where two launches of one kind part**: the cache counts tokens, not bytes, so the place is the number of tokens the later one reads. For builders it is one place, 17,838 tokens
  (Opus), the same in all 353. What sits there is what Claude Code itself adds to a system prompt, the folder and the git state (`why.md`, `unchanging_first`), and then the brief.
- A kind with several sizes had several versions of its opening in the day: `plan-review.md` changed on `develop` twice in it. 2,307 is the tools alone, where the agent's file itself was new.
- **In the message after it**, two launches part at once: a plan-review's at the 76th character of some 290, its task's number; a builder's at the 14th, its task's name. That text is for one
  launch alone, so nothing shared stands behind it. The exception is `step-estimate`, alike for 3,458 characters before its steps.
- The system prompt's own text is in no transcript, so the byte itself cannot be read; the token count is the nearest figure there is.
- `firstcalls.py` counts warm otherwise (half of what the kind's upper quarter reads), hence 121 of its plan-reviews and 131 here.
