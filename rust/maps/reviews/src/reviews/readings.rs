// What the reviews' decisions read by command: the glyph hour and the prerequisites ask the units the delta owes, the
// feature's state and reopening, the gate's state, the figure pattern, the engine key and a sheet's committed versions -
// each a chain of `git`, the gate wrapper or `make`. [`Readings::of`] is the one place that runs them; a decision takes a [`Readings`],
// so its test hands the answers in and starts no process. Each is a function, asked only when the decision comes to it, so one that needs
// no answer pays for none.

use std::path::Path;

use fancy_regex::Regex;

use super::owed::Unit;

// One review's readings of its tree, each asked where it is wanted.
pub struct Readings<'a> {
    // every unit the delta owes, in dispatch order ([`super::owed::all_owed`])
    pub owed: Box<dyn Fn() -> Vec<Unit> + 'a>,
    // a feature directory's state, "" where it cannot be read ([`karo_records::features::state`])
    pub state: Box<dyn Fn(&Path) -> String + 'a>,
    // when the feature named was last reopened, its first event at the time given (`last_reopening` of the feature's clock)
    pub reopened: Box<dyn Fn(&str, f64) -> Option<f64> + 'a>,
    // the clone's gate: `green`, `running`, `red` or a probe that failed ([`super::prereq::gate_state`])
    pub gate: Box<dyn Fn() -> &'static str + 'a>,
    // what a quoted figure is ([`super::prereq::figure_pattern`])
    pub figure: Box<dyn Fn() -> Result<Regex, String> + 'a>,
    // the working tree's engine key ([`super::prereq::current_key`])
    pub key: Box<dyn Fn() -> String + 'a>,
    // the committed versions of a sheet's drawing and notes, one pair a commit, newest first ([`super::prereq::scoped::history`])
    pub history: Box<dyn Fn(&[String; 2]) -> Vec<[String; 2]> + 'a>,
}

impl<'a> Readings<'a> {
    // The readings of the tree at `root`, by command.
    #[must_use]
    pub fn of(root: &'a Path) -> Self {
        Self {
            owed: Box::new(|| super::owed::all_owed(root).1),
            state: Box::new(|dir| karo_records::features::state(dir).unwrap_or_default()),
            reopened: Box::new(|feature, since| {
                karo_gate_checkpoint::feature_clock::last_reopening(root, feature, since)
            }),
            gate: Box::new(|| super::prereq::gate_state(root)),
            figure: Box::new(|| super::prereq::figure_pattern(&crate::record::repo::tree_of(root))),
            key: Box::new(|| super::prereq::current_key(root)),
            history: Box::new(|paths| super::prereq::scoped::history(root, paths)),
        }
    }
}

#[cfg(test)]
pub(super) mod tests;
