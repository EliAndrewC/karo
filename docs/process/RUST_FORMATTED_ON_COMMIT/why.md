The hook is for the GM's ask that the formatter run on every commit with nothing to remember, and for a commit made by hand, which
no make target formats; it is not for lane time.

- **`staged_formatted`: the commit is the one step every change passes.** The edition comes from the nearest `Cargo.toml` above the
  file that holds a `[package]`; one that names no edition is 2015, cargo's default. An edition that is no literal is
  one the manifest mentions but does not give as `edition = "<n>"`, such as one inherited by `edition.workspace = true`; the hook
  leaves that crate's files as staged. Why it does not resolve such an edition is unexplained: the sources give no reason.
  A `.rs` file with no such manifest above it (a measurement's loose file, `rust/parked/`) is owned by no crate and left; the
  sources give no reason for that boundary.
  The rustfmt is the one installed in the account's `~/.cargo/bin`, and the PATH's only where there is none: neither the agents'
  shells nor the lane's processes hold that directory on their PATH. The account's home is read from its passwd entry, and
  rustfmt is run with it as `HOME`, since a caller may have set `HOME` elsewhere and the installed rustfmt finds its toolchain there.
  The rule reaches a commit only where git runs a pre-commit hook: `git commit`, its `--amend`, and the commit that ends a
  conflicted merge or pick. Git runs none for a clean `git merge`, `git cherry-pick` or `git revert`, nor for `git commit-tree`, by
  which the lane's tools make some of their commits. The hand-in of a repair to `main` or of a revert is one, and runs the hook itself,
  since no check formats its code before. For the rest the limit is git's, and `gate_check_kept` is what stands behind it.
- **`once_at_commit`: a format before each check is work that the next edit undoes.** The GM, 2026-12-29: "formatting should not be run every time
  we make a change. It should be run once at the end". A question that writes nothing, asked in every run in its place, was no answer to that. The GM,
  2026-12-30: "It seems to have run ~10 times for a single task instead of only 1 time when the task is handed in." So nothing of the format is asked
  before the hand-in:
  - A file that does not parse is the compile's red.
  - An assert's message on a line of its own (`COVERAGE_FLOOR_FULL.unrun_message_named`) is mended by the hand-in, in code whose tests are
    already green: words go into a comment, or a condition is bound to a local at the same place, and promotion tests each changed crate whole.
    One it cannot mend refuses the hand-in, and that builder checks the crate again: 4 of 20 red runs held one (measured 2026-12-30).
  - The hand-in asks the tree's own launcher for the build there is. Where that cannot answer, the hook formats, and nothing is mended.
  - The hand-in's green is confirmed before the format. A refusal after it asks again only for the crates edited since.
  - A repair's hand-in formats by the hook alone: its builder's `make crate-checks` has formatted, mended and measured coverage.
- **`known_text_skipped`: rustfmt's answer for that text is already known.** `make format FILE=` keeps a hash of each text that rustfmt
  left unchanged, in `karo-cache/formatted-texts` under the common git directory, over all that decides rustfmt's answer. A hand-in asks it of
  each file of its commit, so a later commit of the same text, the lane's say, finds it there. The hook makes the hash itself, in shell, because a commit must not wait for a gate program to
  be built; a test in `rust/gate/crates/rustc` runs the hook on what the gate kept, so the two cannot part unnoticed. A text whose
  hash cannot be made is only formatted.
- **`staged_text_only`: rustfmt given a path rewrites more than that file.** It follows the file's `mod` declarations into files the
  commit does not hold, so the text goes to its standard input instead, from the file's own directory, as `make format FILE=` sends it.
  The staged text is what is read because the commit holds that and not the working file. The working file is formatted as well, so
  that it does not read as an unstaged formatting change after the commit.
- **`never_refuses`: the commits it keeps going are made by tools as well as by hand.** The lane and `make file-staged` commit with
  `git commit` too, and a file left unformatted is left to `gate_check_kept`. The price is that a skip is easily missed: the hook
  says so on standard error alone, and a hand-in prints a commit's words only where the commit fails.
- **`set_in_every_tree`: a git hook runs only where the config names it.** Git reads a relative `core.hooksPath` against each worktree's
  own top, so one line in the common config reaches a builder's tree, the session's and the lane's, and a branch that changes the hook
  runs its own version. Two places set it because a pool may stand in a container whose setup never ran. Each writes only where the
  value differs; a write that fails at a handout is left to the next handout.
- **`gate_check_kept`: a hook can be skipped, and the gate cannot.** `--no-verify` or a tree without the setting commits unformatted
  text, as the carry's copies of a commit do, and the gate is where every change meets one check. It reads whole crates, whoever
  wrote them, but for those of `rust/building_maps` and `rust/phases` while the switch `map-work` is off. Those two
  hold map code alone, and the GM asked for the mapping code's compilation, tests and static checks to be off while the process
  work runs, so every Rust check leaves them out, the format's among them (`.settings/switches.toml`). Its price is
  19.2 s a gate run (the mean of 160 runs, measured).
