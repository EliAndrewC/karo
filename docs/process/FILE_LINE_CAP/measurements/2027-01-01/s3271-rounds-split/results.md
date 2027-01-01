# The split of check_rounds' rounds.rs, before and after (2027-01-01, S3271)

Method: `wc -l` of each file; `make look-script SCRIPT=<this folder>/rounds-split.sh ARGS=2026-12-31`; the lines of the three files,
sorted, less blank, `use` and `mod` lines, beside the old file's by `diff`.

- `rounds.rs` 1,018 lines before; after: `rounds.rs` 690, `rounds/returned.rs` 201, `rounds/wave.rs` 157 (before the hand-in's format).
- Tests in the crate: 169 before, 169 after. Files of the crate past the bar: 1 before, 0 after. Commits on the new parts: 0.
- The `diff` shows paths one `super::` deeper, `pub(super)` on `returned_edits`, and the two headers; no other line differs.
