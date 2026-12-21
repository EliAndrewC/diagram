// THE GATE'S PROGRAM FOR MEASURE (499 T38, step 2 of the split 499 T31 measured): `l7r-gate-measure`, the measurements: `measure`, `preflight`, `work-budget-bundle`, `budget-change`. Its verbs
// ([`VERBS`]) are `scripts/gates/l7r-gate.sh`'s `measure` arm of `gate_program`, which hands each here; `l7r-gate` answers them too,
// through [`dispatch`]. Each verb's arm is the one `rust/gate/src/lib.rs` held before the split.

use l7r_gate_core::Reply;
use l7r_gate_measure::{measure, preflight};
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
        "measure" => |a| measure::cli(a, &top()),
        "preflight" => |a| preflight::cli(a),
        "work-budget-bundle" => |a| measure::work_budget_bundle::cli(a, &top()),
        "budget-change" => |a| measure::budget_change::cli(a, &top()),
        _ => return None,
    })
}

#[cfg(test)]
mod tests;
