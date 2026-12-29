// A green snapshot is kept where it cannot be promoted: `develop` took spec-only filings while it ran, and it does not merge with
// them (`fast_track::Unmoved::Conflict`). The runner goes on, and the checks need not be run a second time:
//
// - One `kept` line is written (the snapshot, the `develop` it ran over, where `develop` `stands`, its run's minutes and reported
//   checks) and one `owed` line naming the conflict. Both are written again only where `develop` has moved to another tip that
//   conflicts too.
// - While `develop` stands there the snapshot is not run again. Once it moves, the promotion is tried again on the same run.
// - Where `staging` moves past the snapshot, the next one starts as usual. It holds the filings, and so needs no merge.
//
// A snapshot held for its tier review (`review.rs`) ends its hold as it is kept, and the `moved` line of the retry names the
// review.

use serde_json::{json, Value};

use super::{line, lines, moved_to, review, Tier};
use karo_gate_land_base::branches::short;

// The line's event, and the `why` of its `owed` line.
// PROCESS: FILING_STRAIGHT_TO_DEVELOP.green_promoted_over_filings
pub(super) const KEPT: &str = "kept";

// The last `kept` line of snapshot commit `at` among the tier's lines `own`, where no move of `develop` ended it; a bisection's
// prefix, whose line names it, is none.
pub(super) fn standing<'a>(own: &'a [Value], at: &str) -> Option<&'a Value> {
    let i = own
        .iter()
        .rposition(|l| l["event"] == KEPT && l["snapshot"] == at && l["prefix"].is_null())?;
    let ended = own[i..]
        .iter()
        .any(|l| l["event"] == "moved" && l["id"] == own[i]["id"]);
    (!ended).then_some(&own[i])
}

// The green of snapshot `id` (`s`, run over `develop` `d`) written down, `develop` at `stands` and `why` what conflicts.
pub(super) fn keep(
    t: &Tier,
    (id, s, d): (&str, &str, &str),
    (minutes, reported): (f64, &[String]),
    reviewed: bool,
    (stands, why): (&str, &str),
) -> Result<(), String> {
    line(
        t.common,
        KEPT,
        &json!({"id": id, "snapshot": s, "develop": d, "stands": stands, "minutes": minutes, "reported": reported,
                "reviewed": reviewed, "why": why}),
    )?;
    if reviewed && review::standing(&lines(t.common)).is_some() {
        line(
            t.common,
            review::RELEASED,
            &json!({"id": id, "snapshot": s, "kept": true}),
        )?;
    }
    let said = format!(
        "lane: the correctness tier's snapshot {id} ({}) ran green ({minutes} min beside the builders) but does not merge with the filings develop took meanwhile: {why} - its green is kept, develop stays at {}; settle the conflict in the coordinator's tree and make file-staged MSG=\"<subject>\": the promotion is tried again as develop moves, or the next snapshot of staging takes both",
        short(s),
        short(stands)
    );
    line(
        t.common,
        "owed",
        &json!({"id": id, "snapshot": s, "why": KEPT, "line": said}),
    )
}

// The promotion of the kept green `held` tried again, on its one run.
pub(super) fn again(t: &Tier, held: &Value) -> Result<(), String> {
    let of = |k: &str| held[k].as_str().unwrap_or_default();
    let tree = (t.tree)(of("snapshot"))?;
    let reported = review::strings(&held["reported"]);
    let minutes = held["minutes"].as_f64().unwrap_or_default();
    moved_to(
        t,
        &tree,
        (of("id"), of("snapshot"), of("develop")),
        (minutes, &reported),
        held["reviewed"] == true,
    )
    .map(drop)
}
