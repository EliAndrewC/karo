A potentially large file a process edits is read and written through a tool, never by hand

- `edited_by_tool`: a file that can grow large and that a process edits gets a make target that reads and writes it and prints
  only what is asked, as `make tick` does for a task list; a new process brings its target with it. An instruction, for every file here:
  no guard refuses a hand edit, so there is nothing to escape.

**The map project's**: its research claims sheet is the one file a guard holds to this. The sheet, the guard and the make targets named here
are there, and this project has none of them:

- `sheet_hand_refused`: a hand read or write of the sheet is refused.
- `mention_passes`: a command that only names the sheet passes.
- `live_claims_printed`: `make research-claims` prints the live claims on the questions asked.
- `claimed_under_lock`: `make research-claim` records or releases a claim under the sheet's lock.
- `latest_line_live`: a claim is live while it is its owner's latest line on the question and holds no done-like word.
- `forgotten_swept`: a sweep releases the live claims of a feature closed, or done with a review pending.
- `moved_under_lock`: the sheet moves only by `make research-claims-move`.
- `owner_moved`: `REOWN=<from>=<to>` on that move hands one tree's live claims to another.
