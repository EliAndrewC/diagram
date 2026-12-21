// The pre-warm's own words: the lines it opens with, the line each build ends with, and what is left of its queue - moved
// out of `prewarm.rs` by 499 T56 to keep that file under the 1,000-line bar.

use std::collections::VecDeque;
use std::fmt::Write as _;
use std::path::PathBuf;
use std::time::Duration;

use super::{shown, End, Job, World, HUNG};
use crate::Reply;

// What is left of the queue, as a line's end says it: the crates whose test build is left, and the coverage builds, the `l7r-gate`
// build (499 T56) and the lint passes after them.
pub(super) fn left(todo: &VecDeque<(PathBuf, Job)>, what: &str, passes: &str) -> String {
    let count = |job: Job| todo.iter().filter(|(_, j)| *j == job).count();
    let (tests, covers, tools) = (count(Job::Test), count(Job::Cover), count(Job::Tool));
    let lints = todo.len() - tests - covers - tools;
    let after: Vec<String> = [
        (covers, "coverage build(s)"),
        (tools, "l7r-gate build"),
        (lints, "lint pass(es)"),
    ]
    .into_iter()
    .filter(|(n, _)| *n > 0)
    .map(|(n, kind)| format!("{n} {kind} {passes}"))
    .collect();
    let mut said = format!("{tests} crate(s) {what}");
    if let Some((last, first)) = after.split_last() {
        for one in first {
            let _ = write!(said, ", {one}");
        }
        let _ = write!(said, ", and {last}");
    }
    said
}

// What goes on once a test or lint run took the test builds and lint passes (468 T254): the coverage builds until a coverage run
// starts, and the `l7r-gate` build, which no run of the checks compiles (499 T56).
pub(super) fn going(todo: &VecDeque<(PathBuf, Job)>) -> String {
    let covers = todo.iter().filter(|(_, j)| *j == Job::Cover).count();
    let tool = todo.iter().any(|(_, j)| *j == Job::Tool);
    match (covers, tool) {
        (0, _) => "its l7r-gate build goes on".to_owned(),
        (n, false) => format!("its {n} coverage build(s) go on until a coverage run starts"),
        (n, true) => format!(
            "its l7r-gate build goes on, and its {n} coverage build(s) until a coverage run starts"
        ),
    }
}

pub(super) fn said(stdout: String, code: i32) -> Reply {
    Reply {
        stdout,
        stderr: String::new(),
        code,
    }
}

// The line a build of `name`'s crate ends with: warm, with its seconds, or the exit cargo gave.
pub(in crate::rustc) fn said_of(
    name: &str,
    job: Job,
    words: &[String],
    end: &End,
    took: Duration,
    hung: Duration,
) -> String {
    let secs = took.as_secs_f64();
    if end.hung {
        let record = end
            .record
            .as_ref()
            .map_or_else(|| "none written".to_owned(), |p| p.display().to_string());
        return format!(
            "prewarm: {name} - {} ran past {} s ({HUNG}) and was killed; its processes and cargo's locks read before the kill: \
             {record}; a link it leaves mixed is healed by the builder's next build\n",
            job.what(words),
            hung.as_secs()
        );
    }
    // what the loop's head then does - ends the pre-warm, or waits for a spare slot - it does after this crate, never during it
    let past = end.past.map_or_else(String::new, |p| {
        format!(
            ", {:.1} s of it finishing after a run started, no slot was spare or the ceiling passed",
            p.as_secs_f64()
        )
    });
    let named = words[2..].join(" ");
    match (job, end.code) {
        (Job::Test, 0) => format!("prewarm: {name} - its test build is warm ({secs:.1} s{past})\n"),
        (Job::Test, code) => format!("prewarm: {name} - cargo test --no-run exited {code}; left to the builder's own run, which says why\n"),
        (Job::Cover, 0) => format!("prewarm: {name} - its coverage build is warm ({secs:.1} s{past})\n"),
        (Job::Cover, code) => format!("prewarm: {name} - cargo test --no-run --lib (coverage) exited {code}; left to the builder's own coverage run, which says why\n"),
        (Job::Lint(_), 0) => format!("prewarm: {name} - its lint pass {named} is warm ({secs:.1} s{past})\n"),
        (Job::Lint(_), code) => format!("prewarm: {name} - cargo clippy {named} exited {code}; its later passes left to the builder's own lint, which says why\n"),
        (Job::Tool, 0) => format!("prewarm: {name} - its l7r-gate build (the tool profile) is fresh ({secs:.1} s{past})\n"),
        (Job::Tool, code) => format!("prewarm: {name} - scripts/gates/l7r-gate.sh's build of l7r-gate exited {code}; left to the builder's own make, which says why\n"),
    }
}

// The line naming the gate's red crates whose coverage builds are asked first, none where none is named.
pub(super) fn said_red(out: &mut String, world: &World, red: &[PathBuf]) {
    if !red.is_empty() {
        let named: Vec<String> = red.iter().map(|m| shown(world, m)).collect();
        let _ = writeln!(
            out,
            "prewarm: the gate's red crate(s) {} - their coverage build(s) asked first",
            named.join(" ")
        );
    }
}

// The line naming the builds an earlier pre-warm left warm at this commit, none where there are none.
pub(super) fn said_fresh(out: &mut String, fresh: usize) {
    if fresh > 0 {
        let _ = writeln!(
            out,
            "prewarm: {fresh} build(s) warm at this commit from an earlier pre-warm, not asked again"
        );
    }
}

// `run`'s arguments: the commit, whether `--cover` was asked, the fix-up's repair entry and the red crate dirs; none on a usage error.
// The pre-warm's opening lines: how many crates' builds moved since `since`, and with `--cover` how many coverage builds moved
// since their base and why that base.
pub(super) fn said_moved(
    out: &mut String,
    (crates, since): (&[PathBuf], &str),
    covered: Option<(&str, &str)>,
    covers: &[PathBuf],
) {
    let _ = writeln!(
        out,
        "prewarm: {} crate(s) whose build moved since {since}",
        crates.len()
    );
    if let Some((base, how)) = covered {
        let _ = writeln!(
            out,
            "prewarm: {} crate(s) whose coverage build moved since {base} ({how})",
            covers.len()
        );
    }
}
