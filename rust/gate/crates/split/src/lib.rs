// The factory's tooling told apart from the map project: which side each tracked file is on ([`sides`]), a task by what its header says
// ([`tasks`]), what ties the two together ([`ties`]), and `make split-count` ([`count`]).

pub mod count;
pub mod sides;
pub mod tasks;
pub mod ties;
