# S3396: what the main session's first turn after a summary is made of, and what was taken out

Measured 2026-12-31, 21:50Z to 22:30Z, Claude Code 2.1.358, on the main session's transcript (`dee7e504`). Characters are of each entry as stored.

## Before

`first-turn.py <since>`: seven summaries from 15:19Z to 21:08Z, first turn 62,646 to 70,179 tokens, mean 65,780. An eighth, at 21:46Z, was 111,559: the
document of the skill `claude-api` (127,287 characters) lay among the messages kept. `parts.py <transcript> <since>` splits each first request.

## By part

| part | before | after | how the after was got | in force |
|---|---|---|---|---|
| the summary | 28,000 to 31,600, mean 30,161 | about 16,400 | trial, below | next summary after the session reads the new `CLAUDE.md` |
| agent types listed | 14,006 | about 9,750 | 7 of the 11 types denied stood in it, 2,005 (feature 537's four are newer, about 1,000 more); 20 descriptions shorter by 2,248 | deny: restart; descriptions: once the session's tree has them |
| `main-session.md`, comments left out | 9,475 | 8,119 | counted | next start or summary |
| tool `AskUserQuestion` | 4,413 | 0 | denied; 1 use in 14 days | restart |
| "Compact instructions" | 662 | 1,723 | counted | as the page |
| skill `claude-api` | 20,204 once loaded, 122,573 as it loads | 0 | `user-invocable-only` | restart; not tried: whether the copy already loaded goes |
| other tools, system prompt, the GM's own `CLAUDE.md`, messages kept | unchanged | | | |

A trial start (`claude -p`, `../s3238-main-window/size.sh`'s way, the tools a headless session has): 20,736 tokens before, 18,917 after, 1,819 fewer. It
shows neither `AskUserQuestion` (about 1,100 tokens by its characters) nor the summary (about 3,400). Together about 6,000 of 65,780: an ESTIMATE; the next
three summaries are the measure.

## The summary, tried on a real one

`next-summary.sh` gave the summary of 21:46Z (30,200 characters) to the same model with the instructions as they were and as they are, asking for the
summary that replaces it. Old words: 24,010 characters. New: 16,375. Read line by line against the real one:

- kept word for word: every line under "Security and privacy", and the Git limits;
- kept: each hold, the cap, the unanswered message, the 18 things pending, what was promised;
- gone: 2,600 characters of the GM's messages of earlier days, findings already told, filing recipes, process sayings that `gm-standing.md` holds.
- No direction was lost that stands in no file. Those it marked so were written into `gm-standing.md` with this task, but for the approvals of
  features 535 and 536, the plan for the reviewer notes and two notes of the system's, which the summary still carries as in no file.

One trial of one summary: a guess at what the next will do, not proof.

## Left as it was, and why

- `CronCreate` and its two (4,739): on demand already, back after each summary once used. Two guards send a session to it (`no_poll_hooks.rs`,
  `wakeup_hooks.rs`), and it keeps the GM's reminders.
- `SendMessage`, `Workflow`, `Agent`, `ListAgents`: used. The chart tool is the GM's.
- `builder-step-check` was started by hand 3 times in 14 days; `spec-amend` and the close-out's agents are started by an agent or script of this session, which
  the deny would reach. The 11 denied are started by the lane's runner or watchdog as sessions of their own (`agent_command` in `restart.rs`), or are
  written for it (feature 537's four).
- `web-fetch` (2,070) and `claude-code-guide` (1,172), Claude Code's own: used 5 times and 2.
- The GM's own `CLAUDE.md` (5,871) is theirs. What this session needs least there: the spinner verbs, the README and http-only habits, the GitHub issues
  section, about 900 characters.
- The messages kept after a summary, 60,000 to 90,000 characters, are Claude Code's.
