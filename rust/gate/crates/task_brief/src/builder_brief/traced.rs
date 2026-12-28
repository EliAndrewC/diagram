// A `main` repair's plan steps, named in the feature its reds trace to. A lane repair held under `main`, for a red batch of develop's
// own commits or an ejection of no task, has no feature of its own, and the plan steps refuse `F=main`, because no `specs/main*`
// directory holds a plan. So the brief names the feature and task that the commits the repair reads belong to.
//
// Those commits are its ejected changes, else the `review_only` ones of its batch: develop's own commits that the batch's review read.
// They are traced by a subject that opens `<feature> T<n>:`, the hand-in's own form, taking the latest that touches a red unit's crate,
// else the latest of all. Where none traces, the brief says how to find the feature. The hand-in stays the entry's (`T=r<n> F=main`);
// only the plan steps move.

use std::path::Path;

use l7r_queue::builder_queue::repairs::Repair;
use l7r_text::names::STANDALONE;
use l7r_text::py_text::is_standalone;
use serde_json::Value;

// The plan steps' words for the `main` repair `r` at review-tier `builder`: its plan section, `make decide` and plan review, in the
// feature the commit its reds trace to is a task of, or how to find that feature where none traces.
pub(super) fn plan_steps(r: &Repair, clone: &Path, common: &Path) -> String {
    let id = &r.id;
    let Some((key, task)) = traced(r, clone, common) else {
        return format!("the plan section in the open plan of the feature whose task's commit the reds trace to (`git log -1 --format=%s -- <path>` names it): `### T<n> repair {id} (<why>)` and its `### T<n> Approach (checklist part A)`, `make decide F=<it> T=T<n>`, the plan review it dispatches (it gives `make plan-delta`'s answer too)");
    };
    let dir = super::feature_dir(clone, &key).map_or_else(
        || format!("feature {key}"),
        |d| l7r_records::features::lookup::place_of(&d).1,
    );
    format!("the plan section `### {task} repair {id} (<why>)` and its `### {task} Approach (checklist part A)` in {dir}'s open plan, `make decide F={key} T={task}`, the plan review it dispatches (it gives `make plan-delta`'s answer too)")
}

// The feature key and task the repair `r`'s commits trace to, by the rule in this file's opening; none where no subject names one.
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

// The `review_only` commits of the batch `batch`'s line in the lane's log; none where it has none.
fn reviewed(common: &Path, batch: &str) -> Vec<String> {
    let dir = common.join(l7r_text::names::LANE_DIR);
    l7r_lane::lane_log::lines_of(&dir.join(l7r_text::names::LANE_LOG))
        .iter()
        .filter(|l| l["event"] == "batch" && l["batch"] == batch)
        .flat_map(|l| l["review_only"].as_array().cloned().unwrap_or_default())
        .filter_map(|v: Value| v.as_str().map(str::to_owned))
        .collect()
}

// The feature key and first task a hand-in's subject names, `477 T389: ...` or `477 T389,T390: ...`; none for any other form.
fn of_subject(subject: &str) -> Option<(String, String)> {
    let subject = subject.trim();
    let (key, rest) = match subject.split_once(' ')? {
        // a standalone task's id names it alone
        (id, _) if is_standalone(id.trim_end_matches([':', ','])) => (STANDALONE, subject),
        keyed => keyed,
    };
    let task: String = rest
        .chars()
        .take_while(char::is_ascii_alphanumeric)
        .collect();
    let digits = task.strip_prefix(['T', 'S'])?;
    let next = rest[task.len()..].chars().next();
    let is_key = l7r_text::names::is_key(key);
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
        assert_eq!(of_subject("S12: alone"), kt("standalone", "S12"));
        assert_eq!(of_subject("standalone S12: keyed"), kt("standalone", "S12"));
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
