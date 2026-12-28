// THE GATE'S PROGRAM FOR CHECKS: `l7r-gate-checks`, which answers `l7r-gate check <name>`. It is a program of its own so that an edit of
// most other areas' crates does not rebuild it (`rust/gate/programs/common/src/lib.rs` says how). Its verbs ([`VERBS`]) are
// `scripts/gates/l7r-gate.sh`'s `checks` arm of `gate_program`, which hands each here; `l7r-gate` answers them too, through [`dispatch`].

use l7r_gate_core::Reply;
use l7r_gate_tree::top;

// The program's name, its `[[bin]]`.
pub const NAME: &str = "l7r-gate-checks";

// A verb's arm: the reply to the words after the verb.
pub type Arm = fn(&[String]) -> Reply;

// The verbs this program answers: `scripts/gates/l7r-gate.sh`'s `checks` arm, word for word (`rust/gate/src/lib.rs`'s test holds
// the two equal).
pub const VERBS: &[&str] = &["check"];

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
        "check" => |a| l7r_gate_checks::checks::cli(a, &top()),
        _ => return None,
    })
}

// the git in memory its tests ask through `l7r_git_seam` (S2363)
#[cfg(test)]
use l7r_held_git as _;

#[cfg(test)]
mod tests;
