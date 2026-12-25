// THE COORDINATOR'S HEAD FILED ONTO `staging` BESIDE A HANDOUT. At a `develop` start the tree stands at `develop`'s or `staging`'s tip
// and the hand-in applies onto `staging`, so no builder waits for the coordinator's own commits. A handout only sees that they are filed:
// it starts this filing apart ([`beside`]) and goes on. Filed inside the handout, one replay held a builder's tree and the runner's next
// starts for 279 s and then refused the handout, since the filing stopped on the coordinator's own conflict (observed 2026-12-25,
// method: `/proc` read every 0.3 s through the brief of S1390).
//
// - One filing runs at a time, by its lock. A HEAD that moves meanwhile is filed at the next handout.
// - It works in a scratch tree of its own (`land --file-beside`), never the builder's or the coordinator's.
// - Nobody reads its output, so what the session must know goes on the lane's log, once for each HEAD ([`said`]): a filing that stopped or
//   ran past its limit (`Env::limit`) wakes the session; a HEAD left alone for a commit that is the session's to file does not.

use std::path::Path;
use std::process::{Command, Stdio};

use l7r_gate_core::Reply;
use serde_json::json;

use super::base::door;
use super::start::STAGING;
use super::{git, reply, settled, text, Env, Pool};

// The filing's lock, in the git common directory.
pub const LOCK: &str = "l7r-file-head.lock";
// The `why` of its lines on the lane's log.
pub(super) const WHY: &str = "file-head";
// The verb of `builder-tree` that files it.
pub(super) const VERB: &str = "file-head";

// The clone's HEAD filed onto `staging` beside a handout, where `staging` lacks it: what was said. Only at a `staged` hand-in base: at
// `clone` the HEAD is routinely past `staging` and the door refuses. With no program known to file it apart it is filed in this process.
// Never a refused handout.
// PROCESS: `POOL_TREES_KEPT_BUSY.unfiled_commits_hold_no_tree`
pub(super) fn beside(p: &Pool, env: &Env) -> String {
    if !env.staged || unfiled_head(p).is_none() {
        return String::new();
    }
    let Some((program, args)) = env.beside.split_first() else {
        let r = file_head(p, env);
        return format!("{}{}", r.stdout, r.stderr);
    };
    let mut filing = Command::new(program);
    filing
        .args(args)
        .current_dir(&p.clone)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    match l7r_base::spawn::spawn(&mut filing) {
        Ok(_) => "builder-tree: the clone's HEAD is being filed onto staging, beside this handout\n".to_owned(),
        Err(e) => format!("builder-tree: the clone's HEAD is not filed onto staging ({program}: {e}) - the handout stands; file it: make file-staged in {}\n", p.clone.display()),
    }
}

// `builder-tree file-head`: the clone's HEAD filed onto `staging`, where `staging` lacks it, no other filing of it runs and each commit it
// carries is one a handout may file (`settled.rs`'s `filing`). Exit 1 where the filing stopped.
pub(super) fn file_head(p: &Pool, env: &Env) -> Reply {
    let lock = match l7r_base::tool::flock_within(&p.common.join(LOCK), 0.0) {
        Ok(Some(held)) => held,
        Ok(None) => {
            let busy = "builder-tree: another filing of the clone's HEAD is under way\n";
            return reply(busy.to_owned(), String::new(), 0);
        }
        Err(e) => {
            let why =
                format!("builder-tree: the clone's HEAD is not filed onto staging: {LOCK}: {e}\n");
            return reply(String::new(), why, 1);
        }
    };
    let made = filed(p, env);
    l7r_base::tool::flock_released(&lock);
    made
}

// [`file_head`] under its lock.
fn filed(p: &Pool, env: &Env) -> Reply {
    let Some(head) = unfiled_head(p) else {
        let none = "builder-tree: staging holds the clone's HEAD already\n";
        return reply(none.to_owned(), String::new(), 0);
    };
    let carried = match settled::filing(p) {
        Ok(n) => n,
        Err(left) => {
            said(&p.common, env, &head, &left, true);
            return reply(left, String::new(), 0);
        }
    };
    // under its limit where the program is known, so a filing that hangs ends, lets its lock go and is said
    let land = if env.land.is_empty() {
        Vec::new()
    } else {
        [&env.limit[..], &env.land].concat()
    };
    let (code, out, err) = door(&land, &p.clone, &["--file-beside", &head]);
    if code != 0 {
        let why = format!("builder-tree: the clone's HEAD could not be filed onto staging (exit {code}): {out}{err}file it: make file-staged in {}\n", p.clone.display());
        said(&p.common, env, &head, &why, false);
        return reply(String::new(), why, 1);
    }
    let own = if carried > 0 {
        format!("{carried} commit(s) of the clone's own filed onto staging with its HEAD (spec and coordinator files only, 468 T10): ")
    } else {
        String::new()
    };
    reply(format!("builder-tree: {own}{out}{err}"), String::new(), 0)
}

// `line` on the lane's log, once for each `head`: a wake, or none where `quiet`. A log that cannot be written changes nothing: the same is
// said at the next handout.
fn said(common: &Path, env: &Env, head: &str, line: &str, quiet: bool) {
    let log = l7r_lane::lane_log::write::path(common);
    let known = l7r_lane::lane_log::lines_with(&log, &[head])
        .iter()
        .any(|l| l["why"] == WHY && l["head"] == head && l["info"] == quiet);
    if !known {
        let fields = json!({"why": WHY, "head": head, "line": line.trim_end(), "info": quiet});
        let _ = l7r_lane::lane_log::write::append(common, &env.now, "owed", &fields);
    }
}

// The clone's HEAD where `refs/heads/staging` lacks it, none where staging holds it or either cannot be read.
fn unfiled_head(p: &Pool) -> Option<String> {
    let (code, out) = git(&p.clone, &["rev-parse", "-q", "--verify", "HEAD^{commit}"]);
    // one expression, since the clone's HEAD always resolves where a tree is handed out: a branch for a HEAD that does not would be one no
    // test could reach
    let head = Some(text(&out)).filter(|h| code == Some(0) && !h.is_empty())?;
    let (code, _) = git(&p.clone, &["merge-base", "--is-ancestor", &head, STAGING]);
    (code == Some(1)).then_some(head)
}
