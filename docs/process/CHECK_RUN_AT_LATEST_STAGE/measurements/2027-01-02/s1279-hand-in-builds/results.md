# What a hand-in has compiled, and what its launcher does with no build to run (S1279, 2027-01-02)

`looks.py`, beside this page, counts the compiles that the event log holds inside `make builder-done`.
Again: `make look-script SCRIPT=docs/process/CHECK_RUN_AT_LATEST_STAGE/measurements/2027-01-02/s1279-hand-in-builds/looks.py ARGS="2026-12-23T20:00:00Z"`.

| from | to | what it printed |
|---|---|---|
| 2026-12-23T00:00Z | 2026-12-23T20:00Z, about when 516 T01 landed | builds inside a hand-in: 99 hand-ins of a hundred ended in an error: 8.9 hand-ins: 358 |
| 2026-12-23T20:00Z | 2027-01-02, when this was written | builds inside a hand-in: 0 hand-ins of a hundred ended in an error: 3.0 hand-ins: 5527 |

The launcher was run in tree b6 with an empty tool store, an empty target and a stand-in for cargo that logs its words, by
`KARO_TOOLS_DIR`, `KARO_GATE_TARGET` and `KARO_GATE_CARGO`:

| the call | `KARO_GATE_AS_BUILT=1` | with `KARO_GATE_NO_BUILD=1` too |
|---|---|---|
| `check process-idents --refresh-work` | started cargo on `karo-gate-checks` | refused, no cargo |
| `rust format --file` | started cargo on `karo-rust` | refused, no cargo |
