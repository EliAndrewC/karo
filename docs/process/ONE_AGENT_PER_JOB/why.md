Two agents on one job cost it twice, and the second spoils the first's work: two
drafters write one `specs/` directory. The session that dispatches the second does not know of the first: a program started it,
or a notice made it look finished.

- `one_drafter_a_feature`: the harness's own mark says whether an agent runs: it is written when the agent stops and taken off when a
  message resumes it.
  - `WINDOW_S` is there because an agent killed with its session is never marked finished. It stands past the 45 minutes that
    `.claude/agents/spec-cycle.md` lets a child go unchanged, so a cycle waiting on its review still counts as running.
  - `FIRST_LINE_MAX` bounds the read of a malformed transcript that has no line's end. A prompt past it would leave its feature unread, and
    a second drafter let through.
  - A resume is held as a dispatch is, since it sets a drafter to work; the resumed agent itself is not counted.
  - A cycle's own `spec-amend` passes: it is the one drafter, at work for its cycle. The guard
    passes every subagent's dispatch by the same test, a second `spec-cycle` included; why it is drawn so wide is not recorded.
  - A prompt naming no feature passes, the guard having no feature to compare; why it is not refused instead is not recorded.
  - The session's drafters alone are seen. Another session's are not, nor is a resume addressed by a name and not an id; why is not
    recorded.
- It does not hold a session the lane's runner or another session started, since the guard they stand in is the coordinating session's.
