// The map's vocabulary: the registry of kinds ([`kinds`]), each kind's modal read from its Markdown file ([`about`]), the Guesses filled
// from the research pages ([`items`]), the knob conditions ([`conditions`]) and the title card's choices ([`choices`]); and two reports
// read from them, the push's entry-headings check ([`headings`]) and `make open-questions` ([`open_questions`]). [`scan`] asks the
// real tree whether its files and its item tags agree with the registry. [`cli`] prints the crate's
// whole reading of a tree.

pub mod about;
pub mod choices;
pub mod cli;
pub mod conditions;
pub mod headings;
pub mod items;
pub mod kinds;
pub mod open_questions;
pub mod scan;
#[cfg(any(test, feature = "testkit"))]
pub mod testkit;

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;
