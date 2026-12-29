A check waits for its task's decisions, and what it checks is frozen while it runs

**Held here**, by `checks-hooks` and `make check-closed`:

- `dead_hold_dropped`: a hold whose review never launched (60 s), never returned (30 minutes) or has finished by its agent's own
  record holds nothing.
- `silent_check_closed`: `make check-closed SUBJECT= REASON=` closes a check silent past 90 minutes, logged; `AGENT=<id>` one the
  session stopped.
- `round_not_resent`: a check already in a page's round is not sent again while a check of that round runs. This project has no page
  check, so none meets it.

**An instruction here.** What asks these before a write or a dispatch is a guard that a project lists in `.settings/project/guards.toml`. This
project lists none, so nothing refuses:

- `decided_first`: a review check or `impl-drift` waits until its own task's decisions hold a CLEAR verdict (`make decide F= T=`); a task
  with no plan section owes none.
- `plan_text_held`: a plan section or block under review is not changed, in the tree the review reads. Wait for the review.
- `held_text_restored`: held text a call changed all the same is written back when the call ends, from the copy that guard keeps before the
  call. With no guard no copy is kept, and nothing is written back.

**The map project's**, whose checks read question pages and pop-ups:

- `page_frozen`: a question page, its notes or a pop-up is not written while a check on it runs.
- `round_edits_alone`: once every check of the round has returned, only the EDIT blocks they proposed go in, until the checks are answered.

`FREEZE_OK="<reason>"`, in the edit, the command or the prompt, passes `page_frozen`, `round_edits_alone` and `round_not_resent`; the listed
guard takes `DECIDE_OK="<reason>"` in the prompt for `decided_first`.
