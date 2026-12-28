// A red the cut holds and nothing has answered, asked on `staging`'s tip before the cut is run. A snapshot that ran red is as a rule
// answered in its own search, by an ejection, a repair or a mend. One is not where a hand moved `develop` over it, on a red known to be
// mended on `staging`, or where its search was stopped. A cut made then, by a `[blocking]` hand-in or a wait, holds the red and not the
// mend, is red again in the same lines, and its search charges changes that brought nothing (check-3924 and check-3925, 2026-12-25).
//
// - Which red: the newest red snapshot at or before the cut, on the chain or in `develop`. An older one still unmended is in the newest's
//   red too. None where a later green run holds it, or a green `recheck` line names its mend already. One on the chain whose search
//   charged a change or filed a repair is left to the rules of those (`waits.rs`, `unreverted.rs`, `tip.rs`'s `reasked`); one in
//   `develop` is asked all the same, since the revert or the repair may stand on `staging` behind the cut.
// - What is asked: [`tip::mends`], as in the snapshot's own search, so a tip is tried once and only where `staging` has moved in the
//   red's crates or suites. Green, its `recheck` line carries the cut to that tip (`mended.rs`). Else the cut is run as it stands.

use std::path::Path;

use serde_json::Value;

use super::{tip, Snap, Tier};

// Whether the red the cut `at` holds, over `develop` `d`, was found mended on `staging`'s tip now, in the tier's `tree`: its `recheck`
// line is then written, and the cut is to be asked again.
//
// # Errors
//
// A line that could not be written.
// PROCESS: LANE_CARRIED_PAST_A_STICK.cut_carried_through_repair
pub(in crate::snapshot) fn mended(
    t: &Tier,
    tree: &Path,
    own: &[Value],
    (d, at): (&str, &str),
) -> Result<bool, String> {
    let Some(run) = unanswered(t.common, tree, own, (d, at)) else {
        return Ok(false);
    };
    let text = |l: &Value, k: &str| l[k].as_str().unwrap_or_default().to_owned();
    let (id, s) = (text(run, "id"), text(run, "snapshot"));
    let cut = own
        .iter()
        .rfind(|l| l["event"] == "snapshot" && l["id"] == run["id"]);
    // the lines' times are to the second and the events' to the millisecond: the start is put before every event of its second, and
    // the end, by its bare `Z`, sorts after them
    let t0 = cut.map(|l| text(l, "utc").replace('Z', ".000Z"));
    let list = |k: &str| -> Vec<String> {
        let named = run[k].as_array().into_iter().flatten();
        named
            .filter_map(|v| v.as_str().map(str::to_owned))
            .collect()
    };
    let snap = Snap {
        id: &id,
        s: &s,
        d,
        tree,
        attempt: Path::new(run["attempt"].as_str().unwrap_or_default()),
        span: (&t0.unwrap_or_default(), &text(run, "utc")),
        red: &list("red"),
        unrun: &list("unrun"),
        chain: &[],
        since: None,
        part: None,
        nth: 0,
        from: 0,
        asked: &[],
    };
    Ok(tip::mends(t, &snap)?.is_some())
}

// The `run` line of the red the cut `at` holds that nothing has answered (the module's doc).
pub(in crate::snapshot) fn unanswered<'a>(
    common: &Path,
    tree: &Path,
    own: &'a [Value],
    (d, at): (&str, &str),
) -> Option<&'a Value> {
    let whole = |l: &Value| l["event"] == "run" && l["prefix"].is_null();
    let i = own.iter().rposition(|l| {
        whole(l) && l["code"] != 0 && l["snapshot"].as_str().is_some_and(|s| holds(tree, at, s))
    })?;
    let run = &own[i];
    let s = run["snapshot"].as_str()?;
    // a part of the red that no search told the change of (`unsearched`), which the repair of the other part does not mend
    let left = own[i..]
        .iter()
        .any(|l| l["id"] == run["id"] && !l["left"].is_null());
    let green = own[i..].iter().filter(|l| l["code"] == 0).any(|l| {
        let ran = l["prefix"].as_str().or_else(|| l["snapshot"].as_str());
        let recheck = l["event"] == crate::moot::RECHECK && l["snapshot"] == s;
        // the green of one part says nothing of the rest of the red, nor does that of one prefix's red or of what a task is filed for
        let part = l["part"] == true || l["narrowed"] == true || !l["task"].is_null();
        let recheck = recheck && !part && !left;
        recheck || (l["event"] == "run" && ran.is_some_and(|c| holds(tree, c, s)))
    });
    let charged = || {
        own[i..]
            .iter()
            .any(|l| l["event"] == "eject" && l["id"] == run["id"])
            || crate::repairs::read(common)
                .iter()
                .any(|e| e["batch"] == run["id"])
    };
    (!green && (left || holds(tree, d, s) || !charged())).then_some(run)
}

// Whether `commit` holds `held`, itself or an ancestor of it; false for a commit git does not know.
pub(in crate::snapshot) fn holds(tree: &Path, commit: &str, held: &str) -> bool {
    super::git(tree, &["merge-base", "--is-ancestor", held, commit]).is_some()
}
