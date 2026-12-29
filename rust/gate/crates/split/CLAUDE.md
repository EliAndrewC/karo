# `split` - the factory told apart from the map project

`make split-count` (F532): which side each tracked file is on, by the lists of `.settings/split/`. Under `src/`:

| file | look here when |
|---|---|
| `sides.rs` | how a side is found from the lists, and what a list is refused for |
| `tasks.rs` | which side a task and its own file are on |
| `ties.rs` | what a tie between the two sides is, of six kinds, and what a line of a file is asked |
| `ties/words.rs`, `ties/paths.rs` | which words of a line are the map project's, by `words.json`; which side a path in it is on |
| `ties/code.rs`, `ties/modules.rs` | what a Rust file declares, brings in and names; which file each path in the code leads to, through re-exports |
| `ties/single.rs` | where factory code takes it that there is one project: `TIES=one-project` |
| `ties/place.rs` | whether a tie stands in code, a comment, a test or a record of work done, or in what the count excepts: a name of the code's own, or a message |
| `count.rs`, `count/tied.rs` | what `make split-count` counts and prints; its table of ties |
| `rename.rs`, `rename/names.rs`, `rename/live.rs` | `make split-rename`: `karo` and `karo` renamed in a tree for the move; what a name becomes; the folders and refs of a `.git` or a cache |
| `taken.rs`, `taken/list.rs` | `make split-names`: the project's names taken out of the Rust code, by `renames.toml`; what it prints and why a name is left |
| `taken/code.rs` | a Rust file's tokens, its constants, and what a string stands in, on which hangs whether a call can take its place |
| `taken/change.rs` | the edits: a string made a call, a constant made when it is first asked for, each use of it |
| `source.rs` | the files read from a work tree |
