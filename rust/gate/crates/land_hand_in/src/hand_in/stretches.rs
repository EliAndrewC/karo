// The stretches of a hand-in that no step holds, each written as a part of the step beside it (`phase.rs` of the landing's crate).
// PROCESS: GATE_TIME_ATTRIBUTED.parts_with_total

use std::path::Path;
use std::time::SystemTime;

use karo_gate_task_brief::builder_done::Found;

use super::log_feature;

// The line of a stretch no step holds, `name` a part of the step it goes with.
pub(super) fn part(f: &Found, name: &str, span: (SystemTime, SystemTime)) {
    let root = karo_text::env::Rooted::process(f.tree());
    let feature = log_feature(f.tree(), f.feature());
    let line = crate::phase::Line {
        name: name.to_owned(),
        span,
        cpu: karo_os::cpu::since(span.0),
        wrote: None,
        code: 0,
    };
    crate::phase::hand_in_spans(&root, (&feature, f.tasks()), vec![line]);
}

// `found:make`: from the start of the make that asked the hand-in to `began`, when this program read its arguments.
pub(super) fn make_read(f: &Found, began: SystemTime) {
    let (proc, own) = (Path::new("/proc"), std::process::id());
    let first = karo_base::make::outermost(proc, own).unwrap_or(own);
    if let Some(made) =
        karo_event_log::guards::event_log_hooks::steps::began_above(proc, own, first)
    {
        part(f, "found:make", (made.min(began), began));
    }
}
