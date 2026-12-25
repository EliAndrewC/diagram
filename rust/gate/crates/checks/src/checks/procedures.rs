// Every task procedure file is whole: each `docs/process/procedures/<name>.md` holds its three parts in order, its `replaces:` line
// under the first, a step in each, and a `replaces: plan review` close-out naming its recorder (`l7r_records::procedure::check`, in the
// module by which `make task-add`, `make queue-add` and `make builder-brief` read the same files). `make quick` runs it, so a broken file
// is refused before a task's brief can carry it. A run is recorded by `usage_log` under `USAGE_LOG_TOOL`.

use std::fmt::Write as _;
use std::path::Path;

use super::Outcome;

pub(super) const USAGE_LOG_TOOL: &str = "check-procedures";
const USAGE: &str = "usage: l7r-gate check procedures [ROOT]\n";

// PROCESS: PROCEDURE_BY_TASK_KIND.close_out_replaces_review
pub(super) fn cli(args: &[String]) -> Outcome {
    if args.len() > 1 || args.first().is_some_and(|a| a.starts_with("--")) {
        return Outcome::usage(USAGE);
    }
    let root = Path::new(args.first().map_or(".", String::as_str));
    match l7r_records::procedure::check(root) {
        Ok(names) => Outcome::out(format!(
            "check-procedures: {} procedure file(s) whole{}\n",
            names.len(),
            if names.is_empty() {
                String::new()
            } else {
                format!(": {}", names.join(", "))
            }
        )),
        Err(refused) => Outcome::refuse(
            refused.iter().fold(String::new(), |mut out, why| {
                let _ = writeln!(out, "check-procedures: {why}");
                out
            }) + &format!("check-procedures: {} file(s) refused - each line above says the fix (485 T02, plan D2)\n", refused.len()),
        ),
    }
}

#[cfg(test)]
mod tests;
