// PROCESS: BUILDER_SCHEDULING_POLICY.departure_refused
// THE SCHEDULING POLICY'S ESCAPE, `SCHED_OK`, WHICH SERVES ONE START (511 T23): its text names the task it starts and the pick it passes,
// each as `<feature> T<n>`, and why that pick cannot run - `SCHED_OK="511 T40 past 511 T04: T04 waits on the GM"`. One rule for
// `make builder-brief` and `make task-start` ([`check`]), whatever put the pick first, and a brief by hand passes on one text once
// ([`used`]). WHY: a ground of any two words, exported in a shell, passed every later pick too - 135 of 287 briefs from 2026-12-22T04:00Z to
// 12-23T13:30Z, 132 of them under two standing texts, while a prioritized task waited.
// GUARD_EDIT_OK: feature 511 T23 - a new operation, the one form of the scheduling policy's escape

use std::path::Path;

use l7r_base::escape::enough;

// Between the task started and the picks passed, and between those and the reason.
const PAST: &str = " past ";
const WHY: &str = ": ";

// The reason the tools give for a pick the handout refuses now, or the runner holds back (`crate::handout::sched_ok`).
pub const REFUSED: &str = "refused by the handout";

// The escape's value that starts `started` past the picks `passed` for the reason `why`.
#[must_use]
pub fn text(started: &str, passed: &[&str], why: &str) -> String {
    format!("{started}{PAST}{}{WHY}{why}", passed.join(", "))
}

// The escape as a refusal of `started` before `pick` asks for it.
#[must_use]
pub fn form(started: &str, pick: &str) -> String {
    let why = "<why that pick cannot run now, two words or more>";
    format!("SCHED_OK=\"{}\"", text(started, &[pick], why))
}

// Whether `said` passes `started` before `pick`: it names both and gives a reason of two words or more. With no `pick` (one that cannot
// be read) any it names stands. A repair's walk names it `<feature> T<n> (repair r<m>)`, which is its task's name here.
#[must_use]
pub fn check(said: &str, started: &str, pick: Option<&str>) -> bool {
    let Some((task, rest)) = said.trim().split_once(PAST) else {
        return false;
    };
    let Some((passed, why)) = rest.split_once(WHY) else {
        return false;
    };
    let named = |n: &str| n.split(" (").next().unwrap_or(n).trim().to_owned();
    let names = pick.is_none_or(|p| passed.split(", ").any(|n| named(n) == p));
    task.trim() == started && names && enough(why.trim())
}

// The time of the earlier brief that passed on the text `said`, as the pool's log under `common` tells it; none where it is unused.
#[must_use]
pub fn used(common: &Path, said: &str) -> Option<String> {
    let log = std::fs::read_to_string(common.join(l7r_base::names::POOL_LOG)).ok()?;
    log.lines()
        .filter(|l| l.contains("\"sched_ok\""))
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .find(|e| {
            let text = e["sched_ok"].as_str().map(str::trim);
            e["event"] == "brief" && text == Some(said.trim())
        })
        .map(|e| e["utc"].as_str().unwrap_or("an unread time").to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use l7r_base::tempdir::TempDir;

    // Asserts BUILDER_SCHEDULING_POLICY.departure_refused.
    #[test]
    fn an_escape_names_the_task_it_starts_and_the_pick_it_passes() {
        let ok = |s: &str| check(s, "511 T40", Some("511 T04"));
        assert!(ok("511 T40 past 511 T04: T04 waits on the GM"));
        assert!(ok(" 511 T40 past 511 T03, 511 T04: T04 waits on the GM "));
        assert!(ok("511 T40 past 511 T04 (repair r1): the runner has it"));
        let tools = text("511 T40", &["511 T04"], REFUSED);
        assert_eq!(tools, "511 T40 past 511 T04: refused by the handout");
        assert!(ok(&tools));
        for no in [
            "",
            "the queue is run by hand today",
            "511 T40 past 511 T04",
            "511 T41 past 511 T04: T04 waits on the GM",
            "511 T40 past 511 T05: T05 waits on the GM",
            "511 T40 past 511 T04: later",
        ] {
            assert!(!ok(no), "{no}");
        }
        // a pick that cannot be read: any it names stands, the task and the reason still asked
        assert!(check(
            "511 T40 past 511 T9: the log is torn",
            "511 T40",
            None
        ));
        assert!(!check("the log is torn", "511 T40", None));
        let asked =
            "SCHED_OK=\"1 T1 past 2 T2: <why that pick cannot run now, two words or more>\"";
        assert_eq!(form("1 T1", "2 T2"), asked);
    }

    // Asserts BUILDER_SCHEDULING_POLICY.departure_refused.
    #[test]
    fn a_text_is_used_once_a_brief_carries_it() {
        let dir = TempDir::new("sched-escape");
        let said = "511 T40 past 511 T04: T04 waits on the GM";
        assert_eq!(used(dir.path(), said), None);
        let log = |text: &str| std::fs::write(dir.join(l7r_base::names::POOL_LOG), text).unwrap();
        log(&format!(
            "torn \"sched_ok\"\n{{\"event\":\"take\",\"sched_ok\":\"{said}\"}}\n{{\"event\":\"brief\",\"sched_ok\":\"other\"}}\n"
        ));
        assert_eq!(used(dir.path(), said), None);
        log(&format!(
            "{{\"utc\":\"2026-12-23T01:02:03Z\",\"event\":\"brief\",\"sched_ok\":\"{said}\"}}\n"
        ));
        let at = Some("2026-12-23T01:02:03Z".to_owned());
        assert_eq!(used(dir.path(), said), at);
    }
}
