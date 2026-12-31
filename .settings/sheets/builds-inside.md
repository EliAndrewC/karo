# `builds-inside`: which build folders stay off the external drive

Load this file when: you set `builds-inside`, or judge a value of it.

Asked for by the GM on 2026-12-29. Answer the six questions, then the rule under them gives the value. The scripts named are in
`docs/process/BUILD_CACHE_OUTLIVES_CONTAINER/measurements/`, the readings of 2026-12-29 in its `results/2026-12-29T15-28-37Z/`.

| figure | part | command | counts from |
|---|---|---|---|
| tasks landed an hour, in all | judged by | `make tasks-landed SINCE=<from> UNTIL=<to>` | 2 an hour (GUESS) |
| compiled tasks landed an hour | judged by | `make tasks-landed SINCE=<from> UNTIL=<to>` | 2 an hour (GUESS) |
| documentation tasks landed an hour | judged by | `make tasks-landed SINCE=<from> UNTIL=<to>` | 2 an hour (GUESS) |
| research tasks landed an hour | judged by | `make tasks-landed SINCE=<from> UNTIL=<to>` | 2 an hour (GUESS) |
| middle minutes of a compiled task, take to hand-in | judged by | `make tasks-landed SINCE=<from> UNTIL=<to>` | 20% (GUESS) |
| price of a finished task, in thousands of tokens weighed by price | must not get worse | `make tasks-landed SINCE=<from> UNTIL=<to>` | 20% (GUESS) |
| reds of a hundred handed in: failed promotions, a repair each | must not get worse | `make tasks-landed SINCE=<from> UNTIL=<to>` | 5 (GUESS) |
| waits on the disk, its "io full avg60" and "io full avg300" | explains | `make sampler-report SINCE=<from> UNTIL=<to>` | not measured |

These say only whether a move did harm: a drive's part in them is small, and few looks are sure. The share itself is chosen by the figures
below, read by hand.

## The six questions

1. **Is the same compile slower on one drive?** `bash <scripts>/by-turns.sh`: one crate compiled ten times on each, by turns, under one load.
   *Clearly slower* is 9 or 10 of the 10 rounds and a middle ratio of 1.10 or more (GUESS; by chance alone 9 of 10 comes about once in a
   hundred). At 7 or 8 rounds with that ratio, ask again with `by-turns.sh 20`: clear is then 15 of the 20. Anything else is not slower.
   - 2026-12-29, the write limit on: 16.1 s outside, 23.3 s on the laptop, middle ratio 0.85, outside slower in 3 of 10. Not slower, and
     CANNOT TELL whether it is faster. A smaller crate, 2 rounds: 0.66, slower in none.
   - 2026-12-29, the limit on, a crate that promotion compiles (`by-turns.sh 10 rust/gate/crates/lane_tier`, `results/2026-12-29T16-17-10Z/`): 33.7 s
     outside, 32.1 on the laptop, middle ratio 1.16, outside slower in 5 of 10. Not slower by the line above, and no faster: a move of promotion
     takes writes off the laptop (170 MB a compile) and saves no time.
   - 2026-12-30, the write limit off (00:33 AM ET), `karo_gate_lane`, load 7 to 11: 4.6 s outside, 4.7 s on the laptop, middle ratio 1.02 (0.88 to
     1.21), outside slower in 6 of 10. A write waited 0.7 ms outside and 29.0 on the laptop; 157 and 158 MB a compile. Not clearly slower, so
     the trees stay outside. These seconds are far below the run with the limit on (16.1 and 23.3 s at load 26 to 64): compare the two sides of
     one run, not two runs.
   - `by-drive.sh <from> <to> builders` reads real builds and proves nothing alone: the trees do different work (1.52, 1.31 and 0.83 in one day).
2. **Do writes wait on the laptop, and is the write limit on?** `bash <scripts>/drive-writes.sh 300`. The host holds the laptop's drive to 60
   MB/s but from midnight to 8 AM ET (the head of `by-drive.sh` has all the hours). A write that waits ten times as long there as outside moves trees outside (GUESS).
   - 2026-12-29, limit on: 62.1 ms on the L7R image (the one file that holds the checkout and the build folders), 19.3 on the laptop's drive
     under it, 1.5 outside. The image was busy 82% of the time, the external drive 8%.
3. **What writes there, and are builders' folders a large part?** The same command's lines by place. Under a tenth (GUESS), a move changes nothing.
   - 2026-12-29, 5 minutes, 8.7 GB asked of the image: 3.4 GB in builders' folders and 3.8 in the tool builds, which this setting does not
     move. Half a gigabyte or so was the trial's own.
   - Since S2854 the tools are compiled on the external drive too, whichever trees this setting names; only `all` brings them back. The 3.8 GB
     counted a program once for each of its links, so it was too high.
   - The shared compiler cache, `~/.cache/karo-sccache` (21 GB), is on the laptop outside the image and no setting moves it. Outside, it would take its writes off
     the laptop, but every tree's build, promotion's too, would hang on a drive that can be unplugged. Left where it is.
4. **How much room has each drive?** `df -h ~/.cache/l7r-cargo-target /ext/builds ~/.cache`. A builder's folder is 1.5 to 6.6 GB. Under 100 GB
   free outside (GUESS), move no more there; under 50 on the image (GUESS), move more out.
   - 2026-12-29: 846 GB free outside, 121 on the image, 44 on the laptop.
5. **How much does each take in a day?** `bash <scripts>/drive-writes.sh`, with no number. It wears a drive out, so between two drives equally
   fast the one written less takes more.
   - 2026-12-29, over 23 days: 1.59 TB a day on the laptop, 0.80 of it by the image. The external drive: 0.16 TB in its first 15 hours.
6. **What stops if the external drive is unplugged?** Read from `rust/guard/shared/lane_facts/src/builds_outside.rs`; not tried with a real unplugging.
   - **At the next hand-out** of a tree: its marker `.karo-drive-present` is missing, or a small file does not read back, so the tree
     gets an empty folder on the laptop at once. The builder works on, at the price of one full rebuild. Back again, the drive takes the
     tree at a later hand-out, with another rebuild.
   - **The shared tools** go on: their programs are on the laptop, and a build of them that loses the drive begins again there (`tool_targets_outside`).
   - **A run under way** fails, and since S2855 is made again on the laptop at once, in an empty folder: a builder's checks, promotion's
     (`check`, `check-develop`) and validation's (`land`). No change is charged. The folder stays on the laptop for an hour.
   - **The coordinator** loses a run as any other does, made again on the laptop. Large scratch in `/ext/builds/scratch/` is lost.
   - So the price is one full rebuild for each folder outside, all at once. Better before unplugging it: `make tiers SET=builds-inside=all
     REASON="<why>"`, and wait until each tree was handed out or run again.

## The rule

<!-- PROCESS: BUILD_CACHE_OUTLIVES_CONTAINER.outside_by_setting -->
Every folder stands outside; the value names what stays on the laptop, and why it must. In this order; the first that holds settles it.

1. The drive is to be unplugged, or a builder's build failed because it went away: `all`, until the cause is known.
2. Under 100 GB free outside: keep the trees with the largest folders inside.
3. Question 1 says outside is clearly slower, limit on: `all`. Clearly slower with the limit off alone: weigh the hours, eight of the day's 24, against
   questions 2 and 5; the trees stay outside unless what is lost at night is more than what is gained by day.
4. Else `none`: nothing is kept inside. A new kind of tree needs no edit.

By it, on 2026-12-29: `none`.

What the setting does not move, each asked on 2026-12-29 (S2911):

- **The shared compiler cache**, `~/.cache/karo-sccache`: 13.8 GB of files written in a day, 3.4 in the last six hours. It stays: it is not on the
  image that is slow, and every tree's build would hang on a drive that can be unplugged.
- **The checkouts of light and paperwork trees**: they hold work that is not committed, which a lost drive would lose. One of 212 to 420 MB was made
  from nothing on 2026-12-29 and 13 on the busiest day since 2026-12-21; the rest are used again.

## Span

Look after: 24 hours (GUESS), taken by itself, so that both states of the write limit are in it; seldom long enough to be sure.

A moved tree starts empty, so its first build is a full one: leave out the first hour or two (GUESS) after a set.

## Other settings that do affect a trial of it

- `builders`: more at once write more.
- `compiler-places`: more compiles at once write more to both drives.
- `builds-outside-at`: it names the drive itself.

## Past trials

Since S2911 `make trials SET=builds-inside`; before it the setting was `builds-outside`, a list of the trees outside, and `make trials SET=builds-outside` has its trials. By hand: the start of 2026-12-28 with `b1 b2 b5` outside (S2737), and the run by turns under question 1.
