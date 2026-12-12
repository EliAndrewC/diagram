//! A `MAIN` REPAIR'S PLAN STEPS, NAMED IN THE FEATURE ITS REDS TRACE TO (477 T396; r461, 2026-12-12). A lane repair held under
//! `main` - a red alone batch of develop's own commits (465 T03), a taskless ejection (468 T54) - has no feature of its own, and its
//! brief's STOP POINT named `make plan-delta F=main`, which the plan steps refuse ("no single specs/main* directory with a plan.md";
//! `make decide` likewise): r461's builder found T389's commit, wrote fix.md's ticked-task repair section (`### T389 repair r461
//! (...)`, 477 T342) and its Approach block into 477's open plan by hand, and asked `make decide F=477 T=T389` and `make plan-delta
//! F=477`. The brief now names that form: the commits the repair reads - its ejected changes, else the alone batch's `review_only`
//! (the lane's `snapshot/alone.rs`, step 1: develop's own commits the review read) - traced by their subjects' `<feature> T<n>:`
//! (the hand-in's own form), one touching a red unit's crate first and the latest of those; where none traces, how to find it. The
//! hand-in stays the entry's (`T=r<n> F=main`): only the plan steps move.

use std::path::Path;

use l7r_shared::builder_queue::repairs::Repair;
use serde_json::Value;

/// The plan steps' words for the `main` repair `r` at review-tier `builder`: its plan section, `make decide` and plan review, in
/// the feature the commit its reds trace to is a task of (the module's doc), or how to find that feature where none traces.
pub(super) fn plan_steps(r: &Repair, clone: &Path, common: &Path) -> String {
    let id = &r.id;
    let Some((key, task)) = traced(r, clone, common) else {
        return format!("the plan section in the open plan of the feature whose task's commit the reds trace to (`git log -1 --format=%s -- <path>` names it): `### T<n> repair {id} (<why>)` and its `### T<n> Approach (checklist part A)`, `make decide F=<it> T=T<n>`, the plan review (`make plan-delta F=<it>`)");
    };
    let dir = super::feature_dir(clone, &key).map_or_else(
        || key.clone(),
        |d| {
            d.file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned()
        },
    );
    format!("the plan section `### {task} repair {id} (<why>)` and its `### {task} Approach (checklist part A)` in specs/{dir}'s open plan, `make decide F={key} T={task}`, the plan review (`make plan-delta F={key}`)")
}

/// The feature key and task the repair `r`'s commits trace to (the module's doc); none where no subject names one.
fn traced(r: &Repair, clone: &Path, common: &Path) -> Option<(String, String)> {
    let commits = if r.changes.is_empty() {
        reviewed(common, &r.batch)
    } else {
        r.changes.clone()
    };
    let crates = r.crates();
    let mut named = Vec::new();
    for c in &commits {
        let (_, subject) = crate::git(clone, &["log", "-1", "--format=%s", c]);
        if let Some(kt) = of_subject(&String::from_utf8_lossy(&subject)) {
            let (_, files) = crate::git(
                clone,
                &["diff-tree", "--no-commit-id", "--name-only", "-r", c],
            );
            let files = String::from_utf8_lossy(&files).into_owned();
            let red = files
                .lines()
                .any(|f| crates.iter().any(|k| f.starts_with(&format!("{k}/"))));
            named.push((red, kt));
        }
    }
    let last_red = named.iter().rposition(|(red, _)| *red);
    let at = last_red.or_else(|| named.len().checked_sub(1))?;
    named.into_iter().nth(at).map(|(_, kt)| kt)
}

/// The `review_only` commits of the batch `batch`'s line in the lane's log; none where it has none.
fn reviewed(common: &Path, batch: &str) -> Vec<String> {
    let dir = common.join(l7r_shared::lane_wake::DIR);
    l7r_shared::lane_log::lines_of(&dir.join(l7r_shared::lane_wake::FILE))
        .iter()
        .filter(|l| l["event"] == "batch" && l["batch"] == batch)
        .flat_map(|l| l["review_only"].as_array().cloned().unwrap_or_default())
        .filter_map(|v: Value| v.as_str().map(str::to_owned))
        .collect()
}

/// The feature key and first task a hand-in's subject names, `477 T389: ...` or `477 T389,T390: ...`; none for any other form.
fn of_subject(subject: &str) -> Option<(String, String)> {
    let (key, rest) = subject.trim().split_once(' ')?;
    let task: String = rest
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric())
        .collect();
    let digits = task.strip_prefix('T')?;
    let next = rest[task.len()..].chars().next();
    let is_key = !key.is_empty() && key.bytes().all(|b| b.is_ascii_digit());
    let is_task = digits.starts_with(|c: char| c.is_ascii_digit());
    (is_key && is_task && matches!(next, Some(':' | ','))).then(|| (key.to_owned(), task))
}

#[cfg(test)]
mod tests {
    use super::of_subject;

    #[test]
    fn a_subject_names_its_feature_and_first_task() {
        let kt = |k: &str, t: &str| Some((k.to_owned(), t.to_owned()));
        assert_eq!(of_subject("477 T389: the ask frozen"), kt("477", "T389"));
        assert_eq!(of_subject("468 T07a,T08: two"), kt("468", "T07a"));
        for none in [
            "477: the GM on the status line",
            "477 the words",
            "main r461: a repair",
            "477 Tx: no number",
            "477 T389 no colon",
            "x4 T1: no key",
            "",
        ] {
            assert_eq!(of_subject(none), None, "{none}");
        }
    }
}
