//! THE BUILDER'S START BASE (feature 461 T134, plan D18, D13 as amended): at `start-base` = `develop` (`l7r_shared::tiers`), a
//! handout's tree, held and out of the registry's turn, first takes main into `staging` (`land --take-main`: the coordinator's
//! pushed filings and the landing's own commits under `staging` before any hand-in onto it), then stands at `develop`'s tip and,
//! where `origin/main` holds commits `develop` lacks, merges `origin/main` there as the TREE'S OWN base (`land --merge-main`, the
//! taking's rules, no branch moved) - kept at `refs/l7r/base/<feature>-<tasks>` until the tree's release. `develop` itself never
//! moves here: only the correctness tier moves it (D16). The registry's entry records the start and the base's sha at every
//! handout (`l7r_shared::builder_pool::Started`), `origin` too, so a hand-in follows its tree's start whatever the knob says later.
//!
//! The land crate builds on this one, so its two doors are run as the gate binary's programs (`Env::land`), as the no-commit
//! carry's is. Read from the clone's refs as they stand, no fetch: D13's refusal, asked first, holds the clone's HEAD equal to
//! `origin/main`, which the prompt hook's `sync-in` fetches each turn (`settled.rs`'s reading, the easier route).

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use l7r_gate_core::Reply;

use l7r_shared::builder_pool::{self, Started};

use super::start::{Start, STAGING};
use super::{git, lock, refused, text, Env, Pool};

/// `develop`'s branch, which the correctness tier alone moves.
pub(super) const DEVELOP: &str = "refs/heads/develop";

/// The tip of `develop` in the clone, or the refusal where it is missing or could not be read ([`tip_of`]).
pub(super) fn develop_tip(p: &Pool) -> Result<String, String> {
    tip_of(
        tip_read(p, DEVELOP),
        DEVELOP,
        &p.clone,
        "start-base is develop and ",
    )
}

/// The tip of `staging` in the clone, or the refusal where it is missing or could not be read ([`tip_of`]). 462 T647: an unread
/// tip was "", and a handout checked its tree out at "" and kept "" as its base ref.
pub(super) fn staging_tip(p: &Pool) -> Result<String, String> {
    tip_of(tip_read(p, STAGING), STAGING, &p.clone, "")
}

/// `git rev-parse -q --verify <name>^{commit}` in the clone, its start retried.
fn tip_read(p: &Pool, name: &str) -> std::io::Result<std::process::Output> {
    crate::git_out(
        &p.clone,
        &["rev-parse", "-q", "--verify", &format!("{name}^{{commit}}")],
    )
}

/// A branch tip's read answered: the commit `git rev-parse` printed for `name` in `clone`, or the refusal - git did not start (its
/// tries spent, `l7r_shared::spawn`; before 462 T647 said as no such branch), or `so` and no such branch.
pub(super) fn tip_of(
    read: std::io::Result<std::process::Output>,
    name: &str,
    clone: &Path,
    so: &str,
) -> Result<String, String> {
    let at = clone.display();
    match read {
        Err(e) => Err(format!("builder-tree: refused - no tree handed out: {name} could not be read in {at}: git did not start ({e}) - run it again\n")),
        Ok(o) if o.status.success() => Ok(text(&o.stdout)),
        Ok(_) => Err(format!("builder-tree: refused - no tree handed out: {so}{name} does not exist in {at} - make tiers-init makes it\n")),
    }
}

/// One door of the gate binary's `land`, run in `tree`: its exit code, stdout and stderr.
pub(super) fn door(env: &Env, tree: &Path, args: &[&str]) -> (i32, String, String) {
    let Some((exe, first)) = env.land.split_first() else {
        return (
            2,
            String::new(),
            "the gate binary is not known, so its land doors cannot run\n".to_owned(),
        );
    };
    match Command::new(exe)
        .args(first)
        .args(args)
        .current_dir(tree)
        .output()
    {
        Ok(o) => (
            o.status.code().unwrap_or(2),
            String::from_utf8_lossy(&o.stdout).into_owned(),
            String::from_utf8_lossy(&o.stderr).into_owned(),
        ),
        Err(e) => (2, String::new(), format!("{exe} could not run: {e}\n")),
    }
}

/// The held tree `tree` brought to its own base at `develop` (the module's doc) - or, where `staging` gives why (468 T49,
/// `start.rs`), to `staging`'s tip once main is taken in and the clone's HEAD filed: what was said and the base's sha, or why the
/// handout is refused. A conflict taking main into `staging` is said, not refused: its repair is filed (`take_main`), and the
/// tree's own base is merged apart.
pub(super) fn develop(
    p: &Pool,
    tree: &Path,
    tasks: &[String],
    feature: &str,
    staging: Option<&str>,
    env: &Env,
) -> Result<(String, String), String> {
    let refused = |what: &str, said: &str| {
        format!("builder-tree: refused - no tree handed out: at start-base develop, {what} in {}: {said}", tree.display())
    };
    let (code, out, err) = door(env, tree, &["--take-main"]);
    if code != 0 && code != 3 {
        return Err(refused("main could not be taken into staging", &err));
    }
    let mut said = format!("builder-tree: {out}{err}");
    // the clone's HEAD under staging (464 T130): the sync's merges of main, all `settled.rs` let through, filed from this tree -
    // at `staged` only (lane-40 f69): `develop` with `hand-in-base` `clone` is allowed, its HEAD routinely past staging, and the
    // door refuses off `staged`, which refused every handout there
    if let Some(head) = env.staged.then(|| unfiled_head(p)).flatten() {
        // the clone's own spec-cycle commits it carries (468 T10, `settled.rs` let them through), counted before staging holds
        // them: said in the filing's one line
        let carried =
            super::settled::own(p).map_or(0, |o| o.iter().filter(|c| c.fileable()).count());
        let (code, out, err) = door(env, tree, &["--file-onto-staging", &head]);
        if code != 0 {
            return Err(refused(
                "the clone's sync merge could not be filed onto staging",
                &format!("{out}{err}file it from the clone: make file-staged in {}, then make builder-tree again\n", p.clone.display()),
            ));
        }
        if carried > 0 {
            let _ = write!(said, "builder-tree: {carried} commit(s) of the clone's own filed onto staging with its HEAD (spec and coordinator files only, 468 T10): {out}{err}");
        } else {
            let _ = write!(said, "builder-tree: {out}{err}");
        }
    }
    let base = if let Some(why) = staging {
        // the tip as it stands once main is taken in and the HEAD filed, which moved it
        let tip = staging_tip(p)?;
        git(tree, &["checkout", "-q", "-f", "--detach", &tip]);
        let _ = writeln!(
            said,
            "builder-tree: the tree stands at staging's tip {} ({why}, 468 T49)",
            tip.get(..10).unwrap_or(&tip)
        );
        tip
    } else {
        let (code, out, err) = door(env, tree, &["--merge-main", DEVELOP]);
        // 470 T108: a merge the rules cannot finish (exit 3) refuses every handout over the same pair of tips, so the pair is
        // recorded for the pool-idle Stop, which holds no stop over a free tree while it stands (a record unwritten costs one block)
        if code == 3 {
            if let Some((develop, main)) = l7r_shared::base_refused::tips(&p.common) {
                let _ = l7r_shared::base_refused::record(&p.common, &develop, &main, &err);
            }
            episode::refused(
                p,
                env,
                tree,
                &format!("{feature} {}", tasks.join(" ")),
                &err,
            );
        } else if code == 0 {
            episode::cleared(p, env, tree, &format!("{feature} {}", tasks.join(" ")));
        }
        if code != 0 {
            return Err(refused(
                "origin/main could not be merged onto develop's tip as the tree's own base",
                &err,
            ));
        }
        let _ = write!(said, "builder-tree: {err}");
        out.trim().to_owned()
    };
    let at = builder_pool::base_ref(feature, tasks);
    git(&p.clone, &["update-ref", &at, &base]);
    let _ = writeln!(
        said,
        "builder-tree: the tree's own base {} kept at {at} until its release (develop is not moved)",
        base.get(..10).unwrap_or(&base)
    );
    Ok((said, base))
}

/// THE HANDOUT'S MAIN-MERGE REFUSALS, COUNTED (468 T221; the GM 2026-12-05: how often does main conflicting with develop block the
/// handout, and what does it cost): each handout refused because `origin/main` would not merge onto `develop`'s tip writes one
/// `base-refused` line on the pool's log (the files the merge stops in, both tips), and the first handout whose merge passes after
/// one writes one `base-cleared` line - an episode `make tier-counts` reads from its first refusal to that end. Before T221 the
/// refusal wrote nothing, so a measure-reader found only take-then-release pairs and could count no episode.
pub(super) mod episode {
    use std::path::Path;

    use serde_json::{json, Value};

    use super::super::{log_line, Env, Pool};
    use l7r_shared::base_refused::tips;

    /// The tips as the line names them, empty where one cannot be read.
    fn pair(p: &Pool) -> (String, String) {
        tips(&p.common).unwrap_or_default()
    }

    /// The files a refusal's `said` names: the text after "stops in " up to its " - " (the door's "- aborted ..."), trimmed.
    pub(in crate::builder_tree) fn stops(said: &str) -> String {
        let rest = said.split_once("stops in ").map_or("", |(_, r)| r);
        let rest = rest.lines().next().unwrap_or_default();
        rest.rsplit_once(" - ")
            .map_or(rest, |(l, _)| l)
            .trim()
            .to_owned()
    }

    /// One `base-refused` line for the handout of `holder` in `tree`, the door having said `said`.
    pub(super) fn refused(p: &Pool, env: &Env, tree: &Path, holder: &str, said: &str) {
        let (develop, main) = pair(p);
        let line = json!({"utc": env.now, "event": "base-refused", "tree": tree, "detail": holder, "develop": develop, "main": main, "stops": stops(said)});
        log_line(p, &line);
    }

    /// One `base-cleared` line where the pool's log's last `base-` line is a refusal: the episode's end.
    pub(super) fn cleared(p: &Pool, env: &Env, tree: &Path, holder: &str) {
        let log = std::fs::read_to_string(p.common.join(super::super::LOG)).unwrap_or_default();
        let last = log
            .lines()
            .rev()
            .filter(|l| l.contains("\"base-"))
            .filter_map(|l| serde_json::from_str::<Value>(l).ok())
            .find(|v| v["event"] == "base-refused" || v["event"] == "base-cleared");
        if last.is_some_and(|v| v["event"] == "base-refused") {
            let (develop, main) = pair(p);
            let line = json!({"utc": env.now, "event": "base-cleared", "tree": tree, "detail": holder, "develop": develop, "main": main});
            log_line(p, &line);
        }
    }
}

/// The clone's HEAD where `refs/heads/staging` lacks it (464 T130), none where staging holds it or either cannot be read.
fn unfiled_head(p: &Pool) -> Option<String> {
    let (code, out) = git(&p.clone, &["rev-parse", "-q", "--verify", "HEAD^{commit}"]);
    // (one line, so no branch of its own stands unreached: the clone's HEAD always resolves where a tree is handed out)
    let head = Some(text(&out)).filter(|h| code == Some(0) && !h.is_empty())?;
    let (code, _) = git(&p.clone, &["merge-base", "--is-ancestor", &head, STAGING]);
    (code == Some(1)).then_some(head)
}

/// The start recorded on the held tree's registry entry, in the registry's turn: what went wrong as a line, empty when nothing did.
pub(super) fn record(p: &Pool, env: &Env, tree: &Path, start: &str, base: &str) -> String {
    let _turn = lock(&p.common, env.lock_tries);
    let at = Started {
        start: start.to_owned(),
        base: base.to_owned(),
    };
    builder_pool::set_started(&p.common, tree, &at)
        .err()
        .map(|e| format!("builder-tree: the start is not recorded: {e}\n"))
        .unwrap_or_default()
}

/// The crates a brief named (`make builder-brief CRATE=`, words split at blanks and commas) kept on its held tree's registry entry,
/// in the registry's turn, for the overlap rule to read where the tree's task lines name nothing (470 T35): what went wrong as a
/// line, empty when nothing did.
pub(crate) fn record_crates(common: &Path, env: &Env, tree: &Path, crates: &str) -> String {
    let crates: Vec<String> = crates
        .split([' ', ','])
        .filter(|c| !c.is_empty())
        .map(|c| c.trim_end_matches('/').to_owned())
        .collect();
    let _turn = lock(common, env.lock_tries);
    builder_pool::set_crates(common, tree, &crates)
        .err()
        .map(|e| format!("builder-brief: the brief's crates are not recorded: {e}\n"))
        .unwrap_or_default()
}

/// The tree's own base ref dropped at its hold's end (none stands for an `origin` start, and a missing ref is no matter).
pub(super) fn unbase(p: &Pool, feature: &str, tasks: &[String]) {
    git(
        &p.clone,
        &["update-ref", "-d", &builder_pool::base_ref(feature, tasks)],
    );
}

/// The held tree's base made and its start recorded (461 T134, `base.rs`): at `develop` the tree's own base, else the start's own
/// commit - what was said and the base's sha, or the refusal with the hold released.
pub(super) fn based(
    p: &Pool,
    tree: &Path,
    tasks: &[String],
    feature: &str,
    start: &Start,
    env: &Env,
) -> Result<(String, String), String> {
    let (mut said, sha, word) = if start.develop {
        let staging = start.staging.as_deref();
        match develop(p, tree, tasks, feature, staging, env) {
            Ok((said, sha)) => (
                said,
                sha,
                if staging.is_some() {
                    "staging"
                } else {
                    "develop"
                },
            ),
            Err(why) => {
                let _ = super::release(p, tasks, feature, env);
                return Err(why);
            }
        }
    } else {
        (String::new(), start.sha.clone(), "origin")
    };
    said.push_str(&record(p, env, tree, word, &sha));
    Ok((said, sha))
}

/// A cold handout's new tree brought to its base as a warm one is ([`based`]); a refused one already released.
pub(super) fn cold_based(
    p: &Pool,
    mut cold: Reply,
    tasks: &[String],
    feature: &str,
    start: &Start,
    env: &Env,
) -> Reply {
    if cold.code != 0 {
        return cold;
    }
    let tree = PathBuf::from(cold.stdout.trim());
    match based(p, &tree, tasks, feature, start, env) {
        Ok((said, _)) => {
            cold.stderr.push_str(&said);
            cold
        }
        Err(why) => refused(format!("{}{why}", cold.stderr)),
    }
}
