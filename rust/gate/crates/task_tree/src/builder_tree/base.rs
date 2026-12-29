// PROCESS: WORK_COMPARED_WITH_DEVELOP.starts_at_develop
// The builder's start base. The tree of a handout with no `at=`, held and out of the
// registry's turn, stands at `develop`'s tip, or at `staging`'s where the task needs what only `staging` holds (`start.rs`), the commit
// kept at `refs/karo/base/<feature>-<tasks>` until the tree's release. `develop` itself never moves here: only the correctness tier moves
// it. The registry's entry records each such handout's start and its base's sha (`karo_text::builder_pool::Started`), the word `origin`
// standing for every start but those two, so a hand-in follows its tree's start.
//
// Nothing is asked of main: a handout that merged it would be refused whenever the merge failed, and no builder could start until that
// was repaired. The correctness tier's runner takes what main holds into `staging` and files the repair of a conflict
// (`lane_tier/src/snapshot.rs`), so no builder needs it.
//
// The land crate builds on this one, so its doors are run as the gate binary's program (`Env::land`).

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use karo_gate_core::Reply;

use karo_text::builder_pool::{self, Started};

use super::start::{Start, STAGING};
use super::{git, lock, refused, text, Env, Pool};

// `develop`'s branch, which the correctness tier alone moves.
pub const DEVELOP: &str = "refs/heads/develop";

// The tip of `develop` in the clone, or the refusal where it is missing or could not be read ([`tip_of`]).
pub(super) fn develop_tip(p: &Pool) -> Result<String, String> {
    tip_of(
        tip_read(p, DEVELOP),
        DEVELOP,
        &p.clone,
        "a builder's tree starts at develop and ",
    )
}

// The tip of `staging` in the clone, or the refusal where it is missing or could not be read ([`tip_of`]).
pub(super) fn staging_tip(p: &Pool) -> Result<String, String> {
    tip_of(tip_read(p, STAGING), STAGING, &p.clone, "")
}

// `git rev-parse -q --verify <name>^{commit}` in the clone, its start retried.
fn tip_read(p: &Pool, name: &str) -> std::io::Result<std::process::Output> {
    crate::git_out(
        &p.clone,
        &["rev-parse", "-q", "--verify", &format!("{name}^{{commit}}")],
    )
}

// A branch tip's read answered: the commit `git rev-parse` printed for `name` in `clone`, or the refusal, `so` before a missing
// branch's. A git that did not start is told apart from a branch that is not there: read as an empty tip, it would check the tree out
// at nothing and keep nothing as its base.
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

// One door of the gate binary's `land` (`Env::land`'s words), run in `tree`: its exit code, stdout and stderr.
pub(super) fn door(land: &[String], tree: &Path, args: &[&str]) -> (i32, String, String) {
    let Some((exe, first)) = land.split_first() else {
        return (
            2,
            String::new(),
            "the gate binary is not known, so its land doors cannot run\n".to_owned(),
        );
    };
    let mut door = Command::new(exe);
    door.args(first).args(args).current_dir(tree);
    match karo_os::spawn::output(&mut door) {
        Ok(o) => (
            o.status.code().unwrap_or(2),
            String::from_utf8_lossy(&o.stdout).into_owned(),
            String::from_utf8_lossy(&o.stderr).into_owned(),
        ),
        Err(e) => (2, String::new(), format!("{exe} could not run: {e}\n")),
    }
}

// The held tree `tree` brought to its own base, `develop`'s tip - or, where `staging` gives why, `staging`'s: what was said and
// the base's sha, or why the handout is refused. The clone's HEAD is filed beside it (`filing.rs`).
pub fn develop(
    p: &Pool,
    tree: &Path,
    tasks: &[String],
    feature: &str,
    staging: Option<&str>,
    env: &Env,
) -> Result<(String, String), String> {
    let refused = |what: &str, said: &str| {
        format!("builder-tree: refused - no tree handed out: at its start, develop, {what} in {}: {said}", tree.display())
    };
    // the coordinator's HEAD filed apart, which no builder's tree waits for
    let mut said = super::filing::beside(p, env);
    let base = if staging.is_some() {
        staging_tip(p)?
    } else {
        develop_tip(p)?
    };
    let short = base.get(..10).unwrap_or(&base);
    if git(tree, &["checkout", "-q", "-f", "--detach", &base]).0 != Some(0) {
        return Err(refused(
            &format!("git checkout --detach {short} failed"),
            "make builder-tree again\n",
        ));
    }
    if let Some(why) = staging {
        let _ = writeln!(
            said,
            "builder-tree: the tree stands at staging's tip {short} ({why}, 468 T49)"
        );
        // PROCESS: WORK_COMPARED_WITH_DEVELOP.staging_start
        // kept in the pool's log too: the brief a runner sends leaves the line out, so which case began a tree could not be counted (S2215)
        super::log_line(
            p,
            &serde_json::json!({"utc": env.now, "event": "staging-start", "tree": tree, "detail": format!("{feature} {}", tasks.join(",")), "why": why}),
        );
    }
    let at = builder_pool::base_ref(feature, tasks);
    git(&p.clone, &["update-ref", &at, &base]);
    let _ = writeln!(
        said,
        "builder-tree: the tree's own base {short} kept at {at} until its release (develop is not moved)"
    );
    Ok((said, base))
}

// The start recorded on the held tree's registry entry, in the registry's turn: what went wrong as a line, empty when nothing did.
pub fn record(p: &Pool, env: &Env, tree: &Path, start: &str, base: &str) -> String {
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

// The crates a brief named (`make builder-brief CRATE=`, words split at blanks and commas) kept on its held tree's registry entry, in
// the registry's turn, for the overlap rule to read where the tree's task lines name nothing: what went wrong as a line, empty when
// nothing did.
#[must_use]
pub fn record_crates(common: &Path, env: &Env, tree: &Path, crates: &str) -> String {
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

// The tree's own base ref dropped at its hold's end. An `origin` start has none, and deleting a missing ref does no harm.
pub(super) fn unbase(p: &Pool, feature: &str, tasks: &[String]) {
    git(
        &p.clone,
        &["update-ref", "-d", &builder_pool::base_ref(feature, tasks)],
    );
}

// The held tree's base made and its start recorded: at `develop` the tree's own base, else the start's own commit. What was said and the
// base's sha, or the refusal with the hold released.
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

// A cold handout's new tree brought to its base as a warm one is ([`based`]); a refused one already released.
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
