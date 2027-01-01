# S3481: what would have been ended, and what left alone (2027-01-01)

- **The seven searches**, from the session's own listing of 04:26:24Z (`ps`, its transcript): 1,325, 966, 681, 679, 430, 181 and 114 s old, 699,516 kB
  the largest, the first four with process 1 as their parent. All are `bfs -S dfs -regextype findutils-default / -name ...`, so each is past a minute: 7 of 7 caught.
  Ended at a minute they would have run 7 minutes in all, not the 73 they had run by then.
- **What ended calls left**: two looks at `/proc` about 11:57Z and 12:04Z (`orphans.sh`; the second is `orphans.txt`). The first held one: a call's shell
  whose Claude Code was gone, 59,554 s old, waiting in a loop for a script that its own `pgrep` matched. 1 of 1 caught; it was gone by the second look.
- **What is left alone**: none of the 21 in `orphans.txt` is ended: the lane's runner, the sampler, checks that go on without their call, three servers of the
  compiler cache, the queue page's snapshot, the sound of the container. Two looks, not a day's.
- **From now on**: `count.sh <from>`, over the samples' `disk_searches` and `left_commands`. The samples before this change hold neither.
- **The cost**: a Python script that read `stat` and `cmdline` of each process took 18.9 ms of processor time over 165 processes, the middle of five runs, at a load of about 60.
