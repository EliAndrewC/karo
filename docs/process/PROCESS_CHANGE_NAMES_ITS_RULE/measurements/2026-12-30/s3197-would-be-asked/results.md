# How many landed tasks would be asked about the rules they cite (S3197, 2026-12-30)

**How**: `KARO_GATE_OWN_BUILD=1 make cited-rules` in the task's tree, over the last 50 commits of tasks behind e6d18d8527 (a commit whose subject
opens with a task's id; one task landed in two commits is counted twice). Rust alone took 16 s.

## Rust alone, at e6d18d8527

- 16 of the 50 (32%) would have been asked; the guess before was under half.
- Rules each: 22, 10, 8, 5, 5, 3, 2, 2, and eight of 1. The guess was 1 to 3 rules: 11 of the 16. Past 5, where the names stand alone: 3.
- The question is 333 tokens long on average, at 4 characters a token (a guess); its answer is not in that.
- The 22 are S3163's, a sweep over 256 files.

## Rust and shell, at a661d710a03

The plan review asked for shell functions, which were then added. The work stood on staging's tip by then, so these are other commits: the two counts
do not show what shell adds.

- 8 of the 50 (16%) would have been asked. Rules each: 22, 6, 4, 3, and four of 1. The question is 263 tokens long on average. It takes 29 s.

**What it does not show**: whether any of those rules had stopped holding. Nobody read them. The random sample of S3160 found 0 of 10 cited places wrong.
