//! `make tier-carry C= REASON=` (477 T500): THE CORRECTNESS TIER CARRIED PAST A COMMIT on the round arbiter's ruling, as `make
//! lane-end` ends a batch on one. It writes ONE line of the tier's (`snapshot::CARRIED`: `change` whole, `reason`, `ruling`); the
//! tier's next step reads it (`snapshot/carry.rs`), and a snapshot a wait would cut at or before that commit is run whole, to
//! `staging`'s tip.
//!
//! WHY: on 2026-12-13 the ruling ask:tier-dcd61d460b-stuck said to carry the tier on dcd61d460b's head, and no make target did; the
//! tier kept snapshotting `staging` cut at dcd61d460b (check-2527 to check-2536), a restart walked the cut one revert on
//! (ask:tier-dcd61d460b-no-carry), and the third ask (ask:tier-cut-1e9f056751) was ruled a process fault.
//!
//! REFUSED, nothing written: no commit or reason of two words (exit 2), a reason naming no `ask:<trigger>` (exit 2), a trigger no
//! ruling holds or one whose row does not name the commit (its short sha; exit 1), a commit that names none, one not on `staging`
//! over `develop` (exit 1), or one already carried past (exit 1).

use std::path::Path;

use l7r_gate_core::Reply;
use l7r_gate_land::land::branches::{self, short, DEVELOP, STAGING};
use serde_json::json;

use super::{names_batch, refuse, roots, ruling, trigger_of};
use crate::snapshot::{lines, CARRIED};

const USAGE: &str = "lane: make tier-carry C=<commit> REASON=\"<why, two words or more, naming the round arbiter's ruling it carries out: ask:<trigger>>\"\n";

/// `make tier-carry`: the correctness tier of the lane under `common` carried past `change` on `reason`, run from `cwd` (the module's
/// doc).
#[must_use]
pub fn carry(common: &Path, cwd: &Path, change: Option<&str>, reason: Option<&str>) -> Reply {
    let change = change.map(str::trim).unwrap_or_default();
    let reason = reason.map(str::trim).unwrap_or_default();
    if change.is_empty() || !l7r_shared::escape::enough(reason) {
        return refuse(USAGE.to_owned(), 2);
    }
    let Some(trigger) = trigger_of(reason) else {
        return refuse("lane: the correctness tier is carried past a commit only on the round arbiter's ruling - REASON= names its trigger (ask:<trigger>), and make arbiter-ask asks one\n".to_owned(), 2);
    };
    let Some(row) = ruling(&roots(common, cwd), &trigger) else {
        return refuse(
            format!("lane: no ruling of the round arbiter holds the trigger {trigger} - make arbiter-ask asks one\n"),
            1,
        );
    };
    let Some(sha) = crate::lane::git(
        cwd,
        &[
            "rev-parse",
            "--verify",
            "-q",
            &format!("{change}^{{commit}}"),
        ],
    ) else {
        return refuse(format!("lane: {change} names no commit\n"), 1);
    };
    let sha = sha.trim().to_owned();
    let tip = |name: &str| branches::tip(cwd, name).ok().flatten().unwrap_or_default();
    let on = |rev: &str| {
        !rev.is_empty()
            && crate::lane::git(cwd, &["merge-base", "--is-ancestor", &sha, rev]).is_some()
    };
    if !on(&tip(STAGING)) || on(&tip(DEVELOP)) {
        return refuse(
            format!("lane: {} is not a commit of staging over develop - the tier snapshots only those\n", short(&sha)),
            1,
        );
    }
    if !names_batch(&row.to_string(), &short(&sha)) {
        return refuse(
            format!("lane: the ruling {trigger} does not name {} - name the ruling that carries the tier past it\n", short(&sha)),
            1,
        );
    }
    if lines(common)
        .iter()
        .any(|l| l["event"] == CARRIED && l["change"] == sha.as_str())
    {
        return refuse(
            format!(
                "lane: the correctness tier is already carried past {}\n",
                short(&sha)
            ),
            1,
        );
    }
    let fields = json!({"change": sha, "reason": reason, "ruling": trigger});
    crate::snapshot::line(common, CARRIED, &fields).map_or_else(
        |e| refuse(format!("{e}\n"), 1),
        |()| Reply {
            stdout: format!(
                "lane: the correctness tier is carried past {} on {trigger}: a snapshot a wait would cut at or before it runs whole, to staging's tip, from its next step\n",
                short(&sha)
            ),
            stderr: String::new(),
            code: 0,
        },
    )
}
