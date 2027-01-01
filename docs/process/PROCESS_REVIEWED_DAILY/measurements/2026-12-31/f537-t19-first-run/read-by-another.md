CLEAR
**Figure.** Tokens of the two runs: the record 1,718,222 and 3,623,829, made again 1,718,222 and 3,623,829, by a count of my own over the transcripts of all 27 agents (one usage a message id, the four kinds added, subagent files looked for). Every agent's sum is the same as its `review-closed` move. The parts agree too: 411,082 / 110,818 / 1,196,322 and 2,570,271 / 219,272 / 834,286. The start was made again from `lane.jsonl`: 218 tasks new at 14:27:16Z, the last 8 s before, the middle of 14 days 218.
**Cases.** The first, middle and last of the first run's 235 answers, by the order of its page.
- 1, `check-tier:build`, a slow tail called `WRONG`: is what it is called. Its run 344342 in the event log is a build of 82 compiled crates, 487 s by the clock (234.8 s on the page, which allows for load), so an ordinary compile, as the cause reader's `NOTE F537.T18` says.
- 118, `test:rust/gate/crates/land_filing`, above its estimate, `WRONG`: is what it is called. `step-times.jsonl` has 8 runs and a median of 2.813 s on 2026-12-30, where some tenths were expected.
- P5, `FINE not told`: is what it is called. The promotion text has no `UNCOVERED` line, and says itself that its page form did not read and an older one was used.

**Conclusion.** Follows. 191 `WRONG`, 44 `FINE`, 128 of 151 tails, six `NOTE`, one `ESTIMATE` and one `TASK` were counted again and agree. Run 634244 has the seven `run` lines, begun within 4 ms, five of 637 to 643 s. Notes, none of which blocks:
- The first run asked for 53 steps, not 49 (`missing`, the asking and the agent's prompt all hold 53), so 54 with the later one, not 50. No token figure or conclusion rests on it.
- "The next run should have few to ask for" is told as a guess, and holds by a reckoning of mine: the asking's rule over `step-times.jsonl` with the 89 estimates in leaves about 14 steps on 2027-01-01, a day not yet over. But 70 of the second run's 99 steps were not among the first run's 53, so they were no backlog: a day can bring that many, some 1.8 million tokens at 26,000 a step.
- The task's purpose is to know that the look finds real slowness. The first run's one task is a fault in the counting, not a slow step, and the second run's two are on no slow step. The record gives both facts but does not draw it out: no slow step has yet been found and filed by a run.

**Mended.** `results.md` now says 53 and 54 steps, what a day of new steps may cost, and that neither run has filed a task on a slow step.
