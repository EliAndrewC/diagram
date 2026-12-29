// The route and a gated push's conditions. Engine code in the delta makes the route GATED, and it lands only on a green local
// `make done` of exactly the engine content that the merge with main would land, in a complete feature, unless `EXPEDITE_OK` excuses
// the green. A merge that conflicts is refused at once; otherwise every condition is evaluated and printed even after one fails, so
// that a session sees the whole picture in one turn.

use std::fmt::Write as _;
use std::path::Path;
use std::process::Command;

use karo_base::escape::enough;

use super::features::{self, FeatureStatus};
use crate::delta;
use crate::stamp;
use crate::state::{self, State};
use karo_gate_core::via_make;

struct Condition {
    name: &'static str,
    passed: bool,
    why: String,
}

// PROCESS: PAID_CI_RUN_CONDITIONS.green_since_edit
fn green_since_edit(st: Option<&State>, now: &str, attempt: Option<&str>) -> Condition {
    let (passed, why) = match st {
        None => (false, "no local check recorded - run `make done` first".to_owned()),
        Some(s) if s.event != "green-local" => (false, format!("the last gate FAILED (`make {}` at {}) - run `make done` green before pushing", s.target, s.utc)),
        Some(s) if s.hash != now => (false, format!("`make {}` was green at {}, but the code changed since - that run vouched for different code; run `make done` again", s.target, s.utc)),
        Some(s) if !s.stands_for(attempt) => (false, format!("{} - run `make done` again, which runs them", s.kept_unrun())),
        Some(s) => (true, format!("`make {}` green at {} against exactly this code", s.target, s.utc)),
    };
    Condition {
        name: "green-local-since-edit",
        passed,
        why,
    }
}

// PROCESS: PAID_CI_RUN_CONDITIONS.merged_engine_green
// A green local `make done` vouches for the engine content it tested, so it counts where the merge with main lands the same content. One
// that kept checks unrun across a fix-up vouches for the lane attempt it was part of alone.
fn merged_engine_green(st: Option<&State>, key: &str, attempt: Option<&str>) -> Condition {
    let vouched = st.is_some_and(|s| {
        s.event == "green-local"
            && s.target == "done"
            && !s.engine_key.is_empty()
            && s.engine_key == key
            && s.stands_for(attempt)
    });
    Condition {
        name: "merged-engine-green",
        passed: vouched,
        why: if vouched {
            "a green local `make done` on exactly the engine content the merge lands".to_owned()
        } else {
            "no green local `make done` on the engine content the merge lands - merge main, then run `make done`".to_owned()
        },
    }
}

// The bypass of the full gate: a failed condition on the green gate passes on `EXPEDITE_OK="<reason>"` that clears the shared floor
// (`escape::enough`), and its line says so and keeps what it would have refused for; a shorter reason is said not taken; an incomplete feature is never excused. The tests of the crates that changed
// are the caller's to have run, and the full `make done` is owed on main afterwards.
// PROCESS: EXPEDITE_BYPASSES_FULL_GATE.gate_excused
fn excused(c: Condition, expedite: Option<&str>) -> Condition {
    match expedite {
        Some(reason) if !c.passed && enough(reason) => Condition {
            name: c.name,
            passed: true,
            why: format!(
                "EXPEDITED - {reason}; the full `make done` is owed on main afterwards (unexcused: {})",
                c.why
            ),
        },
        Some(_) if !c.passed => Condition {
            why: format!("{} (EXPEDITE_OK not taken: its reason needs two words and eight characters)", c.why),
            ..c
        },
        _ => c,
    }
}

// The expedite kept in the guard log at `log`, where the picture's `text` says a condition was excused on it.
// PROCESS: GUARD_ESCAPE_STATES_REASON.escape_recorded
fn record_expedite(text: &str, expedite: Option<&str>, log: &Path) {
    let Some(why) = expedite.filter(|_| text.contains(": EXPEDITED - ")) else {
        return;
    };
    let entry = karo_os::log::Entry {
        guard: "gated-check",
        event: "escaped",
        detail: why,
        rule: "expedite-ok",
        context: None,
        input: &serde_json::Value::Null,
        session_name: "",
    };
    let _ = karo_os::log::write_at(log, &entry, std::time::SystemTime::now());
}

// PROCESS: PAID_CI_RUN_CONDITIONS.feature_complete
fn feature_complete(f: &FeatureStatus) -> Condition {
    Condition {
        name: "feature-complete",
        passed: f.complete(),
        why: f.why(),
    }
}

// What the merge with main would write, or git's reason it conflicts.
// NAMES MAIN: lands on main
fn would_be_tree(root: &Path) -> Result<String, String> {
    let done = karo_os::spawn::output(Command::new("git").arg("-C").arg(root).args([
        "merge-tree",
        "--write-tree",
        "origin/main",
        "HEAD",
    ]));
    let (clean, out) = done.map_or((false, String::new()), |d| {
        (
            d.status.success(),
            String::from_utf8_lossy(&d.stdout).into_owned(),
        )
    });
    if clean {
        Ok(out.lines().next().unwrap_or_default().trim().to_owned())
    } else {
        Err(out.trim().to_owned())
    }
}

// `PUSH`, or `REFUSE(<the first failing condition>)`.
fn verdict_of(conditions: &[Condition]) -> String {
    match conditions.iter().find(|c| !c.passed) {
        Some(c) => format!("REFUSE({})", c.name),
        None => "PUSH".to_owned(),
    }
}

// PROCESS: PAID_CI_RUN_CONDITIONS.all_conditions_shown
// The whole picture: the text, and the verdict (`PUSH`, or `REFUSE(<the first failing condition>)`).
// NAMES MAIN: lands on main
fn picture(root: &Path, specify: Option<&str>) -> Result<(String, String), String> {
    let delta_now = delta::compute_delta(root, "origin/main")?;
    let st = state::read(root)?;
    let lane = stamp::lane_attempt();
    let attempt = lane.as_deref();
    let now = state::current_hash(root)?;
    let active = features::active_feature(root, specify);
    let feature = features::feature_status(root, active.as_deref());
    let mut text = format!(
        "delta: route {} - {}\n",
        delta_now.route(),
        delta_now.reason()
    );
    // PROCESS: PAID_CI_RUN_CONDITIONS.conflict_refused_first
    let tree = match would_be_tree(root) {
        Ok(tree) => tree,
        Err(why) => {
            let _ = writeln!(
                text,
                "the merge with origin/main CONFLICTS - merge main locally, resolve, commit:\n  {}",
                why.chars().take(400).collect::<String>()
            );
            return Ok((text, "REFUSE(merge-conflict)".to_owned()));
        }
    };
    let key = delta::engine_key(root, &tree)?;
    let expedite = std::env::var("EXPEDITE_OK").ok();
    let conditions = [
        feature_complete(&feature),
        excused(
            green_since_edit(st.as_ref(), &now, attempt),
            expedite.as_deref(),
        ),
        excused(
            merged_engine_green(st.as_ref(), &key, attempt),
            expedite.as_deref(),
        ),
    ];
    for c in &conditions {
        let _ = writeln!(
            text,
            "  {} {}: {}",
            if c.passed { "ok " } else { "NO " },
            c.name,
            c.why
        );
    }
    let verdict = verdict_of(&conditions);
    Ok((text, verdict))
}

fn fetch(root: &Path) {
    let _ = karo_os::spawn::output(
        Command::new("git")
            .arg("-C")
            .arg(root)
            .args(["fetch", "-q", "origin"]),
    );
}

fn reply(stdout: String, stderr: String, code: i32) -> crate::Reply {
    crate::Reply {
        stdout,
        stderr,
        code,
    }
}

// `karo-gate ci status [--route] | gated-check`.
// NAMES MAIN: lands on main
fn cli(args: &[String], root: &Path, specify: Option<&str>) -> crate::Reply {
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let answer = match words.as_slice() {
        ["status", "--route"] => {
            fetch(root);
            delta::compute_delta(root, "origin/main")
                .map(|d| reply(format!("{}\n", d.route()), String::new(), 0))
        }
        ["status"] => {
            fetch(root);
            picture(root, specify).map(|(text, verdict)| {
                reply(format!("{text}verdict: {verdict}\n"), String::new(), 0)
            })
        }
        ["gated-check"] => {
            fetch(root);
            picture(root, specify).map(|(text, verdict)| {
                let expedite = std::env::var("EXPEDITE_OK").ok();
                record_expedite(&text, expedite.as_deref(), &karo_os::log::dir());
                reply(
                    format!("{text}verdict: {verdict}\n"),
                    String::new(),
                    i32::from(verdict != "PUSH"),
                )
            })
        }
        _ => {
            return reply(
                String::new(),
                "usage: karo-gate ci status [--route] | gated-check\n".to_owned(),
                2,
            )
        }
    };
    answer.unwrap_or_else(|why| reply(String::new(), format!("ci: {why}\n"), 2))
}

// PROCESS: EVERYTHING_RUNS_THROUGH_MAKE.run_under_make
// `karo-gate ci ...`, refused outside this project's make.
fn guarded(
    args: &[String],
    root: &Path,
    procs: &dyn via_make::Procs,
    specify: Option<&str>,
) -> crate::Reply {
    let tree = crate::codeid::gate_tree(root);
    let repo = tree.as_path();
    if let Some(text) = via_make::refusal(procs, repo, "l7r.diagram.ci", "ci-status") {
        return reply(String::new(), text, 2);
    }
    cli(args, root, specify)
}

#[must_use]
pub fn entry(args: &[String], root: &Path) -> crate::Reply {
    let specify = std::env::var("SPECIFY_FEATURE").ok();
    guarded(args, root, &via_make::Live, specify.as_deref())
}

#[cfg(test)]
mod tests;
