# Do the sixteen lints left by S3321 judge only style, and which of them does a machine fix mend? (S3329)

2026-12-31. **Answer**: all sixteen judge only how code is written, and `clippy --fix` mends fifteen of them; `wrong_self_convention` is left to a builder.

**The groups** (`clippy-driver -W help`, clippy 0.1.87). None of the sixteen is in correctness, suspicious or perf.

| group | lints |
|---|---|
| style | `needless_borrow`, `redundant_closure`, `comparison_to_empty`, `manual_ok_or`, `unnecessary_map_or`, `wrong_self_convention`, `new_without_default`, `manual_range_contains` |
| complexity | `explicit_auto_deref`, `useless_format` |
| pedantic | `uninlined_format_args`, `if_not_else`, `inconsistent_struct_constructor`, `elidable_lifetime_names`, `semicolon_if_nothing_returned`, `unnecessary_literal_bound` |

**The machine fix.** `cases.rs.txt` holds one case or more of each. It was linted as a crate of one file outside the repository, with both of clippy's sets
denied, by `cargo clippy`, then `cargo clippy --fix`, then `cargo clippy` again. All sixteen were named before. After the fix one was left,
`wrong_self_convention`: its mend is another name or another `self`. With the sixteen allowed none was named, and a `cast_possible_truncation` added
to the file still was. One case each: that the fix mends every form of a lint was not tried.

**What they cost.** The event logs since 2026-12-24 hold 199 findings of the sixteen in red lint runs, of 1,648 that S3321 left. A finding met by three runs
counts three times. The logs name no lint after a `make lint-fix`, so what it left in real work could not be counted.
`make look-script SCRIPT=docs/process/RUST_BUILD_SETTINGS/measurements/2026-12-31/s3321-style-lints/style.sh ARGS=<since>` reads its list from `rust/Cargo.toml`,
so it now counts all 45 lints: 2,169 since 2026-12-24 and 1,067 since 2026-12-31, against 1,449 and 968 of every other lint; 0 of 24 tables apart.

**Not looked at**: the tree's own crates were not linted.
