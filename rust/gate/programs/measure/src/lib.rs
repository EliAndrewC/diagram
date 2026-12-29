// The gate's program for the measurements, `karo-gate-measure`: the verbs of [`VERBS`], which `scripts/gates/karo-gate.sh` hands to it.
// Being a program of its own, it is built from the crates its `Cargo.toml` names and those they build on, so an edit of any other crate
// of the gate does not rebuild it. `karo-gate` answers the same verbs, through [`dispatch`].

use karo_gate_core::Reply;
use karo_gate_measure::measure::usage_log::report::busy_spend;
use karo_gate_measure::{measure, preflight};
use karo_gate_pace::pace::{self, changed::changed};
use karo_gate_split::{count, rename};
use karo_gate_tree::top;

// The program's name, its `[[bin]]`.
pub const NAME: &str = "karo-gate-measure";

// A verb's arm: the reply to the words after the verb.
pub type Arm = fn(&[String]) -> Reply;

// The verbs this program answers: `scripts/gates/karo-gate.sh`'s `measure` arm, word for word (`rust/gate/src/lib.rs`'s test holds
// the two equal).
pub const VERBS: &[&str] = &["measure", "preflight"];

// The command line `args` where its verb is this program's.
#[must_use]
pub fn dispatch(args: &[String]) -> Option<Reply> {
    let verb = args.first()?;
    arm(verb).map(|run| run(&args[1..]))
}

// The command line, as the program answers it (a test's door).
#[must_use]
pub fn cli(args: &[String]) -> Reply {
    karo_gate_program::cli(NAME, args, &dispatch)
}

// The arm of `verb`; `None` where the verb is not this program's.
#[must_use]
pub fn arm(verb: &str) -> Option<Arm> {
    Some(match verb {
        "measure" => |a| match a.split_first() {
            Some((word, rest)) if word == "pace" => paced(rest),
            // the tokens of the busiest hours beside the work done, whose lines `pace` reads
            Some((word, rest)) if word == "busy-spend" => {
                busy_spend::cli(rest, measure::now_secs(), &changed)
            }
            Some((word, rest)) if word == "split" => count::cli(rest, &top()),
            Some((word, rest)) if word == "split-rename" => rename::cli(rest, &top()),
            _ => measure::cli(a, &top()),
        },
        "preflight" => |a| preflight::cli(a),
        _ => return None,
    })
}

// `measure pace` in this tree's clone, by its settings.
fn paced(rest: &[String]) -> Reply {
    let tree = top();
    let place = pace::Place {
        common: karo_text::layout::common_git_dir(&tree),
        tree,
        make: "make".into(),
    };
    pace::cli(rest, &place)
}

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;

#[cfg(test)]
mod tests;
