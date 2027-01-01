# What the sync-with-main suite runs once the script's choices are tested on values (S3437, 2027-01-01)

`make suite-lines SUITE=sync-with-main`, once on the old suite and script and once on the new, one case after another with the shell's trace on.
22 cores; load 44 for the old, 41 to 61 for the new, so the seconds are of two different loads and are no proof of a gain; the counts do not turn on it.

| | old | new |
|---|---|---|
| sync-ins made | 36 | 24 |
| pushes made | 21 | 13 |
| stops (`done`) made | 11 | 8 |
| together | 68 | 45 |
| `git` calls of the cases themselves | 364 | 288 |
| checks, all green | 243 | 205 |
| seconds of the whole run, the gate's own build left out | 306.3 | 244.3 |

The new run was 410.1 s with a build of the gate in it, 165.8 s, which the old run did not meet. `times-old.tsv` and `times-new.tsv`: the seconds of each
case. `look.py` counts the runs as they stand written, 71 and 48, for it reads no trace.

`cases.tsv`: each run taken out, and the Rust test or the case that holds what it proved. Before any case was taken out the old suite, whole, was green on
the new script.

**Faults planted.** One in each of the seven questions at once: a closed feature that holds, an unknown route read as free, a diverged backup pushed,
develop taken by any tree, work in the main checkout passed over, a held render read as ok, a commit the rewrite kept read as replaced. Seven tests red, each
the one of its question; the other three green.

**What is left.** The suite is still past its bar. In a builder's tree each ask of the gate is a start of its launcher, for there no program is named
(535 T18), and `take-tip.sh`, `state-sync.sh` and the merge drivers start it in every tree.
