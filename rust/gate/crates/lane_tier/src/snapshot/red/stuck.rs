// A BISECTION STUCK ON A CHANGE IT CANNOT EJECT (feature 468 T76): where the first red prefix ends on a change the tier cannot eject
// (an earlier ejection, its revert), every later snapshot's bisection ends there again while that change stands in the chain
// (check-669, -670 and -671 on 2026-12-02, each on 475 T02 7207d05bfe, 3 to 5 minutes of prefixes each), `develop` holds, and the
// reds that sit later on `staging` are never named (468 T74's pipe-race line, `tests/hooks/test-sync-with-main.sh:992`).
//
// 1. THE FIRST SUCH END names each red's own SOURCE - every `<path>:<line>` the snapshot's output names that the snapshot holds (a
//    pipe-race line's file, a clippy `-->` path read under `rust/`), with the chain's commit that last touched it and its hand-in
//    ([`UNTOUCHED`] where none did) - asks the round arbiter ONCE (`make arbiter-ask SUBJECT=tier-<feature>-<tasks>-stuck` under
//    the change's feature, the snapshot's output its file) and writes its one owed line with `stuck` (the change), `trigger` and `sources` - the mark a later snapshot reads (an owed line,
//    not an event of its own: the lane log's events are the guard's list, `lane_log::write`). A file no change touched is not
//    called develop's own (501 T59): no bisection starts on a red `develop` shows too (`red.rs`, step 4), and check-3488's two sources,
//    each named so, had both just run green on `develop`.
// 2. A LATER SNAPSHOT whose chain still holds a `stuck` change is not bisected again nor asked again (the arbiter's ruling on
//    ask:tier-475-T02-stuck: "test a snapshot that runs through the fix, never re-blame or eject T02"): it is run whole, as every
//    snapshot is, a red one's record placement still ejecting what it places, else its sources named on its one owed line; the
//    snapshot that runs green through the fix moves `develop` over the change, and the chain no longer holds it.
//
// The cost, accepted: a red a bisection could have placed past the stuck change is named by its file, not ejected, until the whole
// snapshot is green - a bisection there charges the first change after it with the stuck change's own red wherever that red
// outlives it, an innocent change ejected.

use std::fmt::Write as _;
use std::path::Path;

use l7r_gate_land_base::branches::short;
use serde_json::{json, Value};

use super::{git, hand_in, Snap, Tier, RED};
use crate::log;
use crate::tier::line;

// Whose a source is that no commit of the chain touched (the module's doc).
const UNTOUCHED: &str = "no change here touched it, and develop was not seen red in it";
// The most sources an owed line names; the rest counted.
const MOST: usize = 8;

// The stuck change `chain` still holds: the newest owed line of the tier whose `stuck` names one of its commits (its id, change,
// trigger).
pub(crate) fn standing(lane: &[Value], chain: &[String]) -> Option<(String, String, String)> {
    lane.iter()
        .rev()
        .filter(|l| l["event"] == "owed" && l["tier"] == crate::tier::TIER)
        .find_map(|l| {
            let change = l["stuck"].as_str()?;
            chain.iter().any(|c| log::names(c, change)).then(|| {
                let at = |k: &str| l[k].as_str().unwrap_or_default().to_owned();
                (at("id"), change.to_owned(), at("trigger"))
            })
        })
}

// Each `<path>:<line>` `output` names that `s` holds (a path read as given, else under `rust/`), once a path, with the commit of
// `d`..`s` that last touched it and its hand-in - [`UNTOUCHED`] where none did.
pub(crate) fn sources(
    tree: &Path,
    output: &str,
    d: &str,
    s: &str,
    hand_ins: &[log::HandIn],
) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    let mut out = Vec::new();
    for word in output.split_whitespace() {
        let mut parts = word.split(':');
        let (Some(path), Some(n)) = (parts.next(), parts.next()) else {
            continue;
        };
        if path.is_empty()
            || path.starts_with('/')
            || n.is_empty()
            || !n.bytes().all(|b| b.is_ascii_digit())
        {
            continue;
        }
        let held = |p: &str| git(tree, &["cat-file", "-e", &format!("{s}:{p}")]).is_some();
        let Some(path) = [path.to_owned(), format!("rust/{path}")]
            .into_iter()
            .find(|p| held(p))
        else {
            continue;
        };
        if seen.contains(&path) {
            continue;
        }
        seen.push(path.clone());
        let last = git(
            tree,
            &[
                "log",
                "-1",
                "--format=%H",
                &format!("{d}..{s}"),
                "--",
                &path,
            ],
        )
        .filter(|c| !c.trim().is_empty());
        let whose = match last {
            Some(commit) => {
                let commit = commit.trim();
                match hand_in(hand_ins, commit) {
                    Some(hand) => format!(
                        "{} {} {}",
                        short(commit),
                        hand.feature,
                        hand.tasks.join(" ")
                    ),
                    None => short(commit),
                }
            }
            None => UNTOUCHED.to_owned(),
        };
        out.push(format!("{path}:{n} ({whose})"));
    }
    out
}

// The sources said: the first [`MOST`], the rest counted; `none named` where the output names no file.
fn said(sources: &[String]) -> String {
    if sources.is_empty() {
        return "none named (no line of its output names a file the snapshot holds)".to_owned();
    }
    let more = sources.len().saturating_sub(MOST);
    let mut text = sources
        .iter()
        .take(MOST)
        .cloned()
        .collect::<Vec<_>>()
        .join(", ");
    if more > 0 {
        let _ = write!(text, " and {more} more");
    }
    text
}

// Step 1: the bisection ended on `bad`, which it cannot eject - its sources named, the arbiter asked once, the one owed line
// written with its `stuck` mark.
pub(super) fn first(
    t: &Tier,
    snap: &Snap,
    hand_ins: &[log::HandIn],
    bad: &str,
    d: &str,
) -> Result<(), String> {
    let output = std::fs::read_to_string(snap.attempt).unwrap_or_default();
    let sources = sources(snap.tree, &output, d, snap.s, hand_ins);
    let h = hand_in(hand_ins, bad);
    let subject = h.map_or_else(
        || format!("tier-{}-stuck", short(bad)),
        |h| format!("tier-{}-{}-stuck", h.feature, h.tasks.join("-")),
    );
    let tree = (t.tree)("")?;
    let spec = h
        .and_then(|h| l7r_gate_task_base::place::spec_dir(&tree, &h.feature))
        .and_then(|p| Some(p.file_name()?.to_string_lossy().into_owned()))
        .unwrap_or_default();
    let whose = h.map_or_else(
        || short(bad),
        |h| format!("{} {} ({})", h.feature, h.tasks.join(" "), short(bad)),
    );
    let attempt = snap.attempt.to_string_lossy();
    let why = format!(
        "The correctness tier's snapshot {} ({}) is red in {}; its bisection ends on {whose}, which it cannot eject (an earlier ejection or its revert), so every later snapshot's bisection would end there again while develop holds at {}. Its reds' own sources: {}. Rule: how develop moves past it (the tier bisects no later snapshot that holds it, and asks no more).",
        snap.id,
        short(snap.s),
        snap.red.join(", "),
        short(d),
        said(&sources)
    );
    let asked = crate::ask::ask_in(&tree, &spec, &subject, &why, &attempt, &attempt);
    let trigger = format!("ask:{subject}");
    let text = format!(
        "lane: the correctness tier's snapshot {} ({}) is red in {}; its bisection ends on {whose}, which it cannot eject (an earlier ejection or its revert) - its reds' own sources: {}; the round arbiter is owed {trigger} - {asked}; no later snapshot holding it is bisected or asked again, each run whole until one is green - develop stays at {}; its output {attempt}",
        snap.id,
        short(snap.s),
        snap.red.join(", "),
        said(&sources),
        short(d)
    );
    line(
        t.common,
        "owed",
        &json!({"id": snap.id, "snapshot": snap.s, "why": RED, "stuck": bad, "trigger": trigger, "sources": sources,
                "line": text}),
    )
}

// Step 2: a red snapshot whose chain holds the stuck change `stuck` (its first id, change, trigger) - not bisected, its sources
// named on its one owed line.
pub(super) fn again(
    t: &Tier,
    snap: &Snap,
    hand_ins: &[log::HandIn],
    stuck: &(String, String, String),
) -> Result<(), String> {
    let (id, change, trigger) = stuck;
    let output = std::fs::read_to_string(snap.attempt).unwrap_or_default();
    let sources = sources(snap.tree, &output, snap.d, snap.s, hand_ins);
    let text = format!(
        "lane: the correctness tier's snapshot {} ({}) is red in {}; not bisected: its chain holds {}, on which {id}'s bisection ended and which it cannot eject ({trigger}) - its reds' own sources: {}; develop stays at {}; its output {}",
        snap.id,
        short(snap.s),
        snap.red.join(", "),
        short(change),
        said(&sources),
        short(snap.d),
        snap.attempt.display()
    );
    line(
        t.common,
        "owed",
        &json!({"id": snap.id, "snapshot": snap.s, "why": RED, "sources": sources, "line": text}),
    )
}

#[cfg(test)]
mod tests {
    use super::said;

    #[test]
    fn past_the_most_the_rest_are_counted_and_none_is_said() {
        let many: Vec<String> = (0..10).map(|i| format!("f{i}:1 (x)")).collect();
        assert!(said(&many).ends_with("f7:1 (x) and 2 more"));
        assert!(said(&[]).starts_with("none named"));
    }
}
