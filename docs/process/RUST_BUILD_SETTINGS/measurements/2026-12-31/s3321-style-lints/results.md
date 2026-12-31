# How much of the lint's work was style, and do the sites' exceptions still hold? (S3321)

2026-12-31. **Answer**: over half of the lint's findings were of the 29 style lints allowed here, and no exception at a site has to go.

| red `lint` lines of the event logs | findings of the 29 | of every other clippy lint |
|---|---|---|
| since 2026-12-31T00:00Z | 1,055 | 980 |
| since 2026-12-24T00:00Z | 1,970 | 1,648 |

Each run's findings are counted, so a finding met by three runs counts three times. Most of the 31st are the practice run of 534 T04. The count
is `make look-script SCRIPT=<this folder>/style.sh ARGS=<since>`, which also compares the 24 lint tables of the guard's crates with the
workspace's: none is apart.

**The exceptions at sites.** An `#[expect(...)]` that nothing fulfills is an error under `-D warnings`. `expects.rs.txt` is a crate of one
file, linted by `cargo clippy -- -D warnings` (clippy 0.1.87) with a lint table that denies both sets and allows the 29. It holds one
`#[expect]` on a real case of each of the eight kinds the tree's sites name (`needless_pass_by_value`, `struct_excessive_bools`, `wildcard_imports`,
`struct_field_names`, `many_single_char_names`, `implicit_hasher`, `format_collect`, `naive_bytecount`), and one of `match_bool` on a
function with no such case. Only the last was an error. The attribute sets the lint's level at its site over the table's, so the lint still
runs there and the expectation is met. The same file has a function that takes a `String` it only reads, unmarked: it was not named.

**A kept lint still refuses.** `kept.rs.txt`, linted the same way with the same table, was red on `float_cmp`, `cast_possible_truncation`,
`unnecessary_wraps` and `double_ended_iterator_last`, and not on its `needless_pass_by_value`. Its public method that never reads `self`
was not named: why was not looked into.

**Not looked at**: the tree's own crates were not linted, and the other kept lints were not tried.
