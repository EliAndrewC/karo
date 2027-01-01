A filing lays its tree's own commits on `staging`'s tip one by one, and merges only a tree that merged `staging` itself

It covers every filing of a tree's commits onto `staging`: `make file-staged`, with `COMMITTED=1` too, the pages tree's at its queue's end,
and the filing of a held tree's commit. A builder's hand-in and the promotion's own merges are not filings.

- `own_commits_replayed`: where the tree's HEAD does not hold `staging`'s tip, each commit of its own is picked onto the tip in order, its
  merges and the commits of `origin/main` and `develop` left out. A HEAD whose first-parent line runs through the tip is taken as it
  stands. A pick that neither the carry's rules nor `old_copy_gives_way` settles stops the filing, `staging` unmoved. Instead: merge `staging` in the tree by hand, settle it and file again; for a path of a feature's `archive/`, run
  `make archive-split F=<feature>` and file again.
- `held_commit_skipped`: a commit whose change `staging` holds already is not laid again: the same patch, a pick that comes out empty, or
  a task filing whose boxes stand there by id and words and whose plan lines stand there too. A box with other words is replayed.
- `own_merge_taken`: a tree that merged `staging` in itself is filed by one merge, `staging`'s tip its first parent: at once where that
  merge holds the tip, and otherwise only where the replay stops, git's merge of the two is clean and the tree holds no commit of
  `develop` or `origin/main` that `staging` lacks.
- `end_verified`: `staging` moves only onto a replay whose end is its own line on the tip, no merge in it, nothing left changed, and each
  file outside `specs/` that the tree's commits alone changed as the tree has it. Otherwise the filing says what fails and files nothing.
  Instead: file again where another writer was in the scratch tree; for a dropped change, merge `staging` in the tree by hand and file
  that.
- `moved_by_one_checkout`: the filing works in a scratch tree. Its own tree is never merged or reset. It is moved by one plain checkout onto
  the new tip, or, where a directory was held back, onto one commit there that holds what was held and names the commits that made it; and
  only where its HEAD stands where the filing read it and no uncommitted work is in the way. Otherwise it stays, and the reply says why and
  what comes next. The pages tree is moved over uncommitted edits too.
- `old_copy_gives_way`: where every text that stops a replay is one `staging` held already and has changed since, `staging`'s side is kept,
  the tree's other changes are filed as one commit, and the reply names the files. The open file of a task closed or moved on `staging` is
  taken out of every filing, a hand merge's too. Any other text still stops it.
- `filed_by_own_door`: a kind of tree with a filing command of its own is filed by that command alone, and the command takes no other
  tree; each refusal names the right one. Instead: run the one it names.
- `not_under_a_session`: a tree whose filing moves it is not filed by hand while sessions started one after another by a runner work in it;
  the runner files it when they have ended. Instead: wait for that end.
- `held_place_by_ref`: where a feature directory was held back, the ref `refs/worktree/karo-file-staged-kept` names the tree's place: the
  commit it was moved to, or, where it stays (a builder's handout files it so), its commit merged with the new tip. The next filing files HEAD merged with it, or HEAD alone where the two conflict,
  and a filing that holds nothing back drops it. One whose every change is held back leaves it as it stands.

No escape opens any of these.
