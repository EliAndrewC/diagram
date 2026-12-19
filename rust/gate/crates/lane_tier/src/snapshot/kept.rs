// A GREEN KEPT WHERE IT CANNOT BE PROMOTED (489 T99): `develop` took spec-only filings while a snapshot ran, and its green does not
// merge with them (`fast_track::Unmoved::Conflict`). The tier ended there on an error naming `another writer`, its runner restarted
// and the whole snapshot run again; now the runner goes on, the green is written down and what conflicts is said:
//
// - one `kept` line (the snapshot, the `develop` it ran over, where `develop` `stands`, its run's minutes and reported checks) and
//   one `owed` line naming the conflict, said again only where `develop` has moved to another tip that conflicts too;
// - while `develop` stands there the snapshot is not run again; once it moves, the promotion is tried again on the same run;
// - `staging` moving past the snapshot starts the next one as before, which holds the filings and so needs no merge.
//
// A snapshot held for its tier review (`review.rs`) ends its hold as it is kept, the retry's `moved` line naming the review.

use serde_json::{json, Value};

use super::{line, lines, moved_to, review, Tier};
use l7r_gate_land::land::branches::short;

// The line's event, and the `why` of its `owed` line.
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
        "lane: the correctness tier's snapshot {id} ({}) ran green ({minutes} min) but does not merge with the filings develop took meanwhile: {why} - its green is kept, develop stays at {}; settle the conflict in the coordinator's tree and make file-staged MSG=\"<subject>\": the promotion is tried again as develop moves, or the next snapshot of staging takes both",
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
