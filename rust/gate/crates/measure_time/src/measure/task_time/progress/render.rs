// The tasks in flight as text: a block for each builder's task, each landing and each page session, then one line each for the other
// things running, the pool's free trees and the tasks staged in the clone.

use std::fmt::Write as _;

use super::super::super::events::fixed;
use super::{AgentNow, Block, PageNow, View};

// Minutes, one decimal.
pub fn m(secs: f64) -> String {
    fixed(secs.max(0.0) / 60.0, 1)
}

// A UTC time of day to the second.
pub fn hms(t: f64) -> String {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "seconds since the epoch, after it"
    )]
    let (_, _, _, h, mi, s) = l7r_base::log::civil(t.max(0.0) as u64);
    format!("{h:02}:{mi:02}:{s:02}")
}

// An agent's id as a reader can tell it from another: its first eight characters.
pub fn short(aid: &str) -> &str {
    aid.get(..8).unwrap_or(aid)
}

// The category table of `rows`, each with its share of their sum.
fn table(out: &mut String, rows: &[(String, f64)]) {
    let all: f64 = rows.iter().map(|r| r.1).sum();
    out.push_str("| category | minutes | % |\n|---|---|---|\n");
    for (cat, s) in rows {
        let _ = writeln!(
            out,
            "| {cat} | {} | {}% |",
            m(*s),
            fixed(100.0 * s / all, 1)
        );
    }
    let _ = writeln!(out, "| all | {} | |\n", m(all));
}

// A context against the cap, and where the figure is from.
fn context((n, from): (u64, &str), cap: u64) -> String {
    #[expect(clippy::cast_precision_loss, reason = "a token count, far under 2^52")]
    let pct = 100.0 * n as f64 / cap as f64;
    format!(
        "context {}k of the {}k cap ({}%, {from})",
        n / 1000,
        cap / 1000,
        fixed(pct, 0)
    )
}

// One builder's line: its state, its dispatch, its context against the cap and how long since its last line.
fn agent(out: &mut String, a: &AgentNow, now: f64, cap: u64) {
    let state = match (a.running, a.resumed, a.stop) {
        (true, true, _) => "RUNNING, resumed after a stop".to_owned(),
        (true, ..) => "RUNNING".to_owned(),
        (false, _, Some(t)) => format!("stopped {}", hms(t)),
        (false, ..) => "not running: no stop line, and its session's latest Stop does not name it in flight (cut off)".to_owned(),
    };
    let ctx = a.ctx.map_or_else(
        || "context not known (no transcript found, and no stop has logged it)".to_owned(),
        |c| context(c, cap),
    );
    let _ = writeln!(
        out,
        "- builder {} ({}): {state}; dispatched {}, {} min ago; {ctx}; its last line {} min ago",
        short(&a.aid),
        a.kind,
        hms(a.t0),
        m(now - a.t0),
        m(now - a.last)
    );
}

fn block(out: &mut String, b: &Block, now: f64, cap: u64) {
    let tree = b.tree.as_ref().map_or_else(
        || "no pool tree is held for it".to_owned(),
        |(name, since)| {
            format!(
                "tree {name}, held since {} ({} min)",
                hms(*since),
                m(now - since)
            )
        },
    );
    let _ = writeln!(out, "## {} - {tree}\n", b.holder);
    if b.agents.is_empty() {
        out.push_str("- no builder has been dispatched for it since its tree was taken\n\n");
        return;
    }
    for a in &b.agents {
        agent(out, a, now, cap);
    }
    for s in &b.steps {
        let _ = writeln!(out, "- {s}");
    }
    if let Some(at) = b.carried {
        let _ = writeln!(
            out,
            "- carried into the clone {}, {} min ago",
            hms(at),
            m(now - at)
        );
    }
    out.push_str("\nIts minutes so far, from its builders' dispatch:\n\n");
    table(out, &b.rows);
}

// One page session's block: its runner's line, its open session's context, its sessions' minutes.
fn page(out: &mut String, p: &PageNow, cap: u64) {
    let _ = writeln!(out, "## Page session: {}\n\n- {}", p.task, p.line);
    let _ = writeln!(
        out,
        "- {}",
        match (&p.open, p.ctx) {
            (Some(sid), Some(c)) => format!("its session {} now: {}", short(sid), context(c, cap)),
            (Some(sid), None) => format!(
                "its session {} now: context not known (no transcript found)",
                short(sid)
            ),
            (None, _) => "no session of it is open: between two briefs".to_owned(),
        }
    );
    if p.rows.is_empty() {
        out.push_str("- no line of its sessions is in the lines read\n\n");
        return;
    }
    out.push_str("\nIts minutes so far, from its sessions' lines:\n\n");
    table(out, &p.rows);
}

// The whole report, from its heading to the tasks staged.
pub fn render(v: &View) -> String {
    let (lo, now) = v.span;
    let mut out = format!(
        "# The tasks in flight at {} UTC (lines read from {})\n\n\
         Minutes are machine minutes as `make task-time` books them, by its categories: a run and the turn beside it both count, so a \
         block's minutes can pass its clock. A phase has no line until it ends: the step named is the open run with its last finished \
         phase, and the phase running now is in the run's own category until then. A call open now is counted to this moment, and a \
         running builder's open turn is a row of its own.\n\n",
        hms(now),
        hms(lo)
    );
    for b in &v.blocks {
        block(&mut out, b, now, v.cap);
    }
    if v.blocks.is_empty() {
        out.push_str("No pool tree is held and no builder is running.\n\n");
    }
    for l in &v.landings {
        let _ = writeln!(
            out,
            "## Landing in flight: {} - `make land` began {}, {} min in\n\n- {}\n\nIts minutes so far:\n",
            l.name,
            hms(l.t0),
            m(now - l.t0),
            l.phase.as_ref().map_or_else(
                || "no phase of it has finished".to_owned(),
                |(p, t)| format!("its last finished phase: {p}, ended {} ({} min ago)", hms(*t), m(now - t))
            )
        );
        table(&mut out, &l.rows);
    }
    let lines = |out: &mut String, head: &str, none: &str, list: &[String]| {
        let _ = writeln!(out, "## {head}\n");
        for l in list {
            let _ = writeln!(out, "- {l}");
        }
        if list.is_empty() {
            let _ = writeln!(out, "- {none}");
        }
        out.push('\n');
    };
    if v.landings.is_empty() {
        out.push_str("No landing is in flight.\n\n");
    }
    for p in &v.pages {
        page(&mut out, p, v.cap);
    }
    lines(
        &mut out,
        "Also running",
        "no review agent of the session's own",
        &v.others,
    );
    let free: Vec<String> = v
        .free
        .iter()
        .map(|(t, since)| format!("{t}, free since {since}"))
        .collect();
    lines(&mut out, "The pool's free trees", "none", &free);
    lines(
        &mut out,
        "Staged in the clone, not landed",
        "none: every task carried has landed or is in a landing in flight",
        &v.staged,
    );
    out
}
