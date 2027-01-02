# `rustc` - the Rust crates' checks

`karo-gate rust <command>`, run by its own program `karo-rust`: what `make rust-test`, `make static`'s Rust half, `make lint-fix`,
`make format` and the compiling steps of `make builder-checks` run.

| open (under `src/`) | when |
|---|---|
| `rustc/words.rs` | a command or a flag: what each takes |
| `rustc.rs` | the run itself: which crates, the lint, format, test and dead checks in turn |
| `rustc/once.rs`, `kept/joined.rs` | which builds a run makes, joined or in turn, and that it waits for a compiler once (`slot/stay.rs`) |
| `rustc/waiting.rs` | a crate not built because a library below it did not compile |
| `rustc/said.rs` | what a run says of each crate, and the answer that closes it in the one form of every project's checks (`karo_project`'s `answer.rs`) |
| `rustc/untested.rs` | a run refused for code that none of its crates holds, or of a kind the project's `build.toml` does not know |
| `rustc/run.rs`, `side.rs` | how a test program or a cargo call is started; the crates' tests side by side |
| `rustc/kept.rs`, `kept/` | a check that ran again though nothing moved, or did not run when it should: the keys of a kept result (`kept/readers.rs` the tests that read the tree, `kept/run_key.rs` a built binary's, `kept/code.rs` a file less its comments) |
| `rustc/kept/same_code.rs` | a change of comments that a builder's tree compiles, a checkout away and back that any other tree compiles for, or a program in either that is not its sources' |
| `rustc/changed.rs`, `reaching.rs`, `kept/reach.rs`, `kept/reach/` (`named.rs` the name a changed line changes, `said.rs` what a body names, `scope.rs` what a call resolves to), `only.rs` | which crates or tests a change makes run: a changed crate's own (`changed/shift.rs`: what a change of the workspace's manifest or lock reaches), the tests that reach the change, a filter by hand |
| `rustc/standing.rs`, `kept/program.rs` | a promotion's crate tested without a build, only a file its tests read having moved; when its last program stands |
| `rustc/laid_over.rs` | a set of `make agent-model` tried on the tests that read its files, in another tree's programs |
| `rustc/comments.rs`, `light.rs` | a change of comments alone, which compiles nothing; a light tree, where nothing may |
| `rustc/start.rs` | the commit a tree's change is read from |
| `rustc/lint.rs`, `lint/` | the lint's passes; `make lint-fix` and what it rewrites (`fix.rs`, `imports.rs`, `rewrite.rs`, `joined.rs`), and what it undoes of its own writes (`undo.rs`); several at once (`wide.rs`); which crates a fix takes, and its lints side by side (`ahead.rs`) |
| `rustc/fn_length.rs`, `fn_length/split.rs`, `assertline.rs`, `dead.rs` | a function refused as too long; an assert line no passing test reaches; a `pub fn` nothing calls |
| `rustc/fmtfile.rs` | `make format FILE=` or `CRATE=` |
| `rustc/cover.rs`, `cover/past.rs`, `cover/red.rs` | the coverage run, its builds past a crate that does not compile, and which step of it failed |
| `rustc/cover/tries.rs`, `cover/order.rs`, `cover/part.rs` | a held tree's coverage runs: a repeat or a crate out of its order refused, and a task's named tests and its checks' run on the coverage build |
| `rustc/names.rs` | a generic function listed as unrun though a build of it for one type ran: which symbols are one function |
| `rustc/slot.rs`, `slot/` | how many compilers run at once and what waits for what (`slot/policy.rs`, `slot/pool.rs`); why: `docs/process/audits/build-slot.md` |
| `rustc/nice.rs`, `runlock.rs`, `target_lock.rs` | which build gets the processor first; one run at a time in a build directory; a wait on cargo's own lock |
| `rustc/alive.rs`, `drain.rs`, `left.rs`, `failed.rs`, `tmpfs.rs` | a test run that is slow or hangs, whose output pipe stays open, that leaves a process behind; where a red run's output is kept; the tests' `TMPDIR` |
| `rustc/git_starts.rs` | the tests that start the real git counted in a test run; a module with too many red for its builder, said in promotion |
| `rustc/new_slow.rs`, `new_slow/whose.rs`, `lone.rs` | a builder's new or changed test past 10 or 100 ms, named in its own run, and a new one refused, unless a reason or the checklist above it passes it, a signed one too where it is over 3 times the time it expects; whose a test is, by its lines; one test timed alone, the machine's load taken out |
| `rustc/unwired.rs` | a `.rs` file refused because no `mod` line names it, so nothing compiles it; the walk along `mod` lines that names what a `#[path]` leads to |
| `rustc/stale.rs` | a link that fails with `undefined hidden symbol` after a build was cut short |
| `rustc/under_load.rs`, `times.rs` | `make under-load`, a failure reproduced under load; `make test-times`, each test timed |
| `rustc/phase.rs`, `spent.rs`, `why.rs` | the timing lines each step writes to the event log; the processor seconds on them; which crates a compile compiled, and cargo's reason for each |
| `rustc/manifests.rs`, `named.rs`, `held_crates.rs` | the crates listed; `CRATE=` given as a bare name; the crates the project holds left out while their knob is off |
| `rustc/across.rs`, `own_writes.rs` | a pass kept across a batch's fix-up; the checks' own rewrites told to the kept output |
