// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
// What keeps a task from starting that no log tells of afterwards: a set-down ruling on its feature or naming it, an open question of the GM's
// that names it, what the project has wait, and an overhaul's trials. The log of the status line keeps it with each count shown (S3098).
//
// Each is asked by itself and not through [`super::queued`], whose count this is held against: a hold that the count forgets is seen here.

use std::path::Path;

use super::{blocked, run};
use crate::builder_queue::readings;

// What holds the task `name` (`462 T5`) under the clone `clone`, in a few words; none where none of these does, or its line is found nowhere.
#[must_use]
pub fn of(clone: &Path, name: &str) -> Option<String> {
    let (key, id) = name.split_once(' ')?;
    let dir = run::feature_dir(clone, key)?;
    let feature = dir.file_name()?.to_str()?;
    if let Some(ruling) = readings::holds::held(clone, feature) {
        return Some(format!("the ruling {ruling} holds its feature"));
    }
    let line = run::line_of(clone, name)?;
    let (_, title) = line.split_once(&format!("{id} "))?;
    let ruled = readings::holds::named(clone, feature);
    blocked::ruled_or_parked(clone, &ruled, (id, title))
        .or_else(|| readings::rollout_waits(clone, feature, (id, title)).map(|w| w.on))
        .or_else(|| {
            // its title left out, the GM's question alone is asked; a log that cannot be read holds nothing, as for the ranking
            let mut lands = readings::Lands::new();
            readings::waits_on(clone, feature, &[], (id, ""), &mut lands).ok()?
        })
}
