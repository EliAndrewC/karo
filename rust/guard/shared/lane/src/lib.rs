// The lane's log, wakes and holds, the tiers' knobs, and the pool's hold, read by the lane, the hand-in and the Stop rules.

pub mod builder_auto;
pub mod class_tags;
pub mod clone_refused;
pub mod compiler_places;
pub mod fix_task;
pub mod handover;
pub mod lane_hold;

pub mod deliberate;
pub mod lane_log;
pub mod lane_wake;
pub mod missed;
pub mod owed_due;
pub mod pair;
pub mod piece;
pub mod pool_hold;
pub mod quiet_job;
pub mod reading_run;
pub mod repair_type;
pub mod respawn;
pub mod session_shells;
pub mod stop_pass;
pub mod task_refs;
pub mod tasks_taken;
pub mod tiers;
pub mod unfiled;
pub mod validation;
pub mod wait_for;

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;
