// A FINDING IS CARRIED ONCE. A finding of a batch's review can be filed from two sides, by the fix-up check's carry and by a builder
// of a repair, and neither sees the other's box while it stands uncommitted in another tree. So both ask [`line`] for the task that
// carries it already: the findings log's `deferred` line, which every tree of the clone shares, else a task that is not
// withdrawn, in the tree or on `staging`, whose title - its own file's, or its line's - names both the batch and the finding. The carry then names that task in place of filing,
// and `make task-add` refuses ([`refusal`]), the escape `DUPLICATE_OK="<reason>"`.
//
// Both words are asked and not the finding's id alone, because an id is `f<n>` and a title may say `f64` of a float. The batch's
// `lane-<n>` beside it, and the log holding that finding of that batch, keep such a word out.

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_base::escape::enough;
use karo_gate_reviews::reviews::tier_review;
use karo_records::features::lookup;
use karo_text::names::STANDALONE;
use karo_text::py_text::is_standalone;

use crate::re;
use crate::tick::Env;
use crate::{reply, Reply};

// The standalone tasks' files, open or closed.
const STANDALONE_FILES: &str = ":(glob)specs/*/standalone-tasks/*.md";

static BATCH: LazyLock<Regex> = LazyLock::new(|| re(r"\blane-[0-9]+\b"));
static FINDING: LazyLock<Regex> = LazyLock::new(|| re(r"\bf[0-9]+\b"));
static TASK: LazyLock<Regex> = LazyLock::new(|| re(r"^\s*- \[[xX]\] ([ST][0-9]+[a-z]?)\b"));

// Whether `text` holds `word` bounded by no letter, digit or underscore on either side.
fn has_word(text: &str, word: &str) -> bool {
    let bounded = |c: Option<char>| !c.is_some_and(|c| c.is_alphanumeric() || c == '_');
    text.match_indices(word).any(|(at, _)| {
        bounded(text[..at].chars().next_back()) && bounded(text[at + word.len()..].chars().next())
    })
}

// The task that carries `batch`'s finding `finding`, as `<feature> T<n>`; `common` is the git common directory, which holds the log.
#[must_use]
pub fn line(common: Option<&Path>, root: &Path, batch: &str, finding: &str) -> Option<String> {
    let log = common.map(tier_review::read).unwrap_or_default();
    let deferred = log
        .iter()
        .rev()
        .find(|l| l["event"] == "deferred" && l["batch"] == batch && l["id"] == finding);
    if let Some(task) = deferred.and_then(|l| l["task"].as_str()) {
        return Some(task.to_owned());
    }
    let grep = ["grep", "-n", "-w", "-F", "-e", finding];
    // the tasks ticked as lines, and the tasks' files, open or closed
    let mut specs = [
        lookup::pathspecs("tasks.md"),
        lookup::pathspecs("tasks/*.md"),
        lookup::pathspecs("tasks/closed/*.md"),
    ]
    .concat();
    specs.push(STANDALONE_FILES.to_owned());
    let mut spec = vec!["--"];
    spec.extend(specs.iter().map(String::as_str));
    let here = crate::git(root, &[&grep[..], &["--untracked"], &spec[..]].concat()).1;
    let staged = crate::git(root, &[&grep[..], &["staging"], &spec[..]].concat()).1;
    let out = format!(
        "{}{}",
        String::from_utf8_lossy(&here),
        String::from_utf8_lossy(&staged)
    );
    out.lines().find_map(|l| {
        let (staged, l) = l.strip_prefix("staging:").map_or((false, l), |l| (true, l));
        let mut parts = l.splitn(3, ':');
        let (path, _, text) = (parts.next()?, parts.next()?, parts.next()?);
        if text.starts_with("title: ") {
            let task = task_of_file(path).filter(|_| has_word(text, batch))?;
            return (!withdrawn(root, staged, path)).then_some(task);
        }
        let id = TASK
            .captures(text)
            .ok()
            .flatten()?
            .get(1)?
            .as_str()
            .to_owned();
        let built = has_word(text, batch) && !text.contains("Withdrawn");
        let dir = lookup::read(path)?.unit.name();
        let number = dir.split('-').next()?;
        built.then(|| format!("{number} {id}"))
    })
}

// The task whose own file is `path`, as `<feature> T<n>` or `standalone S<n>`; none for any other file.
fn task_of_file(path: &str) -> Option<String> {
    let file = path.rsplit('/').next()?.strip_suffix(".md")?;
    lookup::task_file(file)
        .map(|(feature, id)| format!("{feature} {id}"))
        .or_else(|| is_standalone(file).then(|| format!("{STANDALONE} {file}")))
}

// Whether the header of the task's file `path`, on `staging` or in the tree, says it was withdrawn.
fn withdrawn(root: &Path, staged: bool, path: &str) -> bool {
    let on: &[&str] = if staged {
        &["staging"]
    } else {
        &["--untracked"]
    };
    let grep = ["grep", "-h", "-F", "-e", "withdrawn: "];
    let held = crate::git(root, &[&grep[..], on, &["--", path]].concat()).1;
    String::from_utf8_lossy(&held)
        .lines()
        .any(|l| l.starts_with("withdrawn: "))
}

// The batch and the finding a title names, its first word of each form, where the findings log holds that finding of that batch.
fn named(common: &Path, title: &str) -> Option<(String, String)> {
    let first = |r: &Regex| Some(r.find(title).ok().flatten()?.as_str().to_owned());
    let (batch, finding) = (first(&BATCH)?, first(&FINDING)?);
    let known = tier_review::read(common).iter().any(|l| {
        l["event"] == "finding" && l["batch"] == batch.as_str() && l["id"] == finding.as_str()
    });
    known.then_some((batch, finding))
}

// `make task-add`'s refusal, nothing written, of a `title` naming a finding that a task already carries.
pub(super) fn refusal(root: &Path, title: &str, env: Env) -> Option<Reply> {
    let common = karo_text::layout::common_dir(root)?;
    let (batch, finding) = named(&common, title)?;
    let task = line(Some(&common), root, &batch, &finding)?;
    let escape = env("DUPLICATE_OK")
        .map(|w| w.trim().to_owned())
        .unwrap_or_default();
    if enough(&escape) {
        // ESCAPE RECORDED HERE: DUPLICATE_OK
        super::record("escaped", &escape, "DUPLICATE_OK");
        return None;
    }
    super::record("blocked", title, "carried-finding");
    Some(reply(
        String::new(),
        format!(
            "task-add: refused, nothing written - {batch}'s finding {finding} is already carried as {task} (468 T117): name that line where you would name yours (`{finding}: carried as {task}` in your Decisions list or report) rather than filing a second; a follow-up it does not cover: DUPLICATE_OK=\"<reason>\"\n"
        ),
        2,
    ))
}

#[cfg(test)]
mod tests;
