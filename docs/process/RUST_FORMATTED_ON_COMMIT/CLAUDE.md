Every commit's staged Rust files are formatted as it is made, by a git pre-commit hook no one has to remember

- `staged_formatted`: `git commit` runs `scripts/git-hooks/pre-commit`, which puts each staged `.rs` file that a crate owns through
  rustfmt with that crate's edition, stages the result and names the file. A file no crate owns is left, nothing said.
- `once_at_commit`: a task's code is formatted once, by its hand-in as it commits, which then skips the hook. The hand-in mends an assert's
  message too, and refuses one it cannot mend. `make builder-checks` has no format step, neither a write nor a question. `make format` in a tree a builder holds does nothing and says so, and so does `make static`'s format check there. No escape; instead the hand-in.
- `known_text_skipped`: a staged text that `make format FILE=`, a hand-in's too, keeps as one rustfmt left unchanged is committed as it is, with no
  rustfmt started. The text, the edition, the rustfmt configuration and rustfmt's version must all be the kept one's.
- `staged_text_only`: what is formatted is the staged text, alone: an unstaged edit stays unstaged, and a file's `mod` children
  are untouched. The working file is formatted too.
- `never_refuses`: where rustfmt is neither in the account's `~/.cargo/bin` nor on the PATH, cannot read a file, or the crate's
  edition is no literal, the hook says so on standard error and the commit goes on unformatted. Instead: `make format FILE=<path>`, and commit again.
- `set_in_every_tree`: `core.hooksPath` is the relative `scripts/git-hooks` in the common git config, so each worktree runs its own
  checkout's hook. `scripts/container/setup-dev-env.sh` and each `make builder-tree` handout put it back where it differs.
- `gate_check_kept`: the lane gate's `rust format --check` stays, and refuses an unformatted crate whatever the hook did. No escape;
  instead `make format CRATE=<dir>`.

The `commit-msg` hook beside it, which refuses a README, is `docs/process/README_WRITTEN_BY_GM/`'s. The hook takes no escape token. Git's `git commit --no-verify` skips it: only a hand-in passes it, for its
scratch commit, which it throws away, and for a commit whose files it has already formatted. The gate still judges the commit.
