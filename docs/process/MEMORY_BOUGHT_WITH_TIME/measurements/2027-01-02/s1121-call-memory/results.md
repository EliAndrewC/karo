# What one Bash call's processes hold, and how fast a grep fills the memory (S1121, 2027-01-02)

**The cases**, from the memory sampler's rows: at 04:39:25Z the largest process was a `grep` of 411 MB, one of eight, 3.2 GB together; it was seen in three
samples, 04:39:25 to 04:39:47, and gone in the next. From 04:41:39Z to 04:43:14Z 15 or 16 rustc ran where 8 had, the others in places under
`/ext/builds/scratch/standalone-s2244-load/home`, and the memory in use went from 5.8 to 8.7 GB.

**How fast a grep fills** (`grow.sh`, looking every 0.1 s, `.{0,N}` patterns over one 120 KB and one 3 MB file of transcripts; GNU grep, and the grep of a session's shell):

| search | N | GNU grep | the shell's grep |
|---|---|---|---|
| `-oE '.{0,N}exit.{0,N}'`, 3 MB | 200 | 3 MB | 236 MB in 2.6 s |
| the same | 600 | 8 MB | 241 MB in 2.7 s |
| the same | 2600 | 235 MB in 4.1 s | 237 MB in 10 s |
| `-E '^.{0,N}Exit.code.(124\|143\|137)'`, 3 MB | 2600 | 182 MB, not ended at 20 s | 46 MB in 1.4 s |
| `-E '^.{0,N}Exit code (124\|143\|137)'`, 120 KB | 4000 | 256 MB at 1.2 s, 420 at 2.2 | 56 MB in 0.6 s |
| the same three under `-P` | 200 to 4000 | at most 2 MB, 0.5 s | at most 7 MB, 1.1 s |

So eight at once pass 2 GiB in one or two seconds, and a look every ten comes too late for them: the refusal before the run is needed beside the bound. In the case
itself the look would have come some 20 s before memguard's.

**What calls hold** (live processes, each call's shell and what it started): a first look summed resident memory, 142 rows of 40 calls, 20 MB at the middle, 300 at the 99th
percentile, 368 the most. `watch.sh`, the proportional size every 10 s over 23 minutes of nine builders' work, 08:53Z to 09:16Z: 835 rows of 179 calls, 4 MB at the middle, 258 at the 99th percentile, 474 the most. The checks run
on without their call, so their compilers are in no call's sum. That is under half an hour of one day: a call that needs more on another day is not known.

**The refusal asked of past commands**: of 4,084 Bash calls of 2026-12-20 to 2027-01-02 that hold a grep and a count of three digits or more, it would have refused
1,415, some 100 a day; for 33 it could print no command of their own. The replay was run
before `find -exec` was read, and before a command with several patterns or a `$(...)` in it was given no printed form, so both figures are somewhat higher now. Most counts were of 250 to 900. Each refusal costs a turn.

**The look**: `count.sh <since>`. Since 2026-12-26T00:00Z: 10.7 greps a day past 256 MiB that were the largest process, by whatever pattern; 0 samples that summed calls; 0 calls ended.
