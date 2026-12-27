// What reviews a delta owes, a module for each part:
//
// - what a delta owes (`owed`), what a review's dispatch asks first and a review's verdict record (`prereq`), and the files a reviewer
//   is given (`snapshot`);
// - the glyph clock (`glyph`) and the feature's hourly checkpoint (`checkpoint`), whose decisions take what they read by command from
//   `readings`, so that a test hands the answers in and starts no process;
// - the coverage check's bundles and verdicts (`coverage`).
//
// The names every module reads by `super::` - `reply`, `git`, `gitdir`, `write_json` and the rest - are `l7r_gate_reviews`', read here
// and re-exported to no crate.

pub mod checkpoint;
pub mod coverage;
pub mod glyph;
pub mod note_marks;
pub mod owed;
pub mod prereq;
pub mod readings;
pub mod snapshot;

use l7r_gate_reviews::reviews::*;

#[cfg(test)]
use l7r_gate_review_worlds as tests;
