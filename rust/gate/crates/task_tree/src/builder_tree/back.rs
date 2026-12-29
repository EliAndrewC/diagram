// A light task turned back to the Rust builders with its work. A light tree compiles nothing, so its hand-in takes documents,
// comments and deletions said to be safe alone (the land crate's `hand_in/light.rs`). One that holds more is turned back here ([`turned_back`]): the tree's work whole
// - edits, new files, commits since its start - is kept as one commit at `refs/karo/keep/<feature>-<tasks>-light`, a [`BACK`] line of the
// pool's log names the tasks, that commit and the done commits its handout had applied, and the tree is freed. The commit is no done
// ref: the queue reads a done commit as built and would never offer the task again. From that line on the tasks are a Rust builder's
// whatever their tags say (`light::Lights`).
//
// The Rust builder starts with that work ([`applied`]): the tasks' next handout applies the commit onto its start uncommitted. The done
// commits a handout applies are left out, since the commit holds them already; each is logged `builds-on` again, so the hand-in
// supersedes their refs. A conflict is left unmerged for the builder. A task handed in after that log line starts as any other.
// A change the turned-back tree's rest still named (`dones/rest.rs`) may not be in that commit: the line keeps it as `rest`, and the
// next tree's rest names it again, or the hand-in would supersede its ref with the change lost.
//
// A TASK THAT WAITS ON ANOTHER ([`waiting`], `make builder-done WAITS=`): its builder's work is kept the same way, at
// `refs/karo/keep/<feature>-<tasks>-waits`, by a [`WAIT_BACK`] line, and its next handout starts with it. That line is not the light
// trees': a light task that waits is still a light builder's.
//
// A LIGHT BUILDER WITH NOTHING TO HAND IN names the runner's step in its report, and the runner gives its task the same way ([`given`]).

use std::path::Path;

use serde_json::{json, Value};

use karo_gate_core::Reply;
use karo_queue::builder_queue::light::BACK;
use karo_queue::builder_queue::staging_start::STAGING;
use karo_text::builder_pool::{self, Tree};
use karo_text::layout::Layout;

use super::{git, keep, log_in, pin, pool, release, some, Env, Pool, LOG};
use crate::dones::{apply_one, builds_on, built_on, name_now, rest};

// The event of the pool's log's line for a task that waits on another, its work kept.
pub const WAIT_BACK: &str = "wait-back";

// `held`'s tree turned back, its work measured from commit `since`, for `code`, what of it a light tree may not hand in: what was said, or
// why its work could not be kept - the tree then as it stood and still held.
// PROCESS: LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back
pub fn turned_back(
    p: &Pool,
    held: &Tree,
    since: &str,
    code: &[String],
    env: &Env,
) -> Result<Reply, String> {
    let (tree, holder) = (&held.tree, held.holder());
    let message =
        format!("{holder}'s work in a light tree, turned back to a Rust builder (497 T09)");
    let (name, commit) = kept(p, held, since, (BACK, "light", &message), env)?;
    let freed = cleared(p, held, since, env);
    let short = commit.get(..10).unwrap_or(&commit);
    Ok(Reply {
        stderr: format!(
            "hand-in: TURNED BACK - {} is a LIGHT tree, whose hand-in takes documents, comments and deletions that MSG says are safe, and this is more ({}). The work is kept at {name} ({short}) and the tree is freed: {holder} goes to a Rust builder next, whose tree starts with that work. Nothing more to do here: write your report and end.\n{}{}",
            tree.display(),
            some(code),
            freed.stdout,
            freed.stderr
        ),
        stdout: String::new(),
        code: 2,
    })
}

// The step `RUNNER: a Rust builder takes it` of a light builder that handed nothing in: `tasks` of `feature` made a Rust builder's under
// `common` at `now`, and the light tree `tree` freed where it still holds them. Work found in it is kept as a turned-back hand-in's is
// ([`turned_back`]), a clean tree keeps none. The log line comes before the release, so a run cut between them is finished by the next.
//
// # Errors
//
// Why the work could not be kept or the tree not freed: it is then still held.
// PROCESS: LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back
pub fn given(
    common: &Path,
    tree: &Path,
    (feature, tasks): (&str, &[String]),
    now: &str,
) -> Result<(), String> {
    let ours = |t: &Tree| {
        t.tree == tree && t.feature == feature && t.tasks.iter().any(|x| tasks.contains(x))
    };
    let clone = Layout::from_common(common).coordinator();
    let Some(held) = builder_pool::read(common).into_iter().find(ours) else {
        if !is_back((&clone, common), tree, (feature, tasks)) {
            let line = line_of(BACK, tree, feature, tasks, now);
            named(common, (feature, tasks), &line);
        }
        return Ok(());
    };
    let p = pool(&clone).map_err(|e| e.to_string())?;
    let mut env = Env::at(&clone);
    now.clone_into(&mut env.now);
    stepped(&p, &held, &env)
}

// [`given`] of the tree `held` as it is held in `p`.
pub(super) fn stepped(p: &Pool, held: &Tree, env: &Env) -> Result<(), String> {
    let (tree, holder) = (&held.tree, held.holder());
    let mut since = "HEAD".to_owned();
    if tree.is_dir() {
        let (code, base) = git(tree, &["merge-base", STAGING, "HEAD"]);
        if code == Some(0) {
            since = super::text(&base);
        }
    }
    let ours = (held.feature.as_str(), held.tasks.as_slice());
    if is_back((&p.clone, &p.common), tree, ours) {
        // cut before its release: only the freeing is left
    } else if !tree.is_dir() || clean(tree, &since) {
        let line = line_of(BACK, tree, ours.0, ours.1, &env.now);
        named(&p.common, ours, &line);
    } else {
        let message = format!("{holder}'s work in a light tree, given to a Rust builder (S1785)");
        kept(p, held, &since, (BACK, "light", &message), env)?;
    }
    let freed = cleared(p, held, &since, env);
    if freed.code == 0 {
        return Ok(());
    }
    Err(format!("{}{}", freed.stdout, freed.stderr)
        .trim()
        .to_owned())
}

// Whether the last line of each of `tasks` of `feature` gives it back from `tree`: a turned-back hand-in's, or that of a step cut before
// its release. The work is then kept, and what stands in the tree is what a cut cleaning left: a second line would hide the first's
// commit from the next handout.
fn is_back(at: (&Path, &Path), tree: &Path, (feature, tasks): (&str, &[String])) -> bool {
    tasks.iter().all(|t| {
        last_of(at, std::slice::from_ref(t), feature)
            .is_some_and(|l| l["event"] == BACK && l["tree"] == json!(tree))
    })
}

// Whether `tree` holds no change since commit `since`.
fn clean(tree: &Path, since: &str) -> bool {
    git(tree, &["status", "--porcelain"]).1.is_empty()
        && git(tree, &["diff", "--quiet", since, "HEAD"]).0 == Some(0)
}

// The pool log's line of `event` for the `tasks` of `feature` in `tree` at `now`.
fn line_of(event: &str, tree: &Path, feature: &str, tasks: &[String], now: &str) -> Value {
    let holder = format!("{feature} {}", tasks.join(","));
    json!({"utc": now, "event": event, "tree": tree, "detail": holder})
}

// `held`'s tree freed because its task waits on another, its work measured from commit `since`: what was kept, "" where the tree holds
// no change, then the release's reply; or why the work could not be kept - the tree then as it stood and still held.
pub fn waiting(p: &Pool, held: &Tree, since: &str, env: &Env) -> Result<(String, Reply), String> {
    let tree = &held.tree;
    let mut said = String::new();
    if !clean(tree, since) {
        let message = format!(
            "{}'s work, kept while its task waits (501 T81)",
            held.holder()
        );
        let (name, commit) = kept(p, held, since, (WAIT_BACK, "waits", &message), env)?;
        let short = commit.get(..10).unwrap_or(&commit);
        said = format!("its work kept at {name} ({short}), which its next tree starts with");
    }
    Ok((said, cleared(p, held, since, env)))
}

// The work of `held`'s tree since commit `since` kept as one commit at a ref of `label`, and an `event` line logged for each feature its
// tasks are of: the ref and the commit.
pub(super) fn kept(
    p: &Pool,
    held: &Tree,
    since: &str,
    (event, label, message): (&str, &str, &str),
    env: &Env,
) -> Result<(String, String), String> {
    let (tree, holder) = (&held.tree, held.holder());
    let (name, commit) = pin::keep_work(tree, &format!("{holder}-{label}"), since, message)?;
    let on = built_on(p, tree, &holder);
    let mut line = line_of(event, tree, &held.feature, &held.tasks, &env.now);
    line["commit"] = json!(commit);
    line["ref"] = json!(name);
    line["on"] = json!(on);
    line["rest"] = json!(rest::standing(tree));
    named(&p.common, (&held.feature, &held.tasks), &line);
    Ok((name, commit))
}

// `line` logged under `common` for each feature that `tasks` of `feature` are of, its tasks named: a repair spanning features names
// another's task `<feature>:<task>`, and the reader asks by feature.
fn named(common: &Path, (feature, tasks): (&str, &[String]), line: &Value) {
    let mut features: Vec<(String, Vec<String>)> = Vec::new();
    for t in tasks {
        let (key, task) = karo_text::names::own(feature, t);
        match features.iter_mut().find(|(k, _)| k == key) {
            Some((_, ts)) => ts.push(task.to_owned()),
            None => features.push((key.to_owned(), vec![task.to_owned()])),
        }
    }
    for (feature, tasks) in features {
        let mut line = line.clone();
        line["feature"] = json!(feature);
        line["tasks"] = json!(tasks);
        log_in(common, &line);
    }
}

// `held`'s tree put back at commit `since`, its work kept, and freed: the release's reply.
fn cleared(p: &Pool, held: &Tree, since: &str, env: &Env) -> Reply {
    git(&held.tree, &["checkout", "-q", "-f", "--detach", since]);
    git(&held.tree, &["clean", "-fdq"]);
    release(p, &held.tasks, &held.feature, env)
}

// Whether the log's line `l` says a task's work was kept for its next handout.
fn keeps(l: &Value) -> bool {
    l["event"] == BACK || l["event"] == WAIT_BACK
}

// The last line that [`keeps`] the work of one of `tasks` of `feature`, and its commit; none where the task was handed in since.
fn back_of(p: &Pool, tasks: &[String], feature: &str) -> Option<Value> {
    last_of((&p.clone, &p.common), tasks, feature).filter(|l| keeps(l) && l["commit"].is_string())
}

// The last line under `common` that [`keeps`] the work of one of `tasks` of `feature` or says it handed in, a task
// moved since read by its name now, by the task map under `clone`.
fn last_of((clone, common): (&Path, &Path), tasks: &[String], feature: &str) -> Option<Value> {
    let log = std::fs::read_to_string(common.join(LOG)).unwrap_or_default();
    let names = |l: &Value| -> Vec<String> {
        if keeps(l) {
            let key = l["feature"].as_str().unwrap_or_default();
            let ts = l["tasks"].as_array().into_iter().flatten();
            return ts
                .filter_map(Value::as_str)
                .map(|t| name_now(clone, key, t))
                .collect();
        }
        let detail = l["detail"].as_str().unwrap_or_default();
        let (key, ts) = detail.split_once(' ').unwrap_or_default();
        ts.split(',').map(|t| name_now(clone, key, t)).collect()
    };
    let ours: Vec<String> = tasks.iter().map(|t| name_now(clone, feature, t)).collect();
    log.lines()
        .rev()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|l| keeps(l) || l["event"] == "done")
        .find(|l| names(l).iter().any(|n| ours.contains(n)))
}

// The kept work of `tasks` ([`back_of`]) applied onto `tree`, held for `holder`, uncommitted, then each change of a repair's `keep=pick:...`
// it does not hold: what was said, or the refusal with the tree clean at its start. None where no work was kept, or `keep`
// is another form: the handout then applies what it would have.
pub fn applied(
    p: &Pool,
    tree: &Path,
    (tasks, feature): (&[String], &str),
    holder: &str,
    keep: Option<&str>,
    env: &Env,
) -> Option<Result<String, String>> {
    let picks = match keep {
        None => "",
        Some(k) => k.strip_prefix(keep::PICK)?.strip_prefix(':')?,
    };
    let line = back_of(p, tasks, feature)?;
    let (commit, name) = (line["commit"].as_str()?, line["ref"].as_str()?);
    let shas = |key: &str| -> Vec<String> {
        let all = line[key].as_array().into_iter().flatten();
        all.filter_map(Value::as_str).map(str::to_owned).collect()
    };
    let (on, mut later) = (shas("on"), shas("rest"));
    let whose = if line["event"] == WAIT_BACK {
        "the builder whose task waited"
    } else {
        "the light builder turned back"
    };
    let said = format!(
        "builder-tree: it starts with the work of {whose} ({name}, {}), applied uncommitted",
        commit.get(..10).unwrap_or(commit)
    );
    let left = match apply_one(tree, commit, false, env) {
        None => Vec::new(),
        Some(why) => match keep::conflict_kept(tree, commit, env) {
            Ok(left) => left,
            Err(how) => {
                git(tree, &["reset", "-q", "--hard"]);
                git(tree, &["clean", "-fdq"]);
                return Some(Err(format!("builder-tree: refused - no tree handed out: the work of {whose} at {name} could not be applied in {} - {}{how}\n", tree.display(), why.trim_end())));
            }
        },
    };
    for sha in &on {
        builds_on(p, tree, holder, sha, env);
    }
    let new: Vec<String> = picks
        .split(',')
        .map(str::to_owned)
        .filter(|s| !s.is_empty() && !on.contains(s))
        .collect();
    if left.is_empty() && later.is_empty() {
        let more = keep::picked(p, tree, holder, &new.join(","), true, env);
        return Some(more.map(|m| format!("{said}\n{m}")));
    }
    for sha in &new {
        builds_on(p, tree, holder, sha, env);
    }
    later.extend(new);
    let rest = if later.is_empty() {
        String::new()
    } else {
        rest::write(tree, &later)
    };
    if left.is_empty() {
        return Some(Ok(format!("{said}\n{rest}")));
    }
    Some(Ok(format!("{said}, IN CONFLICT - left unmerged for the builder: {} (resolve each, `git add` it)\n{rest}", left.join(" "))))
}
