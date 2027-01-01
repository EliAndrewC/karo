## Dead links repointed, and a check for the next (2026-12-08, 484 T24)

- **Weighed**: the dead links found by hand in 484 T13 repointed alone, or with a check that flags the next one.
- **Rejected**: the repointing alone: the reason is in no source; the task asked for both.
- **Taken**: `relative_link_checked`, over `docs/` and `pool/`; six links were repointed (commit 1daf3a2d01).
- **Reopens**: a dead link found by hand where the scan does not look.

## Asked once a landing (2026-12-24, 491 T30)

- **Weighed**: the rule kept as a unit test of its crate, or run as a scan of `make static`.
- **Rejected**: the unit test: it read every page, in an unoptimized build, at each builder's run of the crate (491 T30's plan section).
  All the tests that read the whole repository were put at 132 minutes a day (491 T30's line, an estimate).
- **Taken**: a scan, once a landing, in the optimized build.
- **Reopens**: more than 5% of the last 200 landed tasks refused at the landing for a dead link (a GUESS). A refusal names no task, so
  the share is a bound: each refusal in the window's span is taken as a task of its own.

## An ident of its own (2026-12-25, 528 T88)

- **Weighed**: which decision owns the rule: `DOCS_IN_ONE_TREE_BY_KIND`, `RESEARCH_POINTER_NAMES_FRAGMENT`, or an ident of its own.
- **Rejected**: `DOCS_IN_ONE_TREE_BY_KIND`: it says where a document stands. A link must resolve wherever its page stands.
- **Rejected**: `RESEARCH_POINTER_NAMES_FRAGMENT`: it says which file a pointer to the research names, in every kind of file, and its
  check looks up that record's questions and sections, not a link's path.
- **Taken**: this ident, its rule as the code has it; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T07-31-32Z/` - 623 relative links under `docs/` and `pool/`, none dead; 134 dead of 1,577 under
    `specs/`, and none in the other folders.
- **Reopens**: a rule on a document's links that this card does not hold.

## A page in a hidden folder is not read (2026-12-31, S3279, `relative_link_checked`)

- **Weighed**: a first attempt at this trouble; no earlier entry is of a page that git ignores. **The cause**: `files_under` lists every
  folder on disk, so `scan` of `md_links.rs` read the four `.roll-*` folders that old map rolls left under `/diagram/pool/hamlets/`.
- **Taken**: `in_hidden_dir` leaves out a page in a hidden folder below one of the trees. A tree whose own name is hidden (`.settings`)
  and a hidden file are still read. No tracked page stands in such a folder.
- **Rejected**: asking git which files are tracked: a new page not yet added would go unread, and the scan would need a repository.
- **Rejected**: `files_under` itself changed: its other callers read only `rust/` and `scripts/`, where no such leftover was seen.
- **Rejected**: the four leftovers deleted alone: the next one would turn the scan red again.
- **Measurements**: `measurements/2026-12-31/s3279-hidden-folders/results.md`.
- **Reopens**: a tracked page in a hidden folder below one of the trees, or a red on an ignored page in a folder that is not hidden.

## The links of four saved prompts repointed (2027-01-01, S3435, `relative_link_checked`)

- **Weighed**: a further attempt after 484 T24, not enough because other: it repointed the dead links of its day. **The cause**: a page of
  `docs/process/question-lists/` was copied into four saved prompts of a measurement with its link as it stood, and the scan is asked at
  validation, not of the builder who saved them.
- **Taken**: `relative_link_checked` as it stands: each link leads to `question-lists/speed-ups.md`, and the measurement's `results.md` says
  that it was changed afterwards.
- **Rejected**: saved measurements left out of the scan: a reader follows their links too, and only these four were dead.
- **Rejected**: the scan asked of each builder: S2642 and S2290 refused that for its neighbors, since such a red stops no other work.
- **Measurements**: `measurements/s3435-look.sh`.
- **Reopens**: a saved copy of a page red again for the link it was copied with.
