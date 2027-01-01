# `rust/gate/crates/wait_reply/` - the wait for an agent's reply

A crate of its own because it changes more often than `reviews`, on which it builds; only `lane_dispatch` and the reviews' program build on it.
Paths are under `src/`.

| file | look here when |
|---|---|
| `wait_reply.rs` | `make wait-reply FORM=`: the forms and the line each reply opens with; `PRIOR=`, an agent resumed; `FORM=workflow`, a workflow's result |
