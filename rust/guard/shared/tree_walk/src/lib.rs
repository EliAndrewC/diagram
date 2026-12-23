// Where a shell command's writes land, judged through its own `cd`s, variables and subshells (`tree`), and the rule for the parked
// stages (`parked`): which are held, and what a command, a file edit or a task resumes.

pub mod parked;
pub mod tree;
