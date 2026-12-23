// The four process checks, each one module answering an `Outcome` its caller records (`l7r_gate_checks::checks::cli`); the shared
// readers they ask are `l7r_gate_tree::checks`'.

use l7r_gate_tree::checks::{delta_base, delta_files, git_text, git_z, Outcome, MD_SIZE_CAP};
#[cfg(test)]
use l7r_gate_tree::checks::{frontmatter, scratch};

pub mod decision_quiz;
pub mod process_coverage;
pub mod process_idents;
pub mod process_self_assessment;

#[cfg(test)]
mod tests;
