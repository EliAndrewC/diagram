// The gate's program for the measurements, `l7r-gate-measure`: the verbs of [`VERBS`], which `scripts/gates/l7r-gate.sh` hands to it.
// Being a program of its own, it is built from the crates its `Cargo.toml` names and those they build on, so an edit of any other crate
// of the gate does not rebuild it. `l7r-gate` answers the same verbs, through [`dispatch`].

use l7r_gate_core::Reply;
use l7r_gate_measure::{measure, preflight};
use l7r_gate_pace::pace;
use l7r_gate_split::count;
use l7r_gate_tree::top;

// The program's name, its `[[bin]]`.
pub const NAME: &str = "l7r-gate-measure";

// A verb's arm: the reply to the words after the verb.
pub type Arm = fn(&[String]) -> Reply;

// The verbs this program answers: `scripts/gates/l7r-gate.sh`'s `measure` arm, word for word (`rust/gate/src/lib.rs`'s test holds
// the two equal).
pub const VERBS: &[&str] = &[
    "measure",
    "preflight",
    "work-budget-bundle",
    "budget-change",
];

// The command line `args` where its verb is this program's.
#[must_use]
pub fn dispatch(args: &[String]) -> Option<Reply> {
    let verb = args.first()?;
    arm(verb).map(|run| run(&args[1..]))
}

// The command line, as the program answers it (a test's door).
#[must_use]
pub fn cli(args: &[String]) -> Reply {
    l7r_gate_program::cli(NAME, args, &dispatch)
}

// The arm of `verb`; `None` where the verb is not this program's.
#[must_use]
pub fn arm(verb: &str) -> Option<Arm> {
    Some(match verb {
        "measure" => |a| match a.split_first() {
            Some((word, rest)) if word == "pace" => paced(rest),
            Some((word, rest)) if word == "split" => count::cli(rest, &top()),
            _ => measure::cli(a, &top()),
        },
        "preflight" => |a| preflight::cli(a),
        "work-budget-bundle" => |a| measure::work_budget_bundle::cli(a, &top()),
        "budget-change" => |a| measure::budget_change::cli(a, &top()),
        _ => return None,
    })
}

// `measure pace` in this tree's clone, by its settings.
fn paced(rest: &[String]) -> Reply {
    let tree = top();
    let place = pace::Place {
        common: l7r_text::layout::common_git_dir(&tree),
        tree,
        make: "make".into(),
    };
    pace::cli(rest, &place)
}

// the git in memory its tests ask through `l7r_git_seam` (S2363)
#[cfg(test)]
use l7r_held_git as _;

#[cfg(test)]
mod tests;
