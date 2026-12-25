// A light task turned back to the Rust builders with its work. A light tree compiles nothing, so its hand-in takes documents,
// comments and deletions said to be safe alone (the land crate's `hand_in/light.rs`). One that holds more is turned back here ([`turned_back`]): the tree's work whole
// - edits, new files, commits since its start - is kept as one commit at `refs/l7r/keep/<feature>-<tasks>-light`, a [`BACK`] line of the
// pool's log names the tasks, that commit and the done commits its handout had applied, and the tree is freed. The commit is no done
// ref: the queue reads a done commit as built and would never offer the task again. From that line on the tasks are a Rust builder's
// whatever their tags say (`light::Lights`).
//
// The Rust builder starts with that work ([`applied`]): the tasks' next handout applies the commit onto its start uncommitted. The done
// commits a handout applies are left out, since the commit holds them already; each is logged `builds-on` again, so the hand-in
// supersedes their refs. A conflict is left unmerged for the builder. A task handed in after that log line starts as any other.
//
// A TASK THAT WAITS ON ANOTHER ([`waiting`], `make builder-done WAITS=`): its builder's work is kept the same way, at
// `refs/l7r/keep/<feature>-<tasks>-waits`, by a [`WAIT_BACK`] line, and its next handout starts with it. That line is not the light
// trees': a light task that waits is still a light builder's.

use std::path::Path;

use serde_json::{json, Value};

use l7r_gate_core::Reply;
use l7r_queue::builder_queue::light::BACK;
use l7r_text::builder_pool::Tree;

use super::{git, keep, log_line, pin, release, some, Env, Pool, LOG};
use crate::dones::{apply_one, builds_on, built_on, rest};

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

// `held`'s tree freed because its task waits on another, its work measured from commit `since`: what was kept, "" where the tree holds
// no change, then the release's reply; or why the work could not be kept - the tree then as it stood and still held.
pub fn waiting(p: &Pool, held: &Tree, since: &str, env: &Env) -> Result<(String, Reply), String> {
    let tree = &held.tree;
    let clean = git(tree, &["status", "--porcelain"]).1.is_empty()
        && git(tree, &["diff", "--quiet", since, "HEAD"]).0 == Some(0);
    let mut said = String::new();
    if !clean {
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
fn kept(
    p: &Pool,
    held: &Tree,
    since: &str,
    (event, label, message): (&str, &str, &str),
    env: &Env,
) -> Result<(String, String), String> {
    let (tree, holder) = (&held.tree, held.holder());
    let (name, commit) = pin::keep_work(tree, &format!("{holder}-{label}"), since, message)?;
    let on = built_on(p, tree, &holder);
    // a repair spanning features names another's task `<feature>:<task>`: a line for each feature, as the reader asks
    let mut features: Vec<(String, Vec<String>)> = Vec::new();
    for t in &held.tasks {
        let (key, task) = l7r_text::names::own(&held.feature, t);
        match features.iter_mut().find(|(k, _)| k == key) {
            Some((_, ts)) => ts.push(task.to_owned()),
            None => features.push((key.to_owned(), vec![task.to_owned()])),
        }
    }
    for (feature, tasks) in features {
        log_line(
            p,
            &json!({"utc": env.now, "event": event, "tree": tree, "detail": holder, "feature": feature, "tasks": tasks, "commit": commit, "ref": name, "on": on}),
        );
    }
    Ok((name, commit))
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
    let log = std::fs::read_to_string(p.common.join(LOG)).unwrap_or_default();
    let names = |l: &Value| -> Vec<String> {
        if keeps(l) {
            let key = l["feature"].as_str().unwrap_or_default();
            let ts = l["tasks"].as_array().into_iter().flatten();
            return ts
                .filter_map(Value::as_str)
                .map(|t| format!("{key}:{t}"))
                .collect();
        }
        let detail = l["detail"].as_str().unwrap_or_default();
        let (key, ts) = detail.split_once(' ').unwrap_or_default();
        ts.split(',').map(|t| whole(key, t)).collect()
    };
    log.lines()
        .rev()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|l| keeps(l) || l["event"] == "done")
        .find(|l| {
            let named = names(l);
            tasks.iter().any(|t| named.contains(&whole(feature, t)))
        })
        .filter(|l| keeps(l) && l["commit"].is_string())
}

// A task's name with its feature, `<feature>:<task>`.
fn whole(feature: &str, task: &str) -> String {
    if task.contains(':') {
        task.to_owned()
    } else {
        format!("{feature}:{task}")
    }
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
    let on: Vec<&str> = line["on"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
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
        .filter(|s| !s.is_empty() && !on.contains(s))
        .map(str::to_owned)
        .collect();
    if left.is_empty() {
        let more = keep::picked(p, tree, holder, &new.join(","), true, env);
        return Some(more.map(|m| format!("{said}\n{m}")));
    }
    for sha in &new {
        builds_on(p, tree, holder, sha, env);
    }
    let rest = if new.is_empty() {
        String::new()
    } else {
        rest::write(tree, &new)
    };
    Some(Ok(format!("{said}, IN CONFLICT - left unmerged for the builder: {} (resolve each, `git add` it)\n{rest}", left.join(" "))))
}

#[cfg(test)]
mod tests {
    // Catches a task already named with its feature prefixed a second time.
    #[test]
    fn a_task_named_with_its_feature_is_kept_whole() {
        assert_eq!(super::whole("9001", "T01"), "9001:T01");
        assert_eq!(super::whole("9001", "9002:T01"), "9002:T01");
    }
}
