// The checks of the project's own work, each a program it lists by name in `.settings/project/checks.toml`: `l7r-gate check <name>` starts it.
// The gate is built on none of them.

use std::path::Path;

use l7r_os::listed::named;
use l7r_project::listed::{read, CHECKS};

use super::Outcome;
use crate::Reply;

// The usage's names that are any project's; those of the project's own list follow them.
const OWN: &str = "file-scale | stale-dirs | question-size | md-size | rust-tooling | guard-deps | feature-sets | make-lists | split-ties | coverage-marks | audit-register | research-pointers | house-style-delta | comment-form | ledger-readers | spec-paths | gm-attributions | process-coverage | process-idents | process-self-assessment | decision-quiz | procedures | builder-steps | measurement-doc | pipe-race | tree-scans | agent-models | claims-rekey";

// The check `name` answered by the program that the project of the tree at `root` lists under that name, and the name its run is recorded
// under. An error is a reply with no run to record: no such check, a list that cannot be read, a program that could not be started or is not
// built. None of them passes.
// PROCESS: MISSING_SETTINGS_RECORD_SAID.program_unstarted_said
pub(super) fn answered(
    root: &Path,
    name: Option<&str>,
    rest: &[String],
) -> Result<(String, Outcome), Reply> {
    let refused = |why: &str| Reply {
        stdout: String::new(),
        stderr: format!("{why}\n"),
        code: 2,
    };
    let name = name.unwrap_or_default();
    let said = named(root, (CHECKS, name), rest).map_err(|why| refused(&why))?;
    let Some(said) = said else {
        let all = read(root, CHECKS).unwrap_or_default();
        let names: String = all.iter().map(|l| format!(" | {}", l.name)).collect();
        return Err(refused(&format!(
            "usage: l7r-gate check {OWN}{names} [args]"
        )));
    };
    let outcome = Outcome {
        stdout: said.out,
        stderr: said.err,
        code: said.code,
    };
    Ok((recorded_as(name), outcome))
}

// The name in the usage log of the project's own check `name`.
pub(super) fn recorded_as(name: &str) -> String {
    format!("check-{name}")
}

#[cfg(test)]
mod tests;
