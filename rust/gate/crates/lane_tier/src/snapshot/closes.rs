// A snapshot that closes a feature without paying what closing owes: its report, a carried measurement, its implementation check, an
// open arbiter tooling fix. A task may turn a feature's status line to a closing word, and writing that line runs no command that
// would ask. Unasked here, the push of `develop` to main would be the first to refuse it, with everything on `develop` held behind it.
//
// Once a snapshot, each feature directory that reads closed there and did not at `develop` is asked ([`turned`], the push's own
// judgment). Where one owes, the snapshot is held red ([`CLOSES`]) with one `owed` line that names the feature, the change that closed
// it and the reasons. Nothing is ejected: an ejection's revert keeps `specs/`, so it would not open the feature again. What it owes,
// filed onto `staging`, makes the next snapshot. A bisection's green prefix is asked the same before `develop` is moved to it.
// PROCESS: FEATURE_CLOSES_WITH_REPORT.every_route_asks

use std::path::Path;

use karo_gate_land_base::branches::short;
use karo_gate_land_filing::file_staged::turned;
use serde_json::json;

use super::{append_to, reverts, Tier};
use crate::tier::{line, lines, CLOSES};

// Each feature `chain` (the commits of `d`..`s`, oldest first) closes that owes, with its change and the push's reasons. A check that
// cannot answer is one more, and never clears.
pub(super) fn owing(tree: &Path, d: &str, s: &str, chain: &[String]) -> Vec<String> {
    match turned(tree, d, s, chain) {
        Ok(found) => found
            .iter()
            .map(|f| {
                let subject = crate::git::git(tree, &["log", "-1", "--format=%s", &f.change])
                    .unwrap_or_default();
                format!(
                    "{} closed by {} ({}): {}",
                    f.dir,
                    short(&f.change),
                    subject.trim(),
                    f.reasons.join("; ")
                )
            })
            .collect(),
        Err(why) => vec![format!("what closing owes could not be asked: {why}")],
    }
}

// `owing` written to the attempt under its heading, by which a run again reads the hold (`red/stray.rs`).
pub(super) fn noted(attempt: &Path, owing: &[String]) -> Result<(), String> {
    append_to(attempt, &format!("== {CLOSES} ==\n{}\n", owing.join("\n")))
}

// The `owed` line of snapshot `id` (`s`, over `develop` `d`), said once for the same `owing` over the same `develop`, then hourly.
pub(super) fn owe(
    t: &Tier,
    (id, s, d): (&str, &str, &str),
    owing: &[String],
) -> Result<(), String> {
    let state = format!("{} | develop {d}", owing.join("; "));
    let at = (t.now)();
    if reverts::quiet(&lines(t.common), CLOSES, &state, at) {
        return Ok(());
    }
    let said = format!(
        "lane: the correctness tier's snapshot {id} ({}) closes a feature that owes what closing owes, which the push to main refuses: {} - develop stays at {}; pay each reason in the coordinator's tree, {}, and make file-staged MSG=\"<subject>\"",
        short(s),
        owing.join("; "),
        short(d),
        karo_text::layout::Layout::from_common(t.common)
            .coordinator()
            .display()
    );
    line(
        t.common,
        "owed",
        &json!({"id": id, "snapshot": s, "why": CLOSES, "line": said, "state": state, "said_at": at}),
    )
}
