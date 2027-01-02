# The rows drawn on the GM's screen, against the screen itself (S2350)

measured 2027-01-02 (`make screen-rows` and `make screen-drawn` of S2350's tree over the coordinating session's transcript, and a replay of parts of it in Claude Code 2.1.358)

## Six hours before each complaint, and three stretches with none

| From | To | | rows an hour | things an hour | jobs and agents ended |
|---|---|---|---|---|---|
| 2026-12-24T08:21:59Z | 2026-12-24T14:21:59Z | complaint | 503.0 | 270.2 | 145 |
| 2026-12-24T12:13:00Z | 2026-12-24T18:13:00Z | complaint | 747.5 | 411.3 | 218 |
| 2026-12-24T13:32:00Z | 2026-12-24T19:32:00Z | complaint | 724.2 | 398.7 | 202 |
| 2026-12-25T06:51:00Z | 2026-12-25T12:51:00Z | complaint | 306.7 | 169.2 | 109 |
| 2026-12-25T08:07:00Z | 2026-12-25T14:07:00Z | complaint | 323.7 | 181.5 | 104 |
| 2026-12-25T10:33:00Z | 2026-12-25T16:33:00Z | complaint | 245.5 | 148.2 | 81 |
| 2026-12-25T11:25:00Z | 2026-12-25T17:25:00Z | complaint | 283.5 | 162.7 | 103 |
| 2026-12-25T13:53:00Z | 2026-12-25T19:53:00Z | complaint | 303.8 | 168.7 | 110 |
| 2026-12-25T18:05:00Z | 2026-12-26T00:05:00Z | complaint | 302.7 | 195.3 | 107 |
| 2026-12-25T19:41:00Z | 2026-12-26T01:41:00Z | complaint | 261.5 | 171.0 | 99 |
| 2026-12-25T20:19:00Z | 2026-12-26T02:19:00Z | complaint | 229.7 | 151.3 | 91 |
| 2026-12-25T21:56:00Z | 2026-12-26T03:56:00Z | complaint | 166.5 | 110.0 | 78 |
| 2026-12-25T22:22:00Z | 2026-12-26T04:22:00Z | complaint | 152.2 | 98.2 | 75 |
| 2026-12-26T07:06:28Z | 2026-12-26T13:06:28Z | complaint | 25.7 | 15.5 | 9 |
| 2026-12-28T08:00:32Z | 2026-12-28T14:00:32Z | complaint | 73.7 | 31.8 | 12 |
| 2026-12-29T12:38:52Z | 2026-12-29T18:38:52Z | complaint | 369.5 | 159.8 | 79 |
| 2026-12-18T12:00:00Z | 2026-12-18T18:00:00Z | no complaint found | 352.2 | 122.0 | 52 |
| 2026-12-20T18:00:00Z | 2026-12-21T00:00:00Z | no complaint found | 78.3 | 32.7 | 14 |
| 2026-12-21T00:00:00Z | 2026-12-21T06:00:00Z | no complaint found | 155.7 | 55.8 | 14 |

The stretch of 2026-12-18 had 352.2 rows an hour, more than twelve of the sixteen complained of, and no complaint is known in it: that the GM was content then is inferred from
their silence. So no bar parts the complained hours from all the others by this figure alone.

## The last of the first fourteen moments, doctored

2026-12-26T07:06:28Z to 13:06:28Z, each text joined into one line and each run of shell calls made its first call alone.

| | `make screen-drawn` | `make screen-rows` |
|---|---|---|
| as it was | 15.5 | 25.7 |
| doctored | 10.3 | 21.2 |

The complaint's reader had 9.2 for the first by a doctoring of its own. Of the 27 rows lost by the second, 16 are two refused calls that the chaining dropped with
the rest, and 11 are short paragraphs run together, which do take fewer rows; the calls stay at 27.

## Against the screen

| Minutes | rows with words in the replay | counted |
|---|---|---|
| 2026-12-25T12:29:43Z to 12:49:59Z, most of it pasted by the GM | 104 | 104 |
| 2026-12-28T13:48:07Z to 13:53:59Z, one call that wrote a file of 55 lines | 111 | 94 |

Of the 17 missing in the second, about 12 are blank lines of the file, which the replay numbers, 4 a note that Claude Code puts under such a call, 1 an indent.

## The replay, to be run again when Claude Code draws otherwise

The records of the minutes, of the types `user`, `assistant`, `system` and `attachment`, go in order into `projects/<the folder's path, each sign but letters and digits a hyphen>/<a new id>.jsonl`
of a `CLAUDE_CONFIG_DIR` of its own, each with that `sessionId`, that folder as `cwd`, a new `uuid`, the one before it as `parentUuid`, and no `sessionKind`. Its `.claude.json` says the
start was gone through and the folder is trusted, its `settings.json` `"tui": "fullscreen"`. Then, with a made-up key and an address that answers nothing:

```
tmux new-session -d -x 100 -y 900 -s v "env -i ... CLAUDE_CONFIG_DIR=<it> ANTHROPIC_API_KEY=<made up> ANTHROPIC_BASE_URL=http://127.0.0.1:9 claude --resume <the id>"
tmux capture-pane -p -t v
```
