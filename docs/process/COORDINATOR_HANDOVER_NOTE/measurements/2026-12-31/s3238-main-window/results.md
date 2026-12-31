# S3238: a window of 250,000 tokens for the main session alone, and what can be left out of its start

Measured 2026-12-31, 05:58Z to 06:15Z, Claude Code 2.1.358, on the main session's transcript (`dee7e504`) and by trial starts of
`claude -p`. Nothing was set: how the session is started is Host's, and `~/.claude/settings.json` the GM's.

## The answer

Start the main session with `--settings <this folder>/main-session-settings.json`. It holds the window and what is left out.
A builder the lane starts keeps its window. A builder the main session starts itself, with the Agent tool, does not.

## Where the window can be set

Today's setting is `modelSettings.claude-opus-5-6.autoCompactWindow: "auto"`, which for this model is 400,000
(code.claude.com/docs/en/model-config, "Set the auto-compact window" and "Default auto-compact thresholds").

| way | holds for | fit |
|---|---|---|
| `/autocompact 250k`, `~/.claude/settings.json` | every session of the model | no: builders too |
| `/karo/.claude/settings.json` or `settings.local.json` | every session in the project; a worktree reads the main checkout's local file | no |
| `CLAUDE_CODE_AUTO_COMPACT_WINDOW` | the session and every `claude` it starts, the variable being inherited | no: tried, below |
| `--autocompact 250k` | one launch; not in the documented list of flags a session keeps when sent to the background | no: ours runs there |
| `--settings <file>` | one launch, kept in the background and over a restart, by the documentation | yes |

## The trial

The debug log prints `effectiveWindow`, the window less 20,000. Commands: `nest.sh`, `size.sh`.

| session | effectiveWindow |
|---|---|
| as now | 380,000 |
| `--settings` or `--autocompact` at 250,000 | 230,000 |
| a headless child, flags as a builder's, of a session given `--settings` | 380,000, unchanged |
| the same child of a session given the environment variable | 230,000 |
| an Agent-tool agent of a session given `--settings` | 230,000 |

The last row is the limit of this way: 50 builders were started by the Agent tool in the 14 days, the last on 2026-12-31. An agent file's own
`autoCompactWindow` can only lower the window. Such a builder is summarized at about 230,000, before the 300,000 of
`BUILDER_CONTEXT_CAP`; started by the lane's runner it is not.

Not tried: that the background service keeps `--settings` over a restart. After the start, `respawnFlags` in
`~/.claude/jobs/<id>/state.json` should name it; today it holds five other flags.

## The start, by part

The first request after the summary of 05:29Z, as sent (`request.py`): 327,121 characters, 110,315 tokens. Tokens are shared out by
characters, so a row is good to about a third: three tools came to 0.24 tokens a character by trial, skills to 0.30, the whole to 0.34.

| part | characters | tokens, about |
|---|---|---|
| the messages kept word for word after the summary | 128,890 | 43,500 |
| tool descriptions, 27 | 71,823 | 24,200 |
| skills 22,804, agent types 15,455, connectors' instructions 8,128, names of tools not loaded, and the like | 53,453 | 18,000 |
| the summary | 41,535 | 14,000 |
| instructions | 20,192 | 6,800 |
| system prompt and tool notices | 11,228 | 3,800 |

So over half is the summary and the messages kept beside it, which no tool setting reaches.

## Not used in 14 days, and how it is turned off

From 2026-12-17 (`used.py`): 17 tools used. Turned off in the settings file:

| what | uses | setting | tokens saved |
|---|---|---|---|
| connectors: Gmail, Calendar, Docs, Drive, Sheets, Slides, Claude Docs | 0 | `disableClaudeAiConnectors: true` | 4,295 measured |
| `claude-artifacts`, 7 tools loaded | 0 | `enableArtifact: false` | about 5,300, estimated: a headless start does not load it |
| 15 skills synced from claude.ai | 0 | `syncClaudeAiSkills: false` | 3,777 measured |
| 16 skills of Claude Code | 0 | `skillOverrides`, `user-invocable-only`: the GM can still type them | about 2,200 measured |
| `ScheduleWakeup`, `EnterWorktree`, `ReportFindings` | 0 | `permissions.deny` | 2,677 measured |

About 18,000 together, a start of some 92,000. The skills and tools together were tried in one start: 29,171 tokens to 20,514.

Kept: `Workflow` (42 uses), `AskUserQuestion` (1, but it asks the GM), the skills `claude-api` and `check-wave` (1 each), `web-fetch`
(5), and the project's agent types, as a tool may name one at any time. What is lost: publishing an artifact, and mail or documents
through a connector, until the session is started without the line. Its Agent-tool agents lose the same.

## The replay

`win.py`, 8,032 turns from 2026-12-24T05:50Z, 1,084 dollars and 60 summaries as they were. Dollars and summaries by window:

| start | 400k | 300k | 250k | 200k | 150k | 100k |
|---|---|---|---|---|---|---|
| 110,000 | 1,165, 59 | 1,074, 93 | 1,022, 129 | 1,027, 212 | 1,356, 598 | no room |
| 92,000 | 1,172, 55 | 1,021, 83 | 952, 112 | 917, 170 | 997, 347 | no room |

- Against 400,000 now: the window alone saves 143 dollars, 12 %; with the smaller start 213, 18 %.
- With the smaller start 200,000 is 35 dollars cheaper still, for half as many summaries again. The task's 250,000 stands.
- The GM's 100,000 cannot work: a summary would leave the session full.
- The replay is a model: it takes each summary's length as fixed and cannot see what a summary loses. That, and the real cost, are
  the look a week on (#874).
