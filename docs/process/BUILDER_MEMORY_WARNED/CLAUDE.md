A builder past its memory cap is told in time, nothing killed; its terminal capture with no bound is refused

- `warned_at_next_call`: when a held tree passes the cap at a sample, the memory sampler writes a warning, and the builder's next Bash
  call to end, or fail, prints it: how much, when, the cap, and the largest process working in the tree with its size and pid. The
  warning refuses no call and ends no process. The builder ends whatever of its own holds a file or an output whole in memory and does
  that work in parts; for a compile of its checks it does nothing.
- `once_a_crossing`: a crossing is told once. While the warning stands unread it is raised to the tree's peak; once read, none is
  written again, however high the tree goes, until a sample finds the tree back at or under the cap.
- `own_builder_alone`: the warning is told to the builder holding the tree and to nobody else. One whose task no longer holds a tree is
  removed unread.
- `cap_is_a_setting`: the cap is the setting `builder-mem-gib`, 3 GiB (measured), the same for a light tree, a pool tree with no
  build cache (`LIGHT_BUILDER_COMPILES_NOTHING`); 0 warns nobody. To change it: `make tiers SET=builder-mem-gib=<n>
  REASON="<why>"`, read at the next sample.
- `tree_sum_judged`: what is held to the cap is the sum over the processes whose working directory is in the tree, each shared
  page split among the processes that map it. It is sampled about every 10 s and kept.
- `endless_capture_refused`: a builder's `script` or `claude attach` is refused unless its command bounds it three ways: a `timeout`; a
  limit on what it writes (`script -o <size>`, `/dev/null`, `| head -c <size>`); and an input that ends, so never `/dev/zero`, `yes` or their
  like. The refusal names a bounded form of each program. Escape: `BUILDER_CONFINE_OK="<reason>"` in the command.

The warning has no escape, since it refuses nothing.
