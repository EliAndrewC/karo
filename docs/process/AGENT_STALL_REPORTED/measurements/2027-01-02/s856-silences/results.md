# How long an agent at work writes nothing (S856)

Measured 2027-01-02, `python3 gaps.py`: the last 1,500 transcripts of agents under `~/.claude/projects/-karo*/`, each gap between two of
its messages counted but those after the agent had ended its turn.

- 105,473 gaps. Over 600 s: 5. Over 900 s: 3, and the same 3 over 1,200 s.
- The 3 are one pause of 1,298 s, begun and ended together by three agents of one session, each waiting for the model.
- The next longest are 601 s twice, both a Bash call at that tool's own limit.

What it decides: `SILENT_S`, 900 s. What it does not show: an agent that hung, since none of these did.

`count.py 2026-08-01T00:00:00Z`, the same day, over the 1,134 transcripts kept of the coordinating session's agents: 3 silent at work past 20
minutes, the same pause, and none that hung for good.
