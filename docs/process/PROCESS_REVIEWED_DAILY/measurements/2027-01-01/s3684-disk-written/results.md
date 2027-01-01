# The bytes a step writes, as the kernel counts them for a process

**Asked**: can a step's line say what it wrote to a disk, as it says its processor seconds, at no cost worth naming (S3684, 2027-01-01)?

- **How**: `getrusage` and `wait4`, which the processor seconds are read with already, give a count of blocks of 512 bytes written, a process's own and those of each child it waited for. A shell reads `write_bytes` of `/proc/self/io`.
- **A known case**: a shell whose child wrote 5,000,000 bytes and deleted the file. `/tmp`, `/ext/builds` and `/karo/.git` each gave 5,001,216 (whole pages); `/dev/shm`, in memory, gave 0. By the shell's reading the same work
  gave 5,005,312 in bash and 5,001,216 in dash. The tests `a_step_is_told_the_bytes_its_children_wrote` and `a_step_has_its_own_programs_seconds_alone` hold it.
- **A real run**: `make rust-test` of one module of `rust/gate/crates/pace`, by this tree's own gate at 19:41Z: its build, one test program, 50.6 MiB; its tests 4 KiB.
- **Counted**: what was given to a file system on a disk, also a file deleted before it got there. So it is the work asked of the disk, at most what the disk wrote.
- **Not counted**: a file system in memory, a process left behind, the compiler cache's server, the checks that compile nothing, the picking of crates, a check's own first and last step, and commands a builder runs outside `make` and the placed cargo.
- **No bar yet**: no whole task had been logged, so question T11 names the figure and judges nothing by it.

`look.py` beside this reads the daily runs' tables since a time.
