## A README reached through a directory (S1466)

- **Weighed**: a further attempt after 451 T67, 524 T43 and 524 T88, not enough because each read the names in a call better, and a
  directory's name is no README's. For `readme_refused`, what tells the READMEs of a directory a call names: the disk walked, with a list of the directories
  of builds and packages to pass over, or git asked (`git ls-files`); and the directory's removal alone, or each call that reaches a file
  so, a glob and a copy into a directory with it.
- **Taken**: git asked, and each such call. Git knows what is the project's: it leaves out what it ignores and what another checkout
  holds, and reads its own pathspecs. A whole checkout removed or moved passes, since a session clears its own work trees; the main one does not.
- **Rejected**: the disk walked: a build directory is large, and each kind of package directory would have to be listed. A copy
  whose source is a variable (`cp $F docs/`) refused unseen: its name is not known before the call runs, and most such files are no README.
- **Reopens**: a README of the tree lost by a call the guard passed, or a removal refused for a README that is not the GM's.

## 2026-12-28: a script's README told after it (S2063)

- **Weighed**: a further attempt after 451 T67, 524 T43, 524 T88 and S1466, not enough because each read the words of a command better, and a name built from variables
  (`'READ' + 'ME'`) is in none of them. One more form read, or the look after the command that S1399 gave the guard files.
- **Taken**: the second, `script_judged_after`, by one look the three guards share. What is read beforehand stays before it, since that
  stops the write.
- **Rejected**: one more form: a shell script file is not read at all, and the ways to build a name have no end. A look by a pathspec that finds
  a README in any case: 0.79 processor seconds a time against 0.71 for the whole tree (measured 2026-12-28).
- **Reopens**: a README of the tree changed by a script and not told; or one told of that the command did not write.

## What an option of a file tool takes (S2074)

- **Weighed**: a further attempt after 451 T67, 451 T79, 451 T295, 524 T88 and S1466, not enough because each taught the walk the forms
  seen until then, and none asked what the options of the tools it reads take. The README guard's own reading of `-t` (S1466) kept
  beside the walk's, or one reader; and that reader for the copying tools alone, or for each tool whose files the walk names.
- **Taken**: one table of the options that take a value, for each such tool, and one reader. For `destination_judged`,
  `cp -t /tmp docs/README.md` writes `/tmp` and passes, `cp -t docs /tmp/README.md` writes in `docs` and is refused, `mkdir -m 755 d`
  writes no `755`, and `sed -i -f prog README.md` writes the README, which the walk had missed. Over the week's 37,400 different
  commands that hold such a tool the reading changed for 15, each wrong before and right now.
- **Rejected**: two readers: they disagreed, and the guard's took the `t` of `install -ostaff` for the option. The copying tools alone:
  the plan review found `mkdir -m 755`, `touch --date` and `truncate --size` misread the same way.
- **Reopens**: a command judged by a word that is an option's value, or a README of the tree written by a file tool the guard passed.

## A README among files no word of the call names (S2075)

- **Weighed**: a further attempt after S1466, not enough because it judged a copy by the names in the call and read no `find` or `rsync --delete`. For
  `readme_refused`, the patterns of `find` and `rsync` read by the guard, or the tool asked itself in a form that changes nothing; and
  each copy of a directory into the tree refused, or the source read for a README.
- **Taken**: the tool asked, and the source read. `rsync -n` names what it would send and delete. `find` runs with each deletion put down
  to a print and every other action left out, and only where git lists a README below the place it starts from. A README git ignores
  where it lands passes, as one git ignores does in a removal.
- **Rejected**: the patterns read by the guard: `find`'s expressions and `rsync`'s filters are each a language of their own, and a part
  misread is a README lost or good work refused. Each copied directory refused: sessions copy directories daily, and hardly any holds a README.
  A merge, a patch, a stash and an unpacked archive mended here too: each is asked in its own way, filed as S2405.
- **Reopens**: a README of the tree lost by a call the guard passed, or a call held for seconds by the search or the dry run.

## A README that a merge, a patch or a stash brings (S2090)

- **Weighed**: a further attempt after 451 T67, 524 T43, 524 T88, S1466, S2063, S2074 and S2075, not enough because each read the files a call names or the disk holds, and here git alone
  knows them. For `readme_refused`, a merge refused wherever it changes a README, or only for the commits no integration branch holds; and
  a source git cannot name yet refused where the tree holds a README, or let through.
- **Taken**: the second of each. The GM's README reaches a session's tree by a merge of `develop` or `staging`, and must. `git log` names
  the files of the other commits, `git apply --numstat` a patch's and `git stash show` a stash's. A patch that git cannot read beforehand is
  looked at after the command (`script_judged_after`); a stash, a pick or a merge is not, since the look would take the GM's own text, put back or brought, for the session's.
- **Rejected**: every such merge refused: it stops the daily merge of `staging` once the GM adds a README. An unknown source refused, as the
  source-block guard does: it would stop each merge of a branch a variable names.
- **Reopens**: a README of the tree lost or brought by a git call the guard passed, or a merge refused for a README of the GM's.

## A README that a command a Python program runs writes (S2807)

- **Weighed**: a further attempt after 451 T67, 524 T88, S1466, S2063, S2074, S2075 and S2090, not enough because of a plain bug: the guard judged the files a
  program's code writes and not the commands it runs. For `destination_judged`, a list of the writing calls read in the program, or each
  command handed to the judging the shell's own get.
- **Taken**: the second: `tree::program::commands`, as the make-only guard reads it (S2801).
- **Rejected**: a list of calls: it would teach the walk again, form by form.
- **Reopens**: a README of the tree written by a command a Python program runs that the guard passed.

## A README that a Perl, Ruby or Node program, or a command it runs, writes (S2812)

- **Weighed**: a further attempt after 451 T67, 451 T79, 523 T87, 524 T43, 524 T88, S1466, S2063, S2074, S2075, S2090 and S2807, not enough because of a plain bug: S2807 read the commands of Python
  programs alone. For `destination_judged`, a reader of commands for each language, or each program rewritten in Python's spelling
  for the one reader; and the program placed by a walk of its own, or by the walk that places a Python program.
- **Taken**: the second of each (`make_only_hooks/runs.rs`): a Python stand-in takes the program's place in the command, so a `cd` before it counts
  and a program that is only a commit message's text is none. The make-only guard shares the reading, so a guard file written so is refused too.
  A file the program writes, moves or removes itself is read as the shell's line that does the same (`tee f`, `: > f`), which is what S2814 asks.
- **Rejected**: a reader for each language: three more to teach each form. A function's parameter and a path object's method are not
  read; what they change is told after the command (`script_judged_after`).
- **Reopens**: a README of the tree written by such a program that the guard passed, or a program refused for a command or a write it does not make.

## A README is asked of at the commit and the hand-in, and no longer at every call (2026-12-31, S3446, `readme_refused`)

- **Weighed**: a further attempt after 451 T67, 524 T43, 524 T88, S1466, S2063, S2074, S2075, S2090, S2807 and S2812, not enough because a case was left: each taught the guard
  one more way a command writes a file, and S2405 and S2439 were the next two. Its cost besides: 288.8 minutes of calls in four days, 36.0 of them on
  2026-12-31, for 4 refusals, one of a README that would have been committed. **The cause**: the question was asked of what a call says, where a
  README matters to the project once it is committed.
- **Taken**: git's `commit-msg` hook and the hand-in ask the commit's own files. `readme_refused` and `gm_delegated_escape` are reworded; `tree_bounds`,
  `destination_judged`, `unresolved_refused` and `script_judged_after`, which said how a call is judged, are taken out with the guard. The
  three readers of what a call reaches through a directory stay, for the make-only guard (`rust/guard/command_rules/src/guards/reached/`).
- **Rejected**: `pre-commit`, which cannot read the message, so the GM's words would stand in no record. The guard made cheaper: S3051 did, and 36.0
  minutes stayed. A check at the promotion: the builder who could take the README out is gone by then.
- **Measurements**: `measurements/2026-12-31/s3446-where-asked/results.md`.
- **Reopens**: a README that a session wrote found on `develop` with no `README_OK:` line; or one of the GM's lost uncommitted to a session's command.
