// The names that a wait, an agent's span, a model's turn and a run are booked under, and the make targets that a run ran.

use std::collections::HashMap;

use l7r_base::make::{invoked, DEFAULT_GOAL};
use l7r_event_log::guards::event_log_hooks::{agent_category, bucket_of};

use super::super::super::where_time::columns::{Run, PRECEDENCE};

// What the names of a main session's time with nothing in flight begin with. Each class is named by what came just before and after the
// gap.
pub const NOTHING: &str = "waiting: nothing in flight";
// A page session ran and the session had no monitor on it, so it was waiting on a queue it did not track.
pub const NOTHING_PAGES: &str =
    "waiting: nothing in flight - a page session running, no monitor on it";
// The work that the `Stop` named had ended before the session was woken.
pub const NOTHING_ENDED: &str =
    "waiting: nothing in flight - after the work its Stop named had ended";
// The `Stop` named nothing, and then a prompt that was not the GM's woke the session.
pub const NOTHING_WOKEN: &str =
    "waiting: nothing in flight - until a notification or reminder woke it";
// The `Stop` named nothing, and then the session was resumed, compacted or cleared.
pub const NOTHING_RESTART: &str = "waiting: nothing in flight - until the session started again";
// A builder between a stop and its next line with nothing of its own in flight. It waits on whoever resumes it, or on the notice that
// work has ended.
pub const STOPPED: &str = "builders: stopped, waiting to be resumed";
// A wait with only a monitor in flight and no page session running.
pub const MONITOR: &str = "waiting: a monitor alone";
// The phases of page sessions, and the research agents.
pub const PAGES: &str = "research and page sessions";
// Builds that fill a pool tree's cache before its builder needs them, booked to the task that held the tree. Nobody waits on one, so it
// has minutes and never blocks.
pub const PREWARM: &str = "builder pool: pre-warm builds";
// The agents that check research records and map pop-ups.
pub const RECORD: &str = "record and pop-up checks: agents";
// What is left of a run that draws maps or sheets, its map phases, and a builder's scratch renders.
pub const MAPS: &str = "map generation";

// The targets booked to [`MAPS`]; the guard's table calls some of them tests and others a gate.
pub const MAP_TARGETS: [&str; 7] = [
    "map",
    "hamlet",
    "compound",
    "sheet-render",
    "maps-moved",
    "cohort",
    "cohort-landing",
];
pub const UNLINED: &str = "builders: inside its span, no line of its";
pub const UNREAD: &str = "commands no transcript holds";
pub const BOOKED_ELSEWHERE: &str = "Makefile targets the guard's table does not book";
// The builder pool's own commands: `make builder-tree`, `make builder-tree-release` and `make builder-trees`.
pub const POOL: &str = "builder pool (a tree handed out, freed or listed)";
// A builder's commit carried into the coordinator's tree (`make carry`). From there on the task's time is booked to the batch that lands
// it.
pub const CARRY: &str = "carry into the clone";
// The targets a main session runs before a push and for no task. Where only the session's mark names a task, such a run goes to the batch
// whose span holds it, else to the session itself.
pub const SESSION_CHECKS: [&str; 2] = ["quick", "done"];
// The checks a builder runs. The guard's table leaves them unbooked; what is left of such a run once its builds and tests are split out
// is booked to tests.
pub const FIRST_TIER: [&str; 2] = ["crate-checks", "builder-checks"];

// The category that an agent's whole span is booked to, `None` for a builder.
#[must_use]
pub fn review_cat(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "claims-triage" => "claims round: agents",
        "modal-triage" | "source-filter" | "size-exception" => RECORD,
        "escalation-check" => "the GM's filter: agents (escalation-check)",
        "research-pass" => PAGES,
        "work-budget" | "message-check" | "perf-audit" => {
            "other review agents (work-budget, message-check)"
        }
        _ => match agent_category(kind, "") {
            "claims check" => "claims round: agents",
            "record check" => RECORD,
            "review check" => "map and building reviews: agents",
            "spec review" => "plan review: agents",
            "round arbiter" => "arbiter: agents",
            _ => return None,
        },
    })
}

// The category of a turn or a tool's run of `who`, `main session` or `builders`. An empty `tool` is the reply.
#[must_use]
pub fn tool_cat(who: &str, tool: &str) -> String {
    let what = match tool {
        "Read" | "Grep" | "Glob" => "reading code".to_owned(),
        "Edit" | "Write" | "NotebookEdit" | "MultiEdit" => "writing code".to_owned(),
        "Bash" => "running a command (the model's turn)".to_owned(),
        "Agent" | "Task" => "dispatching an agent".to_owned(),
        "" => "writing its reply".to_owned(),
        other => format!("other tools ({other})"),
    };
    format!("{who}: {what}")
}

// The kind of review that a target of the guard's review bucket belongs to.
#[must_use]
pub fn review_kind(target: &str) -> &'static str {
    match target {
        "decide" | "plan-delta" | "plan-verdict" => "plan review: commands",
        t if t.starts_with("claims-") || t == "impl-check" => "claims round: commands",
        t if t.starts_with("arbiter-") => "arbiter: commands",
        "check-bundle" | "modal-bundle" | "record-owed" | "modal-triage" | "modal-triaged"
        | "modal-prepass" | "translation-owed" | "record-checked" | "record-prepass"
        | "style-prepass" | "quote-verbatim" => "record and pop-up checks: commands",
        _ => "review: other commands",
    }
}

// The make targets that a run ran: the ones its log line names, else those its command runs, not ones it only mentions.
#[must_use]
#[expect(clippy::implicit_hasher, reason = "the map `read_subagents` makes")]
pub fn ran(r: &Run, commands: &HashMap<String, String>) -> Vec<String> {
    if !r.makes.is_empty() {
        return r.makes.clone();
    }
    commands.get(&r.id).map_or_else(Vec::new, |c| {
        invoked(c)
            .into_iter()
            .filter(|t| t != DEFAULT_GOAL)
            .collect()
    })
}

// A run's category without its phases, and its label in the table of targets.
#[must_use]
#[expect(clippy::implicit_hasher, reason = "the map `read_subagents` makes")]
pub fn run_cat(r: &Run, commands: &HashMap<String, String>) -> (String, String) {
    let found = ran(r, commands);
    let (makes, bucket) = if r.makes.is_empty() {
        let buckets: Vec<&str> = found.iter().map(|m| bucket_of(m)).collect();
        let first = PRECEDENCE.iter().find(|b| buckets.contains(b));
        (&found[..], first.copied().unwrap_or("other"))
    } else {
        (&r.makes[..], r.bucket)
    };
    // In a run of several targets, the builder's checks rank as tests: behind a gate or a landing, before review and docs. The guard's
    // table does not rank them, and the run would otherwise be booked to the lesser target.
    let rank = |b: &str| PRECEDENCE.iter().position(|p| *p == b);
    let first_tier = makes.iter().find(|m| FIRST_TIER.contains(&m.as_str()));
    let (bucket, first_tier) = match first_tier {
        Some(t) if rank(bucket) > rank("tests") => ("tests", Some(t)),
        _ => (bucket, None),
    };
    // A landing is a landing even where its command line ran something else first, such as `make format && make land`.
    if makes.iter().any(|m| m == "land") {
        return ("landing".to_owned(), "make land".to_owned());
    }
    if bucket != "other" {
        let t = first_tier
            .or_else(|| makes.iter().find(|m| bucket_of(m) == bucket))
            .map_or("", String::as_str);
        let cat = match bucket {
            _ if MAP_TARGETS.contains(&t) => MAPS,
            "review" => review_kind(t),
            "docs" => "record builds and docs",
            "land" => "landing",
            b => b,
        };
        return (cat.to_owned(), format!("make {t}"));
    }
    if let Some(m) = makes.first() {
        let cat = match m.as_str() {
            "builder-tree" | "builder-tree-release" | "builder-trees" => POOL,
            "carry" => CARRY,
            _ => BOOKED_ELSEWHERE,
        };
        return (cat.to_owned(), format!("make {m}"));
    }
    match commands.get(&r.id) {
        Some(c) => {
            let (cat, label) = super::super::program::class(c);
            (cat.to_owned(), label)
        }
        None => (
            UNREAD.to_owned(),
            "a command no transcript holds".to_owned(),
        ),
    }
}

#[must_use]
pub fn phase_cat(col: &str) -> &str {
    match col {
        "docs" => "record builds and docs",
        "review" => PAGES,
        c => c,
    }
}

#[must_use]
pub fn is_wait(cat: &str) -> bool {
    cat == super::super::program::WAIT || cat == super::super::program::PAGE_WAIT
}
