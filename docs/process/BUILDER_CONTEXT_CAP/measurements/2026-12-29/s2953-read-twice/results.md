# The 973 k that look 2 at S2546 read was a count of some runs twice (S2953, 2026-12-29)

On 2026-12-29 the project moved from `/diagram` to `/karo` (F532.T40), and the coordinator's transcripts were copied from `-diagram` to `-karo` under
`~/.claude/projects`; some 1,600 stand in both. `split.py` read both. A builder's copy then came out as a second builder of its task, and
where the run had stopped at the cap, as the successor of itself.

Builders started from 2026-12-28T21:00Z to 12-29T21:00Z, by `split.py`, then `opening.py` and `why.py` as it stood before
S2954, which found the same copies in the same hour:

| successors of a stop at the cap | day before S2546 | look 2, copies counted | each run once |
|---|---|---|---|
| runs | 38 | 27 | 20 |
| price, M | 32.8 | 25.7 | 16.5 |
| middle price, k (a miss above 900) | 824 | 973 | 708 |
| price before their first edit | 16.1% | 13.3% | 10.7% |
| read again and `git diff` or `status` (a miss above 8%) | 11.7% | 15.6% | 15.5% |

- **The middle price was not past its line.** The successors find their way sooner than before: 10.7% (95% range 8.0 to 13.8) against
  16.1% (13.7 to 19.1) of their price goes before the first edit.
- **The line could not have told.** Drawn again 4,000 times, the middle of the 38 runs of the day before S2546 lies from 602 k to 1,062 k and is above 900 k in
  38% of the draws, with nothing changed; that of the 20 runs in 21%. What a successor costs is mostly the work left to it.
- **The share read again** is as high with the copies out. S2954 has since parted what the brief bars, 3.7%, from what it asks for.
- **The other readers**: the Rust tools keep one transcript a file name already (`every_transcript` of `measure_session`). Of the saved scripts that a look
  or a sheet names, or that stand beside one, nine read every folder and did not; they now do. Those that read builders' trees alone met no copy.
