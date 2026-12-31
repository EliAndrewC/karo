// What a command of `make` files itself, put onto `staging` at once: the task that `make task-add` wrote ([`at_once`]) and a setting's
// record ([`setting`]), each committed alone in the tree it was written in ([`own`]).

pub mod at_once;
mod own;
pub mod setting;
