// A FINDING ALREADY CARRIED AS A TASK (468 T117; lane-125, 2026-12-03): the fix-up check of lane-125 carried f180 - T106's
// after-figure, measurable only once T106 runs on main - as 468 T114, and the correctness tier's repair r178, whose tree held
// no T114 (the carry's lines sat uncommitted in the coordinator's tree), filed 468 T116 for the same finding; T114 was withdrawn
// by hand as its duplicate. So a finding of a batch is carried ONCE: [`line`] names the task that already carries it - the
// findings log's `deferred` line for it (`tier_review::defer`, every tree's at once, in the git common directory), else an
// open task line of the tree or of `staging` naming both the batch and the finding as words - and both filings ask it: the fix-up
// check's carry (the lane crate's `review::carry`) names that line and defers to it in place of filing, and `make task-add`
// refuses a title whose batch and finding it names ([`refusal`]), naming the line, escape `DUPLICATE_OK="<reason>"`.
//
// WHY both words and not the finding's id alone: a finding id is `f<n>` (`tier_review`'s `filed`), and a title may say `f64` of a
// float; the batch's `lane-<n>` beside it, and the findings log holding that finding of that batch, keep such a word out.

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_base::escape::enough;
use l7r_gate_reviews::reviews::tier_review;
use l7r_records::features::lookup;

use crate::tick::text::re;
use crate::tick::Env;
use crate::{reply, Reply};

static BATCH: LazyLock<Regex> = LazyLock::new(|| re(r"\blane-[0-9]+\b"));
static FINDING: LazyLock<Regex> = LazyLock::new(|| re(r"\bf[0-9]+\b"));
static TASK: LazyLock<Regex> = LazyLock::new(|| re(r"^\s*- \[[ xX]\] (T[0-9]+[a-z]?)\b"));

// Whether `text` holds `word` bounded by no letter, digit or underscore on either side.
fn has_word(text: &str, word: &str) -> bool {
    let bounded = |c: Option<char>| !c.is_some_and(|c| c.is_alphanumeric() || c == '_');
    text.match_indices(word).any(|(at, _)| {
        bounded(text[..at].chars().next_back()) && bounded(text[at + word.len()..].chars().next())
    })
}

// The task that carries `batch`'s finding `finding` (the module's doc), as `<feature> T<n>`: its `deferred` line in the findings
// log of the git common directory `common`, else an open task line under `root`'s `specs/*/tasks.md` or `staging`'s naming both.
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
    // the open tasks and their rolled-over parts (477 T330)
    // ...in either layout (498 T04)
    let specs = [
        lookup::pathspecs("tasks.md"),
        lookup::pathspecs("tasks/*.md"),
    ]
    .concat();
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
        let l = l.strip_prefix("staging:").unwrap_or(l);
        let mut parts = l.splitn(3, ':');
        let (path, _, text) = (parts.next()?, parts.next()?, parts.next()?);
        let id = TASK
            .captures(text)
            .ok()
            .flatten()?
            .get(1)?
            .as_str()
            .to_owned();
        let open = has_word(text, batch) && !text.contains("Withdrawn");
        let dir = lookup::read(path)?.unit.name();
        let number = dir.split('-').next()?;
        open.then(|| format!("{number} {id}"))
    })
}

// The batch and the finding a title names (its first `lane-<n>` and its first `f<n>`), where `common`'s findings log holds that
// finding of that batch.
fn named(common: &Path, title: &str) -> Option<(String, String)> {
    let first = |r: &Regex| Some(r.find(title).ok().flatten()?.as_str().to_owned());
    let (batch, finding) = (first(&BATCH)?, first(&FINDING)?);
    let known = tier_review::read(common).iter().any(|l| {
        l["event"] == "finding" && l["batch"] == batch.as_str() && l["id"] == finding.as_str()
    });
    known.then_some((batch, finding))
}

// `make task-add`'s refusal, nothing written, of a `title` naming a finding [`line`] finds already carried; `DUPLICATE_OK=
// "<reason>"` files it anyway, recorded (`make guard-log GUARD=task-add`).
pub(super) fn refusal(root: &Path, title: &str, env: Env) -> Option<Reply> {
    let common = l7r_base::layout::common_dir(root)?;
    let (batch, finding) = named(&common, title)?;
    let task = line(Some(&common), root, &batch, &finding)?;
    let escape = env("DUPLICATE_OK")
        .map(|w| w.trim().to_owned())
        .unwrap_or_default();
    if enough(&escape) {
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
