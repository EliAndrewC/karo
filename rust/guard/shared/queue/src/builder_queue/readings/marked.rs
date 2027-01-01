// THE CHECKLIST HEADINGS OF A FEATURE'S PLAN, by which an open task with no `[perf]` tag is performance work (`perf::performance`): read
// from its whole plan, whose section of an open task is the text of that task's own file, where the feature has no `plan.md` too.
// PROCESS: TASK_IS_ITS_OWN_FILE.line_not_read

use std::path::Path;

use karo_records::features::archive::plan_parts;
use karo_records::features::task_view;

use crate::builder_queue::facts::STAGING;

// The checklist headings of the plan of the feature directory `d`: its `plan.md`, the parts a long one is split into, and its open tasks'
// own files.
//
// # Errors
// A `plan.md` that stands and cannot be read.
pub(super) fn headings(d: &Path) -> Result<String, String> {
    let (clone, _) = karo_records::features::spec_dir::tree_of(d);
    let home = karo_records::features::lookup::is_home_dir(d);
    if home && karo_os::work_base::tiered(&clone) {
        // their boxes are `staging`'s word too (`super::active`), and no plan is put together of their hundreds of texts to take a few lines
        let files = task_view::standalone_open(&clone, *STAGING);
        let own = |f: &_| crate::builder_queue::perf::headings(&task_view::section(f));
        return Ok(files.iter().map(|f| own(f)).collect());
    }
    let plan = d.join(plan_parts::PLAN);
    if plan.is_file() {
        super::read(&plan)?;
    }
    Ok(crate::builder_queue::perf::headings(&plan_parts::full(d)))
}

#[cfg(test)]
mod tests;
