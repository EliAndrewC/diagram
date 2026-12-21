// A RUNNER REBUILDING ITS TOOLS (470 T134): `rebuilding tools since H:MM`, read from the runner's own `rebuild` line
// (`runner::tool_moved_said`) while no later `rebuilt` line, nor a `start` or `stop` of a runner (one with a `pid`: its restart on
// the new build, or its end), of the same stage follows it. The correctness tier's lines (`tier` `check`) are promotion's, the lane
// runner's (no `tier`) validation's. An arbiter's `stop` of a snapshot or a batch names no pid and ends none. WHY: check-1249's
// runner rebuilt its tools for 4.5 minutes after it moved develop (2026-12-05, 20:23:55Z-20:28:33Z) while the line read a bare
// `promotion: 5 waiting`. A runner killed mid-build with no restart still reads rebuilding: the segment never reads liveness
// (`make lane-wait` says a dead runner).

use serde_json::Value;

// While the stage's runner rebuilds (`check`: the correctness tier's, else the lane runner's), from the lane's log read from its
// end (`lines`, newest first): the rebuild's start as H:MM where its line has one the format says (`since 3:24`, 499 T44), with
// that runner's pid; none where it does not.
pub(super) fn rebuilding(lines: &[&str], check: bool) -> Option<(Option<String>, u64)> {
    // `rebuil` opens both `rebuild` and `rebuilt`
    let marks = [
        "\"event\":\"rebuil",
        "\"event\":\"start\"",
        "\"event\":\"stop\"",
    ];
    for l in lines.iter().filter(|l| marks.iter().any(|m| l.contains(m))) {
        let Ok(v) = serde_json::from_str::<Value>(l) else {
            continue;
        };
        let Some(pid) = v["pid"].as_u64() else {
            continue;
        };
        if (v["tier"] == crate::tier::TIER) != check {
            continue;
        }
        return (v["event"] == "rebuild").then(|| (super::started(&v), pid));
    }
    None
}
