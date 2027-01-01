# What each kind of launch reads of its opening from the cache, the first of the 30-day readings (S3623, 2027-01-01)

`python3 -I ../../2026-12-28/s2676-cold-starts/firstcalls.py 2026-12-31T15:00:00Z 2027-01-01T15:00:00Z`, whose head says how it sorts a cold call. Kinds with four starts or more.

| agent, launch and model | starts | warm | lapsed | differs | wave | openings read from the cache |
|---|---|---|---|---|---|---|
| builder, headless, Opus | 354 | 353 | 1 | 0 | 0 | 83% |
| builder, headless, Sonnet | 80 | 68 | 12 | 0 | 0 | 72% |
| plan-review, subagent, Sonnet | 206 | 121 | 66 | 19 | 0 | 45% |
| session-desk, headless, Sonnet | 157 | 117 | 40 | 0 | 0 | 46% |
| measure-reader, headless, Sonnet | 74 | 28 | 46 | 0 | 0 | 27% |
| complaint-count, headless, Opus | 64 | 35 | 29 | 0 | 0 | 41% |
| step-estimate, headless, Opus | 46 | 13 | 12 | 18 | 3 | 7% |
| step-sentence, headless, Sonnet | 45 | 32 | 13 | 0 | 0 | 39% |
| the other 15 rows | 183 | 69 | 110 | 0 | 4 | 0% to 36% |
| all | 1,209 | 836 | 329 | 37 | 7 | - |

- The worst kind of any size is step-estimate at 7%: its openings are 2,584 to 10,339 tokens, and its agent file is 2,723 bytes, so little of them is the same each time.
- Tokens written again: `lapsed` is the price of the 5-minute cache (`cache_kept_as_needed`, weighed by S2556). By `differs`, plan-review lost most, 92,352 tokens. By `wave`,
  process-review lost most, 10,758.
- On 2026-12-28 the same script gave 1,077 warm of 1,298, with the longer cache life still on for part of that day.
- No kind passes the line of 100,000 tokens a day by `differs` and `wave` (a GUESS), so nothing is filed.
