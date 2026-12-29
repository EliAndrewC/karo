# What parted every tree's libraries, and is it mended? (S2984)

2026-12-29. **Answer**: one line of `karo_project`, the lowest shared crate, that compiled in the path of its tree. With it gone, a second tree of the same text is served both
libraries, each one file in the two trees.

| a cache of its own, two trees of one text, `karo_project` and `karo_records` built with all below them | the second tree: served, compiled | `.rmeta` of the two crates in both trees |
|---|---|---|
| 640f585c97, with the line | 21, 6 | differ |
| this task's tree, without it | 25, 2 | one file each |

The 2 that are left were compiled again with the line and without it; which they are was not looked at.

## The share served, by the event logs

By `share.js`: 95% in the hour 15Z of 2026-12-29, 63% in 16Z (S2837 landed at 16:29Z), then 0 of 42, 6%, 25%, 3%, 2% and 10% in the hours 17Z to 22Z. In the 24 hours before 15Z, hours in which 100 crates or more
were asked for had 39 to 100%.

## The bounds of the watchdog's finding

Replayed over the lines of 2026-12-26T19:00Z to 12-29T23:00Z, asked at each line's end over the hour before it, or since the last finding:

| bar, crates asked | findings before 16:29Z of 2026-12-29 | the first after it |
|---|---|---|
| 25%, 50 | 1 | 18:02Z |
| **25%, 100** | 1 (2026-12-27T17:30Z, 54 of 226) | 18:17Z |
| 25%, 150 | 1 | 19:52Z |
| 33%, 100 | 3 | 18:17Z |

What the one of 2026-12-27 was is not known.

## The scan

Over the 2,226 Rust files under `rust/` that are no test's by name: with the line of 640f585c97 it names that line and no other, without it none. 8 files held such an `env!`, the
others in what only tests compile.

## How it was got

`sh two-trees.sh <tree> <scratch directory> [<ref>]` and `node share.js <event logs> <from> <to>`, both here. The replay was a script of that day over the same lines, and is not kept.
