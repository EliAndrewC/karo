# One run of hookrun.sh on a suite that does nothing, counted and timed (535 T26, 2027-01-01)

22 cores at a load of 30 to 39: the two sides were run by turns, and no figure is a calm machine's.

| | old | new | how |
|---|---|---|---|
| starts of a launcher (`karo-guard.sh`, `karo-gate.sh`) | 0 | 0 | `programs.sh`, a trace |
| programs started | 54 | 15 | the same; those inside the suite's namespaces are not in it |
| processes of the shell itself | 39 | 8 | the same |
| namespaces made | 4 | 2 | read: the probe made the two that the run then made again |
| processor seconds a run, middle of three rounds of five | 0.82 | 0.23 | `time` of five runs, old then new |
| `test-parts.2.sh`, processor seconds, one run each | 52 | 25 | `time`, old then new, both green |

So none of it was a launcher's: F535.T32 and S3535 take nothing from this figure. A launcher starts only where the run keeps a trace
of files read (`HOOKS_SHIM`) or asks the key again (`HOOKS_HELD`), one each.

## Where it went

A start of a small program and its fork cost some 4 ms here (100 each of a bare fork, `true` and `awk`: 1.7, 3.3 and 4.2 ms of processor), two nested
namespaces 16 ms, reading the script 7 to 11 ms, of which its comments 1. The run started `awk` to subtract two times, `rm` for files that were not
there, `cat` and `tail` to add a line to a file, `id` four times, and read `env` a byte a call. No single one was over a tenth.

What is left: `mktemp`, `mkdir` and `chmod` for the run's folders and its stand-in `claude`; `setsid`, `unshare`, `mount` and `env` round the suite; the
bound's `sleep`; `tail` for the cases' times; a `mv` for each kept file that other trees read; and the `rm` of it all.

Each count is of the plain path. A run at a lane attempt starts 17, and one of the promotion tier, which keeps the job's pass (`pass_at`), 20 to 22: the
plan reviewer's counts, 2027-01-01.
