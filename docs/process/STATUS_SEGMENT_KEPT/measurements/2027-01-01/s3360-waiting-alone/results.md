# What a making of the status line does once its queues must be made afresh (S3360, 2027-01-01)

## Before: where the work went

`making.sh` with the landed optimized build, each making with nothing kept of its queues: 10.3 processor seconds, the middle of five; no line
empty. Three makings with only a `landed` line added to a frozen copy's lane log, the queued count still kept: 6.6 to 7.6, against 1.1 to 1.2 with nothing
moved (load 29 to 52).

One making of that build under `valgrind --tool=callgrind`, on the frozen copy, the queued count made again too: 13.80 billion instructions. What
git itself did is not in it.

| part | billion instructions |
|---|---|
| the queued count, in all | 9.31 |
| of it `karo_os::known::keep`, searching git's answer once for each commit asked | 5.92 |
| the two stages' queues | 1.96 |
| the builders outside the count | 0.13 |
| the parse of the lane's log without its long fields (`slim`) | 0.47 |

The parse of the logs, which the task names as the cause, is a small part. By `GIT_TRACE`, the stages' queues asked git of 5,731 commits (1.1 s of that run),
to find the 300 that wait; they also read the text of each standalone task's file on `origin/main`. The queued count had git print the messages of the
same hand-ins twice.

## After: by counts

- The stages' queues ask `origin/main` of the hand-ins that the logs and refs read as waiting, and of no other
  (`git_is_asked_of_the_waiting_hand_ins_alone`).
- No standalone task's file is read for them: its folder says whether it is ticked (`a_standalone_task_is_landed_by_its_file_s_folder`).
- The messages are printed once a count, not twice (`a_count_of_designated_work_reads_the_hand_ins_messages_once`).
- `known::keep` leaves an answer too long to keep before it searches it. Such an answer was never kept.

## Not measured

The new program was not timed, nor its instructions counted: its optimized build did not end within the time a task has for trials, at a load of
30 to 50. So how much faster the whole is, is not known, nor was its line held against the old one's on the live state; the tests hold
its queues to `make lane`'s. S3360's `looks` trigger reads `making.sh` once the change is in use.
