// `make project-add NAME=`: a project added to this running container and to the list in the tree it is run in (`karo_project::projects`).

use std::path::Path;

use karo_gate_core::{measure::reply, Reply};
use karo_project::projects;

// `karo-gate project-add <name> [<path>] [<folder>]` in the tree at `cwd`, the link made by `link`. One not given, or
// given empty, is the listed project's, or for a new one `/<name>` and `<name>`.
pub(crate) fn cli(args: &[String], cwd: &Path, link: &[&str]) -> Reply {
    let arg = |i: usize| args.get(i).map_or("", String::as_str);
    let name = arg(0);
    if name.is_empty() {
        let usage =
            "usage: make project-add NAME=<project> [AT=<its path>] [FOLDER=<its folder>]\n";
        return reply(String::new(), usage.to_owned(), 2);
    }
    match projects::add(cwd, [name, arg(1), arg(2)], link) {
        Ok(done) => reply(done, String::new(), 0),
        Err(why) => reply(String::new(), format!("make project-add: {why}\n"), 1),
    }
}

#[cfg(test)]
mod tests;
