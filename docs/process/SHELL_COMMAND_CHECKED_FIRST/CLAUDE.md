A Bash command that cannot work, or that parses into something its writer did not mean, is refused before it runs

**Refused** by `shell-check-hooks` before the command runs. The rules are asked in this order and the first one broken answers:

- `parse`: the command does not parse under `bash -O extglob -n`. Instead: fix the quoting the parser's message names; put a
  message or a document in a quoted heredoc (`<<'EOF'`).
- `executing_backtick`: a backtick span bash would run, in double quotes, bare, or in an unquoted heredoc's body. Instead: single
  quotes or a quoted heredoc for a code span, `$(...)` for a substitution.
- `commit_dash_m`: a `git commit` with a `-m` message that holds a double quote or a newline or is built of several quoted pieces,
  or with two `-m` or more. Instead: `git commit -F - <<'EOF'`.
- `coauthor_address`: a commit whose co-author trailer has an address other than `noreply@anthropic.com`, given by `-m`, `-F -`,
  `-F <file>` or `--trailer`. Instead: that address; other trailers pass.
- `cut_conflict`: a `git merge`, `cherry-pick` or `revert` piped into `head`, `tail` or `grep`. Instead: run it unpiped or into a
  log file, then `git diff --name-only --diff-filter=U`; with that check after it in the same command, the pipe passes.
- `heredoc_prompt`: a command that holds `$$(`, `$${` or `$$[` anywhere: in a heredoc, in quotes, in a comment. Instead: `$$''(` in single quotes;
  `\$\$(` in double quotes or in a pattern of `grep` or `sed` (`\$\$\(` with `-E` or `-P`); for a heredoc, write the file with the Write or Edit tool and run it
  in a command of its own. Also, outside a heredoc, a `{` in an expansion's default (`${n:-{}}`; instead `[ -n "$n" ] || n='{}'`) and a `$`
  that ends a line continued by `\` (instead: one line, or a file).
- `rm_prompt`: an `rm` or `rmdir` whose target is `$v/` and then a `*`, `?`, `[`, `{` or `$`; is `*` or `./*`; or is `<folder>/*` after a
  `cd`. Instead: `${v:?}/...`; the folder's full path before the `*`.
- `sed_address`: a `sed -i` whose script opens on a variable or a `$(...)` that may be empty. Instead: `${n:?}`, a substitution's
  result assigned to `n` first.
- `whole_disk`: a `find`, `bfs`, `du`, recursive `grep` or `rg` over `/`, or over `.` after a `cd /`, and a `pkill -f` of a `find`.
  A `find /` followed by its tests is not refused but searches the folders of the state files, scratch and builds alone, 4 levels deep
  (`DEEP`), and a notice says so and that nothing found there proves nothing of the rest. Instead of the others: search the folder that
  holds the file, or `/` to a depth of 2 with `find` or `rg`; list the walks with
  `pgrep -af '^bfs '` and `kill` your own. One that runs all the same, begun where no hook is or in a script, is ended by the memory
  sampler at `SEARCH_S` (60 s), unless the call's command carries the escape.
- `ended_call`: what an agent's Bash call left running when the call, or its Claude Code, ended is ended by the memory sampler at `LEFT_S`
  (10 minutes old), with what it started. Instead: `setsid` and a log of its own for what is to outlive its call.
- `whole_history`: a `git log` with `-S` or `-G` over no path or over the whole tree, in a tree whose `Makefile` has `word-origin`.
  Instead: the `make word-origin WORD="<the word>"` the refusal prints, or the search with a path.
- `long_repeat`: a `grep`, `grep -E` or `egrep`, by `xargs` or `find -exec` too, whose pattern repeats a part more than `MOST` (200) times, as `.{0,2600}` does.
  Instead: the same command with `-P`, which the refusal prints, a basic pattern's brackets rewritten for it. `grep -P`, `grep -F` and `rg` pass. A
  grep the guard cannot see into (in a script, or its pattern in a variable) is under the bound of `MEMORY_BOUGHT_WITH_TIME`'s `call_bounded`.

**Rewritten**, not refused:

- `message_moved`: a command `commit_dash_m` holds, whose messages can be moved exactly, runs with them in a quoted `-F -` heredoc,
  and a notice says so.

**Passed**:

- `escape`: `<command>  # SHELL_CHECK_OK: <reason>` passes a command that is right as written, whichever rule holds it; not of use
  for `heredoc_prompt` and `rm_prompt`, whose commands would stop on the prompt.
