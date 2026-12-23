// Whether a stage's runner is rebuilding its tools, which can take minutes in which the line would otherwise show no work. The
// runner writes a `rebuild` line, and the rebuild lasts until a later line of the same stage: `rebuilt`, or a runner's `start`
// (its restart on the new build) or `stop`. The lines with `tier` `check` are promotion's, those with none validation's. An
// arbiter's `stop` of a snapshot or a batch names no pid and ends no rebuild. A runner killed during its build and not started
// again still reads as rebuilding, because this line never asks whether a runner is alive; `make lane-wait` does.

use serde_json::Value;

// The start of the rebuild that the stage's runner is in (its line's `utc`, where it has one) and that runner's pid; none where
// it is in none. `check` asks for the correctness tier's runner, else the lane's. `lines` is the lane's log, newest first.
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
        return (v["event"] == "rebuild").then(|| (v["utc"].as_str().map(str::to_owned), pid));
    }
    None
}
