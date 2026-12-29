// What a stopped filing says ([`reply`]).

use std::fmt::Write as _;
use std::path::Path;

use karo_gate_core::Reply;

use super::super::branches::{short, STAGING};
use super::super::unfinished::lines;
use super::{archive_stop, said, Stop};

// The reply of a filing from the clone `tree`, at its commit `head`, that stopped with `staging` unmoved: why, and what to run.
pub fn reply(stop: &Stop, tree: &Path, head: &str) -> Reply {
    match stop {
        Stop::Taken(ids) => said(
            String::new(),
            format!(
                "file-staged: STOPPED - {STAGING} unmoved, the clone untouched at its commit {}: the filing would put a task id on a second task line (spec-lint's 'task id ... is taken', which the landing gate refuses): {} - fix the line in the clone (merge {STAGING} by hand first where the second line came with it: git -C {c} merge --no-edit {STAGING}), then make file-staged MSG=\"<subject>\" again\n",
                short(head),
                ids.join("; "),
                c = tree.display()
            ),
            1,
        ),
        Stop::Coverage(found) => said(
            String::new(),
            format!(
                "file-staged: STOPPED - {STAGING} unmoved, the clone untouched at its commit {}: the filing changes the process reviewer notes or their coverage ledger, and karo-gate check process-coverage refuses what it would put on {STAGING} (479 T03):\n{}- fix each in the clone as its line says, then make file-staged MSG=\"<subject>\" again\n",
                short(head),
                found.iter().fold(String::new(), |mut s, f| {
                    let _ = writeln!(s, "  {f}");
                    s
                })
            ),
            1,
        ),
        Stop::Register(found) => said(
            String::new(),
            format!(
                "file-staged: STOPPED - {STAGING} unmoved, the clone untouched at its commit {}: the filing adds what no audit entry names, and make land would refuse it with the whole batch (494 T50):\n{}\nThe session may make this edit itself: in an entry the work belongs to (docs/process/audits/<slug>.md, or docs/process/process-decisions.md or one of its parts), the measurement's path with its decision, or the mechanism's `covers:` line - the Edit tool, at most 6 lines and 1200 bytes a side. Then: make file-staged MSG=\"<subject>\" FILES=\"<the entry>\". A new entry file is a builder's.\n",
                short(head),
                found.join("\n")
            ),
            1,
        ),
        Stop::Scale(found) => said(
            String::new(),
            format!(
                "file-staged: STOPPED - {STAGING} unmoved, the clone untouched at its commit {}: the filing leaves a source file past the 1,000-line bar, and the promotion would refuse it with every task beside it:\n{}\nSplit it in a commit of the clone (a builder does it where the split is more than a hand edit), then make file-staged MSG=\"<subject>\" again\n",
                short(head),
                found.join("\n")
            ),
            1,
        ),
        Stop::Whole(found) => said(
            String::new(),
            format!(
                "file-staged: STOPPED - {STAGING} unmoved, the clone untouched at its commit {}: a check of the whole tree would refuse every batch after the filing:\n{}\nPut back in the clone what each line names, or do as it says, then make file-staged MSG=\"<subject>\" again\n",
                short(head),
                found.join("\n")
            ),
            1,
        ),
        Stop::Merge(stops) => said(
            String::new(),
            format!(
                "file-staged: STOPPED - {STAGING} unmoved, the clone untouched at its commit {}: the replay onto {STAGING} stops on {} - {}\n",
                short(head),
                lines(&stops.join("\n")).join("; "),
                archive_stop::route(stops, tree)
            ),
            1,
        ),
    }
}
