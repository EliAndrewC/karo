// What a task's hand-in built with it, ticked after it. The hand-ins of a task, the host, may have carried others under `make builder-done
// ALSO=` (`karo_gate_plan::plan::carried`, the pool log's `done` lines); `make tick` of the host ticks each still open after it, as built
// inside it. A procedure task's hand-in leaves its own box open for its close-out, and what it built with it waits for that tick (the land
// crate's `hand_in/own_tick.rs`'s `waiting`). They go after the host because a task built inside another is refused until its host is
// ticked. Where the host is a procedure task, their tick also asks the host's close-out row, which by then stands.
// PROCESS: TASK_TICK_BRANCH.tick_in_hand_in

use super::refusal::Ask;
use crate::Reply;
use std::fmt::Write as _;

// `said`, the host's own tick as `ask` asked it (passed through untouched where it refused), with each open task its
// hand-ins carried ticked after it under its note: their words appended, the first refusal ending it with its words and exit 2.
pub(super) fn after(ask: &Ask, said: Reply) -> Reply {
    let (dir, host, note) = (ask.dir, ask.task, ask.note);
    if said.code != 0 {
        return said;
    }
    let mut out = said;
    for task in karo_gate_plan::plan::carried(dir, host) {
        let text = karo_records::features::tasks::all_text(dir).unwrap_or_default();
        if karo_records::features::tasks::archived(&text, &task) {
            continue;
        }
        let why = format!(
            "built in full by {host}'s hand-in (make builder-done ALSO=), ticked after it: {note}"
        );
        let mut own = Ask::with_env(ask.root, dir, &task, &why, ask.env);
        own.lookups = ask.lookups;
        let got = super::tick(&own, false, false);
        out.stdout.push_str(&got.stdout);
        out.stderr.push_str(&got.stderr);
        if got.code != 0 {
            let _ = writeln!(
                out.stderr,
                "tick: {host} stands ticked; {task}, built by its hand-in, was refused - answer it, then make tick T={task}"
            );
            out.code = got.code;
            return out;
        }
    }
    out
}
