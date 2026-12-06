//! The report: the features by state, grouped by stage or by tag, and feature 444's row followed by the work budget's standing record
//! (feature 443 FR-007, plan D8). Ported from `speckit-todo.py`'s `report` and `budget_under_444` (feature 449 T118); its rows of an
//! open feature as a session clone held it (feature 375 amendment 1) removed by 476 T75, no session clone standing since 463 step 13.

use std::path::Path;

use l7r_shared::speckit::{features, vocabulary, Feature, STAGES, STATES};

/// One feature's line: name, title, its ticks while open, its tags and `extra`.
fn line(f: &Feature, extra: &str) -> String {
    let mut parts = vec![f.name.clone(), f.title.clone()];
    if f.total > 0 && f.state != "closed" {
        parts.push(format!("{}/{}", f.ticked, f.total));
    }
    if f.no_spec {
        parts.push("(no spec.md)".to_owned());
    }
    if !f.affects.is_empty() && f.state != "closed" {
        parts.push(format!("[{}]", f.affects.join(", ")));
    }
    if !extra.is_empty() {
        parts.push(extra.to_owned());
    }
    format!("  {}", parts.join("  "))
}

/// An open row's why: an in-progress feature's alone - what its close check owes, where its only open box is the GM review (477 T07);
/// the other open states' rows say none, as before.
fn open_why(f: &Feature) -> &str {
    if f.state == "in progress" {
        &f.why
    } else {
        ""
    }
}

fn by_stage(group: &[&Feature], out: &mut Vec<String>) {
    for stage in STAGES.iter().copied().chain([""]) {
        let staged: Vec<&&Feature> = group.iter().filter(|f| f.owed == stage).collect();
        if staged.is_empty() {
            continue;
        }
        let named = if stage.is_empty() {
            "NO STAGE (make speckit-todo CHECK=1 says how to set it)"
        } else {
            stage
        };
        out.push(format!("  owed at {named} ({})", staged.len()));
        out.extend(staged.iter().map(|f| format!("  {}", line(f, open_why(f)))));
    }
}

fn by_affects(group: &[&Feature], tags: &[String], out: &mut Vec<String>) {
    for tag in tags.iter().map(String::as_str).chain([""]) {
        let tagged: Vec<&&Feature> = group
            .iter()
            .filter(|f| {
                if tag.is_empty() {
                    f.affects.is_empty()
                } else {
                    f.affects.iter().any(|a| a == tag)
                }
            })
            .collect();
        if tagged.is_empty() {
            continue;
        }
        let named = if tag.is_empty() {
            "NOTHING NAMED (make speckit-todo CHECK=1 says how to set it)"
        } else {
            tag
        };
        out.push(format!("  affects {named} ({})", tagged.len()));
        out.extend(tagged.iter().map(|f| format!("  {}", line(f, open_why(f)))));
    }
}

/// The features by state, grouped by stage or by tag; `only` keeps the features carrying any of those tags.
///
/// # Errors
/// A file the Python raised on.
pub fn report(
    root: &Path,
    show_closed: bool,
    group_by_tag: bool,
    only: &[String],
) -> Result<String, String> {
    let fs: Vec<Feature> = features(&root.join("specs"))?
        .into_iter()
        .filter(|f| only.is_empty() || f.affects.iter().any(|a| only.contains(a)))
        .collect();
    let tags: Vec<String> = vocabulary(root)?
        .stage
        .into_iter()
        .map(|(t, _)| t)
        .collect();
    let mut out: Vec<String> = if only.is_empty() {
        Vec::new()
    } else {
        vec![format!("affects {}", only.join(", ")), String::new()]
    };
    for state in STATES {
        let group: Vec<&Feature> = fs.iter().filter(|f| f.state == state).collect();
        out.push(format!("{} ({})", state.to_uppercase(), group.len()));
        if group_by_tag {
            by_affects(&group, &tags, &mut out);
        } else {
            by_stage(&group, &mut out);
        }
        out.push(String::new());
    }
    let closed: Vec<&Feature> = fs.iter().filter(|f| f.state == "closed").collect();
    if show_closed {
        out.push(format!("CLOSED ({})", closed.len()));
        out.extend(closed.iter().map(|f| line(f, &f.why)));
        out.push(String::new());
    }
    budget_under_444(&mut out, root)?;
    let n = |s: &str| fs.iter().filter(|f| f.state == s).count();
    let scope = if only.is_empty() {
        String::new()
    } else {
        format!(" (affects {})", only.join(", "))
    };
    out.push(format!(
        "open: {} filed, {} planned, {} in progress; closed: {}{scope}",
        n("filed"),
        n("planned"),
        n("in progress"),
        closed.len()
    ));
    Ok(out.join("\n") + "\n")
}

/// Feature 444's row followed, in place, by the work budget's standing record (feature 443 FR-007, plan D8).
fn budget_under_444(out: &mut Vec<String>, root: &Path) -> Result<(), String> {
    let Some(at) = out.iter().position(|l| {
        l.trim_start_matches(l7r_shared::py_text::is_space)
            .starts_with("444-")
    }) else {
        return Ok(());
    };
    let view: Vec<String> = super::work_budget_view::lines(root)?
        .into_iter()
        .map(|l| format!("      {l}"))
        .collect();
    out.splice(at + 1..=at, view);
    Ok(())
}
