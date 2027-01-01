# The monthly checklist for what loads into each main session

Load this file when: you are the `process-review` agent and your prompt names the checklist `start-load`, or you change one of its questions.

Written on 2026-12-31 (S3442). The GM has not gone through it. No task carries it. Every bar here is a GUESS.

<!-- PROCESS: PROCESS_REVIEWED_DAILY.start_load_read_monthly -->

The report is the text of `make start-load`. How an answer is written: `.claude/agents/process-review.md`. Its numbered lines, `M1` and on, stand in that text: one for each part of what the session that talks to the GM
opens with, its bytes, whose it is, and under it, after `>`, its own words. Each of that session's turns reads all of it again. Read the text to its end, in parts where one reading does not give all.

**Each line** is `FINE`, then one of these four words, then the reason. Names of one answer may share a line: `M9, M12: FINE KEEP only these start their checks`.

- `KEEP`: without it the session would do something wrong, and nothing would tell it in time.
- `TOLD`: another part says the same, or its own words say that a hook, a guard or a command says it or refuses what breaks it. Name that.
- `PAGE`: it is needed on one occasion only, and a pointer of one line to a page would do. Name the occasion.
- `GONE`: it names nothing the session does: another agent's or a program's work, a thing that has ended, a reason or a story where the rule alone would do.

In doubt it is `KEEP`. That a part is long is no reason for another word.

Then answer these four. Name the lines you counted (`M3, M8 and M20`): the program reads from those names what a finding costs. Say the bytes they have together, the bytes that could go, and which words or sentences those are.

- **N1. What can go from our own pages?** The lines marked `ours` that are not `KEEP`.
  - `WRONG` where 500 bytes or more could go.
- **N2. What could go from the GM's own file?** The lines marked `the GM's own file` that are not `KEEP`, and no others. It is theirs: this is only ever proposed to them.
  - `WRONG` where 300 bytes or more could go.
- **N3. What can go from the lists?** The lines marked `of a list` that are not `KEEP`: a skill, an agent or a connector that this session never starts itself; a description that tells more than when to start it; a hook's
  text that our pages say too.
  - `WRONG` where 1,000 bytes or more could go.
- **N4. Do two parts disagree?** One tells the session to do what another forbids, or names another way to do the same.
  - `WRONG` where two do: name both, with their words.

**Not asked here**: whether what a part says is still true, which takes the code it speaks of.
