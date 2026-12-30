# S3147: builders who `tail` a history page though told where to write

PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.earlier_attempts_printed

Measured 2026-12-30: `python3 -I tails.py 2026-12-29T22:00Z 2026-12-31T00:00Z`, over the builder transcripts of the `b*` and `light*` trees.

- Shown the places and no form of an entry: 67 finished builders; 42 of them (63%) then ran `tail` on a history page, 85 calls.
- Shown the form: none yet, this change being what shows it.

Counted: a `tail` run through Bash that names the page in its own words, after the places were first printed. Not counted: a page read by `cat`,
`sed` or the Read tool, or named through a variable. Why each ran it is not read from the transcripts: S3144 (`BUILDER_CONTEXT_CAP`,
`measurements/2026-12-30/s3144-history-reads/results.md`) takes a `tail` for a look at the last entry's form.
