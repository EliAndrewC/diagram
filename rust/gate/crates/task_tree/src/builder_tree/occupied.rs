// A TREE ITS BUILDER STILL WORKS IN IS NOT FREED BY HAND (477 T554): at 05:31Z on 2026-12-15 the coordinator ran `make
// builder-tree-release` for 486 T17's tree b4, meaning the stale b1, while T17's runner resume worked in b4; T17's finished, CLEAR
// hand-in was then refused (it held no pool tree), re-holding was refused by the memory and builder-count gates though no compile
// was owed, and the pool file was restored by hand. So the hand release (`make builder-tree-release`, the `release` subcommand;
// never a hand-in's or a landing's own release) is refused while the tree's builder reads as at work by the watchdog's own test
// (the lane_watch crate's `watchdog::orphan`, 477 T487, which reads these two functions): a process stands in the tree ([`builders`]), or
// an agent the asking session's transcript reads as running names it in its brief ([`named`]). The asker's own process and its
// ancestors are never the tree's builder at work but the asker: a builder told by its hand-in to free its own tree frees it.
// `RELEASE_OK` with a reason of two words or more is the escape, said. A hand release writes a `hand-release` line of the pool's
// log beside its `release` line, its hold's recorded start and base kept on it, which [`super::rehold`] reads.
//
// A TREE'S OWN PRE-WARM IS NO BUILDER (494 T76, [`builders`]): `prewarm.rs` starts it in the tree, an idle tree's or a handout's, and
// it goes on there after a handout. 491 T09's tree, its builder ended, was refused its release for the idle pre-warm alone. So the
// release, the re-hold and the watchdog leave out the pre-warm and every process under it; what DROPS a tree from disk (`shed.rs`)
// still waits for it ([`cwd_in`]).

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use l7r_base::builder_pool::{self, Tree};
use l7r_gate_core::Reply;
use serde_json::json;

use super::{holds, log_line, refused, Env, Pool};

// The processes under `proc` (`/proc`) standing in `tree` - their `cwd` the tree or under it - as (pid, name), in pid order.
#[must_use]
pub fn standing(proc: &Path, tree: &Path) -> Vec<(u32, String)> {
    let mut found: Vec<(u32, String)> = std::fs::read_dir(proc)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let pid = e.file_name().to_str()?.parse::<u32>().ok()?;
            let cwd = std::fs::read_link(e.path().join("cwd")).ok()?;
            cwd.starts_with(tree).then(|| (pid, comm(proc, pid)))
        })
        .collect();
    found.sort_unstable();
    found
}

// Whether process `pid` under `proc` is a tree's pre-warm (`prewarm.rs`'s `rust prewarm --since <base>`, through its wrapper or as
// the tool itself) or runs under one.
fn prewarms(proc: &Path, pid: u32) -> bool {
    line_of(proc, pid).iter().any(|p| {
        let line = std::fs::read(proc.join(p.to_string()).join("cmdline")).unwrap_or_default();
        let words: Vec<&[u8]> = line.split(|b| *b == 0).collect();
        words.windows(2).any(|w| w == [&b"prewarm"[..], b"--since"])
    })
}

// The processes of [`standing`] that may be a builder's: the tree's pre-warm left out (the module's doc).
#[must_use]
pub fn builders(proc: &Path, tree: &Path) -> Vec<(u32, String)> {
    let mut all = standing(proc, tree);
    all.retain(|(pid, _)| !prewarms(proc, *pid));
    all
}

// Whether any process under `proc` (`/proc`) stands in `tree`, its pre-warm too: its `cwd` the tree or under it.
#[must_use]
pub fn cwd_in(proc: &Path, tree: &Path) -> bool {
    !standing(proc, tree).is_empty()
}

// Whether one of `briefs` names `tree`: its path, not followed by a character a longer tree's name would go on with (`b1`, not
// `b10`).
#[must_use]
pub fn named(briefs: &[String], tree: &Path) -> bool {
    let path = tree.display().to_string();
    briefs.iter().any(|b| {
        b.match_indices(&path).any(|(i, _)| {
            b[i + path.len()..]
                .chars()
                .next()
                .is_none_or(|c| !(c.is_alphanumeric() || c == '-' || c == '_'))
        })
    })
}

// Process `pid`'s name under `proc`, "" where it cannot be read.
fn comm(proc: &Path, pid: u32) -> String {
    std::fs::read_to_string(proc.join(pid.to_string()).join("comm"))
        .unwrap_or_default()
        .trim_end()
        .to_owned()
}

// Process `pid`'s parent under `proc` (the field after the name's closing parenthesis and the state in its `stat`), none where
// it cannot be read.
fn parent(proc: &Path, pid: u32) -> Option<u32> {
    let stat = std::fs::read_to_string(proc.join(pid.to_string()).join("stat")).ok()?;
    let (_, rest) = stat.rsplit_once(')')?;
    rest.split_whitespace().nth(1)?.parse().ok()
}

// `pid` and its ancestors under `proc`, up to the first it cannot read or has seen (a loop in a fixture ends it).
fn line_of(proc: &Path, pid: u32) -> Vec<u32> {
    let mut line = vec![pid];
    while let Some(up) = parent(proc, line[line.len() - 1]).filter(|&u| u > 0 && !line.contains(&u))
    {
        line.push(up);
    }
    line
}

// The briefs of the agents the session `env.session` reads as running (its transcript under `env.config`'s projects), none where
// no transcript is found or it cannot be read.
#[must_use]
pub fn briefs(env: &Env) -> Vec<String> {
    transcript(&env.config, &env.session)
        .and_then(|t| l7r_set_down::guards::set_down_hooks::running_briefs(&t).ok())
        .unwrap_or_default()
}

// The session `sid`'s transcript, `<config>/projects/<any>/<sid>.jsonl`; none where `sid` is empty or no such file stands.
fn transcript(config: &Path, sid: &str) -> Option<PathBuf> {
    if sid.is_empty() {
        return None;
    }
    let name = format!("{sid}.jsonl");
    std::fs::read_dir(config.join("projects"))
        .ok()?
        .flatten()
        .map(|d| d.path().join(&name))
        .find(|p| p.is_file())
}

// What says `tree`'s builder is at work, "" where nothing does: the [`builders`] standing in it (the asker's own line left out,
// and none at all where the asker stands in it), and a running agent's brief naming it.
pub(super) fn at_work(env: &Env, tree: &Path, briefs: &[String]) -> String {
    let own = line_of(&env.proc, std::process::id());
    let all = builders(&env.proc, tree);
    if all.iter().any(|(pid, _)| own.contains(pid)) {
        return String::new();
    }
    let mut said = String::new();
    if !all.is_empty() {
        let shown: Vec<String> = all
            .iter()
            .take(3)
            .map(|(pid, name)| format!("pid {pid} {name}").trim_end().to_owned())
            .collect();
        let more = all.len().saturating_sub(3);
        let more = if more > 0 {
            format!(" and {more} more")
        } else {
            String::new()
        };
        let _ = write!(
            said,
            "{} process(es) stand in it ({}{more})",
            all.len(),
            shown.join(", ")
        );
    }
    if named(briefs, tree) {
        let join = if said.is_empty() { "" } else { "; " };
        let _ = write!(
            said,
            "{join}a running agent's brief of this session names it"
        );
    }
    said
}

// The hand release of the trees `tasks` of `feature` hold: refused while one's builder is at work ([`at_work`]) unless
// `env.release_ok` gives a reason; else [`super::release`], each freed tree's `hand-release` line written with its hold's recorded
// start.
#[must_use]
pub fn release(p: &Pool, tasks: &[String], feature: &str, env: &Env) -> Reply {
    // 494 T49: held from before the tree's builder is looked for, so one the runner is starting there is found, not freed under
    let _turn = match super::briefing_turn(p, tasks, feature, env) {
        Ok(turn) => turn,
        Err(no) => return no,
    };
    let held: Vec<Tree> = builder_pool::read(&p.common)
        .into_iter()
        .filter(|t| holds(t, tasks, feature))
        .collect();
    let briefs = if held.is_empty() {
        Vec::new()
    } else {
        briefs(env)
    };
    let mut passed = String::new();
    for t in &held {
        let work = at_work(env, &t.tree, &briefs);
        if work.is_empty() {
            continue;
        }
        if !l7r_base::escape::enough(&env.release_ok) {
            return refused(format!(
                "builder-tree: refused - {} is held by {} and its builder reads as at work there: {work}. Freed now, its hand-in is refused (it holds no pool tree) and the next handout may take a tree in use (486 T17, 2026-12-15). Wait for its report; only where it is gone: make builder-tree-release T={} F={} RELEASE_OK=\"<why, two words or more>\"\n",
                t.tree.display(),
                t.holder(),
                t.tasks.join(","),
                t.feature
            ));
        }
        let _ = writeln!(
            passed,
            "builder-tree: {} released on RELEASE_OK: {} (its builder read as at work: {work})",
            t.tree.display(),
            env.release_ok
        );
    }
    let started: Vec<Option<builder_pool::Started>> = held
        .iter()
        .map(|t| builder_pool::started(&p.common, &t.tree))
        .collect();
    let mut r = super::release(p, tasks, feature, env);
    if r.code == 0 {
        for (t, s) in held.iter().zip(started) {
            let (start, base) = s.map(|s| (s.start, s.base)).unwrap_or_default();
            log_line(
                p,
                &json!({"utc": env.now, "event": HAND_RELEASE, "tree": t.tree, "detail": t.holder(),
                    "start": start, "base": base, "builders": env.builders}),
            );
        }
    }
    r.stderr.insert_str(0, &passed);
    r
}

// The pool log's event a hand release writes beside its `release` line.
pub(crate) const HAND_RELEASE: &str = "hand-release";
