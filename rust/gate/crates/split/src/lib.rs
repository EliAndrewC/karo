// The factory's tooling told apart from the map project: which side each tracked file is on ([`sides`]), a task by what its header says
// ([`tasks`]), what ties the two together ([`ties`]), `make split-count` ([`count`]), the renaming of the move ([`rename`]), and the project's
// names taken out of the code ([`taken`]).

pub mod count;
pub mod rename;
pub mod sides;
pub mod source;
pub mod taken;
pub mod tasks;
pub mod ties;

#[cfg(test)]
use karo_held_git as _;
