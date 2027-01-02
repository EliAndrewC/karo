# How long a page session writes nothing, and how many queues lost their runner (S1088)

Measured 2027-01-02.

`python3 gaps.py`, over the 205 page sessions whose transcripts are kept, of 471 started by the run logs of `/diagram`: each gap between two
messages of a session and its agents taken together.

- 255,449 gaps. Over 600 s: 55. Over 900 s: 5, the longest 943 s. Over 1,200 s: none.
- Three of the five are 904 s and one 905 s: the runner's own bound of 15 minutes, at which it ends a silent session and resumes it.

What it decides: `QUIET_S`, 1,800 s, which no session with a live runner came near. What it does not show: a runner that hung, since none of these did.

`python3 count.py 2026-08-01T00:00:00Z`: 187 queues, 13 gone before `ALL DONE`, none of them said by any watchdog. Three (the logs of 2026-12-02) have
no word of why. Ten were ended by the coordinator, who wrote a `STOPPED` line into each log by hand on 2026-12-23: the check would have named these too,
though they were ended on purpose. Since S1267 a queue is ended by `make page-session STOP=`, after which its runner files its tree and says `ALL DONE`.
