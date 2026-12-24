// PROCESS: `REVIEW_ON_GREEN_GATE`
// PROCESS: REVIEW_ONE_UNIT_PER_DISPATCH.one_unit_each
// PROCESS: GLYPH_CHECK_HOURLY.early_refused
//
// `pair-hooks`: the gate, and the independent reviews that go with it. A gate invocation runs as typed, its engine key recorded. A
// review check's dispatch is held to one unit an agent, a decided plan, a glyph unit's hour, its prerequisites, the round cap and a
// green gate for the content it reviews. A turn may not end while a refused dispatch is neither sent again nor recorded as dropped.
//
// Once a feature has had an hour of work since its last checkpoint, a gate and a dispatch are refused until its step-back, a review
// of that hour, is open. The round arbiter is let through, since it is the step-back's reviewer.
//
// The checkpoint and the review lookups live in the gate binary, so they are asked by command (`l7r-gate reviews`). A plain Bash
// call asks none of them.

pub mod dropped;
pub mod review;
mod state;

use std::path::{Path, PathBuf};

use serde_json::Value;

use l7r_base::log::{self, Entry};
use l7r_base::session::Session;
use l7r_hooks::protocol::{Answer, Event, Guard};

pub const GUARD: Guard = Guard {
    name: "pair-hooks",
    events: &["PreToolUse", "Stop"],
    matcher: "Bash|Agent",
    decide,
};

// The five review checks, each owed on its occasion.
pub(crate) const REVIEW_AGENTS: [&str; 5] = [
    "settlement-review",
    "building-review",
    "glyph-check",
    "size-audit",
    "fix-check",
];

// What one decision reads: the hook input, the session, the clone it judges and the tree the guard runs from.
pub(crate) struct Ctx<'a> {
    pub event: &'a Event,
    pub session: &'a Session,
    pub clone: PathBuf,
    pub tree: PathBuf,
    // No clone resolved and the shell's tree is main's: said in the refusal that judges it.
    pub fell_back: bool,
}

impl Ctx<'_> {
    pub fn field(&self, k: &str) -> &str {
        self.event
            .input
            .get("tool_input")
            .and_then(|t| t.get(k))
            .and_then(Value::as_str)
            .unwrap_or("")
    }

    // Record a firing as `pair`, the name this guard has in the log.
    pub fn log(&self, event: &str, detail: &str, rule: &str) {
        let _ = log::write(&Entry {
            guard: "pair",
            event,
            detail,
            rule,
            context: None,
            input: &self.event.input,
            session_name: &self.session.name(),
        });
    }
}

// `l7r-gate reviews <args>` from the guard's tree: the review lookups, the glyph hour and the checkpoint.
pub(crate) fn reviews(cx: &Ctx, args: &[&str]) -> l7r_base::tool::Said {
    let mut all = vec!["reviews"];
    all.extend_from_slice(args);
    gate(cx, &all)
}

// `l7r-gate <args>` from the guard's tree, its freshness walk shared with the process's other gate calls (`tool::ask_gate`).
pub(crate) fn gate(cx: &Ctx, args: &[&str]) -> l7r_base::tool::Said {
    let script = cx.tree.join("scripts/gates/l7r-gate.sh");
    l7r_base::tool::ask_gate(&cx.clone, &script, args, "")
}

// The tree the guard runs from: `L7R_GUARD_TREE`, which the wrapper and the suites' shim export, else `cwd`.
fn tree(seam: Option<String>, cwd: &Path) -> PathBuf {
    seam.map_or_else(|| cwd.to_path_buf(), l7r_base::kept_tree::files)
}

// This session's clone, or the work tree `cwd` stands in where none resolves, and whether that fell back onto main's tree.
fn find_root(session: &Session, cwd: &Path) -> Option<(PathBuf, bool)> {
    if let Some(c) = session.clone_dir().filter(|c| c.join(".git").exists()) {
        return Some((c.to_path_buf(), false));
    }
    let top = cwd
        .ancestors()
        .find(|d| d.join(".git").exists())?
        .to_path_buf();
    let main = is_main(&top);
    Some((top, main))
}

// Whether the work tree `top` is main's: in the develop branch layout the layout resolver's main checkout, whether or not a
// `.clones/` stands in it; in the older layout a tree outside `.clones/` that holds one.
fn is_main(top: &Path) -> bool {
    use l7r_base::layout::{Layout, Shape};
    match Layout::of(top).filter(|l| l.shape() == Shape::Layout) {
        Some(l) => std::fs::canonicalize(top).is_ok_and(|t| t == l.main_checkout()),
        None => !top.to_string_lossy().contains("/.clones/") && top.join(".clones").is_dir(),
    }
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let cwd = std::env::current_dir().unwrap_or_default();
    resolved(event, session, &cwd, std::env::var("L7R_GUARD_TREE").ok())
}

// The verdict where the hook runs in `cwd` with the tree `seam` names: none where no clone resolves.
fn resolved(event: &Event, session: &Session, cwd: &Path, seam: Option<String>) -> Vec<Answer> {
    find_root(session, cwd).map_or_else(Vec::new, |(clone, fell_back)| {
        judge(&Ctx {
            event,
            session,
            clone,
            tree: tree(seam, cwd),
            fell_back,
        })
    })
}

// The verdict on one event, its clone and tree resolved.
fn judge(cx: &Ctx) -> Vec<Answer> {
    if cx.event.name == "Stop" {
        return stop(cx);
    }
    pretool(cx)
}

// An invocation of the gate, not a mention of one: `done` among the targets `l7r_base::make::invoked` reads, which passes over
// `echo make done` and reads a shell's `-c` string. A dry run is none.
#[must_use]
pub fn is_gate_invocation(cmd: &str) -> bool {
    use l7r_base::shape::{strip_heredocs, strip_quotes};
    let dry = [
        "-n",
        "--dry-run",
        "--just-print",
        "--recon",
        "-q",
        "--question",
    ];
    if !l7r_base::make::invoked(cmd).iter().any(|t| t == "done") {
        return false;
    }
    let padded = format!(" {} ", strip_quotes(&strip_heredocs(cmd)));
    !dry.iter().any(|f| padded.contains(&format!(" make {f} ")))
}

fn pretool(cx: &Ctx) -> Vec<Answer> {
    let tool = cx.event.tool();
    let (cmd, atype) = (cx.field("command"), cx.field("subagent_type"));
    let gate = tool == "Bash" && is_gate_invocation(cmd);
    // PROCESS: SESSION_STEPS_BACK_HOURLY.opened_past_hour
    if gate || tool == "Agent" {
        let due = reviews(
            cx,
            &[
                "checkpoint",
                "due",
                "--root",
                &cx.clone.to_string_lossy(),
                "--tool",
                tool,
                "--agent",
                atype,
            ],
        );
        if !due.out.is_empty() {
            cx.log(
                "refused",
                &format!("{tool} {}", if atype.is_empty() { cmd } else { atype }),
                "step-back-due",
            );
            return vec![Answer::Refuse(format!(
                "\n\x1b[1mBLOCKED: {}\x1b[0m\n",
                due.out
            ))];
        }
    }
    // PROCESS: REVIEW_ON_GREEN_GATE.gate_as_typed
    if gate {
        let key = state::engine_key(&cx.clone);
        if !key.is_empty() {
            state::write_pairing(&cx.clone, "gate_key", &key);
        }
        cx.log("permitted", cmd, "gate-as-typed");
        return Vec::new();
    }
    if tool == "Agent" && REVIEW_AGENTS.contains(&atype) {
        return review::dispatch(cx, atype);
    }
    Vec::new()
}

// A turn may not end while a refused dispatch is neither sent again nor recorded as dropped (`dropped.rs`). A turn's end asks no
// review lookup.
// PROCESS: REVIEW_OWED_ON_OCCASION.dispatch_answered
fn stop(cx: &Ctx) -> Vec<Answer> {
    let Some(why) = dropped::refusal_for(&cx.clone, &cx.event.input) else {
        return Vec::new();
    };
    cx.log("blocked", "stop", "dispatch-dropped");
    vec![Answer::Refuse(why)]
}

#[cfg(test)]
mod tests;
