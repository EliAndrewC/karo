// The `owed` line of an agent the lane's runner started ([`karo_lane_facts::agent`] tells such a session). It is moved ([`MOVED`] true, its
// [`PID`] and [`LOG`] beside it): [`super::take_unread`] passes it over, so neither the prompt nor `make lane-wait` wakes the coordinator.

// The `owed` line's field, true where the runner dispatched the agent itself.
pub const MOVED: &str = "moved";
// The `owed` line's field naming the process the runner started.
pub const PID: &str = "pid";
// The `owed` line's field naming the file the agent's output goes to.
pub const LOG: &str = "agent_log";
