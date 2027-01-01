# What became of the five notes on the session, its hooks, its alarms and how agents start (S3623, 2027-01-01)

<!-- PROCESS: REVIEWER_NOTE_NEVER_LOST.coverage_judged_when_asked -->
| note | what was left | its end | where the reason stands |
|---|---|---|---|
| RN-069 | the calls a wake takes, and the session's context when it calls | answered already, by rules its mark did not name | `COORDINATOR_HANDOVER_NOTE/history.md`, `TOOL_CALLS_BATCHED/history.md` |
| RN-070 | each hook says what decision it asks for, tested; a hold at most once a turn | the first adopted, in question 5 of `question-lists/hooks.md`; the second adopted for the same words alone, in question 6 | `GUARD_FIRINGS_LOGGED/history.md` |
| RN-071 | nobody looks again at what each kind of launch reads from the cache | adopted: a reading each 30 days | `AGENT_SHARED_PROMPT_IN_FILE/history.md` |
| RN-081 | which calls held the session while a message waited | answered already for a call past 5 s; a tie of message to call declined | `COORDINATOR_ONLY_ORCHESTRATES/history.md` |
| RN-238 | an alarm for every kind of run, within minutes; a count of alarms answered by waiting | declined | `COORDINATOR_KEPT_AWAKE/history.md` |

The scripts are this folder's, each opening with how it is called. `<transcript>` is the coordinating session's, dee7e504.

## RN-069: `wakes.py <transcript> 2026-12-20`

| day | wakes | calls a wake | mean context at a call |
|---|---|---|---|
| 2026-12-02, by the note's own reader | - | 8.6 to 10.1 | 430,000 to 590,000 |
| 2026-12-20 to 2026-12-30, the range of 11 days | 104 to 589 | 3.3 to 7.1 | 218,263 to 313,445 |
| 2026-12-31 | 151 | 5.8 | 175,211 |
| 2027-01-01, to 15:45Z | 88 | 5.6 | 147,262 |

The note's reader counted calls by what caused the wake, so its figure and these are near, not the same.

## RN-070: `holds.py <transcript> 2026-12-26 2027-01-01T15:00`

- 1,151 turns, 115 with a held Stop, 147 holds. 107 turns had one hold, 5 had two, and one each had 8, 9 and 13.
- In 4 turns the very same words held twice or more. The three long ones are 2 faults, both mended since: a question whose check was already running (8 holds,
  2026-12-28 14:48Z, S2461) and the unfiled-work hold at the usage cap (13 and 9 holds, 2026-12-30 20:26Z, S3125).
- Of the five turns with two holds, three were held for two different things.

## RN-238: `long-runs.py <git common dir> 2026-12-25 2026-12-31`

- 1,473 promotion checks, median 1.2 minutes: 61 over 15 minutes, 7 over 30, none over 60; the longest 39.1.
- 699,282 logged runs of 1,420 steps. On 32 of 3,650 step-days the longest run passed both 30 minutes and three times that day's median. 18 of the 32 are of
  2026-12-25 and 26. `make builder-checks`, the commonest run a builder waits on, has four, the last on 2026-12-28.
- A step-day says that one run or more was so, not how many.
