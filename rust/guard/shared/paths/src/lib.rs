// Which paths are whose, by name: the files the coordinating session keeps by hand, the ones its tree is behind on, and the guards' own
// files. The guards' hooks and the gate's crates both read them, and the guard reaches no gate crate.

pub mod behind;
pub mod coordinator;
pub mod guard_files;
