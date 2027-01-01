`readme_refused`: a directory's `CLAUDE.md` is loaded into a session whenever work happens there, and a README is not, so what a
README tells a session is found only by luck. The case behind it: the rule that a shared append-only log must be a directory stood in
a README. A session read that file, quoted it, and hours later made the log a single file. A README is also a person's writing for
people, so changing one is not a session's to do.

- It is asked where a file enters the project, by git's `commit-msg` hook and by the hand-in, since a command has endlessly many ways to
  write a file and a commit lists the files themselves. A guard on every call held it until 2026-12-31, at 36.0 minutes of waiting that
  day for one refusal (`measurements/2026-12-31/s3446-where-asked/results.md`).
- The name is matched whole, so a file whose name only begins with the word (`readme-hooks.sh`) passes: it is no README. A source file
  named `readme.rs` is one by the rule, and takes another name.
- A removal is refused as a write is, since either changes what the GM wrote, and so is a rename, which is both.
- The hand-in asks for itself because its commit skips git's hooks where its code is already formatted, and a repair's is made by
  `git commit-tree`, which runs none.
- The hook asks only where `CLAUDECODE` is set, as it is in each command of a session, so the GM's own commit is never refused.
- It falls short in these: `git cherry-pick`, `git revert` and `git commit --no-verify`, made by hand, run no `commit-msg` hook. In a
  builder's tree the hand-in asks of what they left; elsewhere nothing does.
- A README written and never committed goes with its tree, and one among the handoff files lies inside the git directory, where no
  commit can take it: nothing of the project's changes by either.

`knowledge_home`: those are the two places a session does read, and the refusal names both. It covers what a session needs in order to
act; what is meant for people is the GM's to put in a README or leave out. Nothing asks where such knowledge went.

`wrong_readme_reported`: a wrong README is still the GM's text, so the session's part ends at saying what is wrong and what it would
put instead. Nothing checks this. A session that commits the correction unasked meets `readme_refused`.

`gm_delegated_escape`: the GM may hand over one edit, and the reason carries his words so that the history shows whose authority it rests
on. It is checked only that a reason is there (at least two words and eight characters, `docs/process/GUARD_ESCAPE_STATES_REASON/`); that
it quotes him is the session's to keep. It stands in the message and not in a log, since the message stays with the change.
