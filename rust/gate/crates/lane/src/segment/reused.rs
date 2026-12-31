// PROCESS: STATUS_SEGMENT_KEPT.refresh_beside
// What one making of the line leaves for the next. The two stages' queues and the builders outside the count are read from the lane's
// log and the pool's, tens of thousands of lines parsed at each making, and three makings in four find nothing moved that they are read
// from (S3318). So each answer is kept in a file with a print of its inputs, and given again while the print reads the same.
//
// THE PRINT ([`Reused::of`]): the lines of each log that these answers are read from, marked with none parsed
// (`karo_lane::lane_log::kept::lane_mark`, `pool_mark`); every ref asked of a hand-in or a repair, with where it stands; and this program,
// whose next build may read them otherwise. An answer's own inputs are added where it is asked ([`Reused::get`]'s `also`). The print is
// taken before the answer is made, so what moves meanwhile is read at the next making.
//
// An answer is given again for [`KEPT_S`] at most: a `git` call that failed reads as an empty answer, which no print tells from a true one.

use std::path::{Path, PathBuf};

use karo_base::kept_file::{fnv, CACHE};
use karo_lane::lane_log::kept::{lane_mark, pool_mark};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{json, Value};

use crate::asks::Asks;

// How long an answer is given again at most, in seconds. A GUESS, a knob: eight redraws, as the line itself is shown before its age is said.
// PROCESS: GUESS
pub(super) const KEPT_S: f64 = 120.0;

// The answers kept under one git common directory, by the print of what every one of them is read from.
pub(crate) struct Reused {
    dir: PathBuf,
    print: String,
}

impl Reused {
    // The answers kept under `common`, its refs as `asks` says them.
    // NAMES MAIN: says where main itself stands
    pub(crate) fn of(common: &Path, asks: &dyn Asks) -> Self {
        let refs = asks.refs(&[
            karo_gate_task_base::held::REFS,
            *karo_lane_facts::ref_names::TASK_BRANCHES,
            "refs/karo/batch/",
            karo_project::text("refs/heads/{branches.develop}"),
            karo_project::text("refs/heads/{branches.staging}"),
            karo_project::text("refs/remotes/origin/{branches.main}"),
        ]);
        let program = std::env::current_exe().and_then(std::fs::metadata);
        let program = program.map(|m| (m.len(), m.modified().ok())).ok();
        let (lane, pool) = (lane_mark(common), pool_mark(common));
        Self {
            dir: common.join(CACHE),
            print: format!("{lane} {pool} {program:?} {refs:?}"),
        }
    }

    // The answer `name` as last made, where its print with `also` reads the same and it is no older than [`KEPT_S`]; else the one `make`
    // makes, kept. A file that cannot be written keeps nothing.
    pub(crate) fn get<T: Serialize + DeserializeOwned>(
        &self,
        name: &str,
        also: &str,
        make: impl FnOnce() -> T,
    ) -> T {
        let file = self.dir.join(format!("segment-{name}.json"));
        let of = format!("{:016x}", fnv(format!("{} {also}", self.print).as_bytes()));
        let now = karo_os::iso::now();
        let kept = std::fs::read(&file)
            .ok()
            .and_then(|b| serde_json::from_slice::<Value>(&b).ok());
        let stands = |k: &Value| {
            let young = |at| (0.0..=KEPT_S).contains(&(now - at));
            k["of"] == of.as_str() && k["at"].as_f64().is_some_and(young)
        };
        let kept = kept.filter(stands).map(|mut k| k["value"].take());
        if let Some(value) = kept.and_then(|v| serde_json::from_value(v).ok()) {
            return value;
        }
        let value = make();
        let row = json!({"of": of, "at": now, "value": value}).to_string();
        let _ = std::fs::create_dir_all(&self.dir)
            .and_then(|()| karo_os::file_swap::put(&file, row.as_bytes()));
        value
    }
}

#[cfg(test)]
pub(super) mod tests;
