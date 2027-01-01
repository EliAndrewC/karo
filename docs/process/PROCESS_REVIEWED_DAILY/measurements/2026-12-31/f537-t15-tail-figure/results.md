# Whether a slow tail's own command prints the figure its task is filed with (F537.T15, 2026-12-31)

**Asked**: `make look-script SCRIPT=<this folder>/look.py` takes the 20 slow tails that lose most from `make step-times TEXT=1` and asks each by its command. Counted are those whose `NUMBER` is more
than 0.01 s from the `loss_s` of the flag, which a task is filed with. A line says `called a help` where the fall is more than `VARIES`; nothing had landed between the two readings, so each of these is false.

- Before the change (`before.txt`): 20 of 20 told another figure, and 3 were called a help: `make:quiet-job` (2,663 s, then 0), `promotion:rust-changed` (1,063 s, then 0) and `check-tier:test` (696 s, then 154).
- After it (`after.txt`, the tool built from the task's tree): 0 of 20 told another figure, none was called a help.

**Left**: in `after.txt` the `VARIES` of 4 of the 20 is larger than the whole loss (`builder-checks:build`, `make:builder-checks`, `rust-test:build`, `make:rust-test`), so even a whole mend of one would be called no help. In
`before.txt` it was 8.
