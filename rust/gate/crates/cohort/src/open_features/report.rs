// The report: the features by state, grouped by stage or by tag, with the work budget's standing record under the row of the
// feature that builds the engine's stages (`444-`).

use std::path::Path;

use karo_project::listed::LANDING;
use karo_records::features::moved::{parse, MAP};
use karo_records::features::{features, vocabulary, Feature, STAGES, STATES};

// One feature's line: name, title, its ticks while open, its tags and `extra`.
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

// What an open row says beside its tags: an in-progress feature's, what its close check owes where its only open box is the GM review; a
// filed one's, that it was not begun.
fn open_why(f: &Feature) -> &str {
    if f.state == "in progress" {
        &f.why
    } else if f.state == "filed" {
        "not begun"
    } else {
        ""
    }
}

// The features of `fs` with no task open that are not closed, each a line with what it owes: a fault, since no task of the feature is left to
// say it. The state rule gives a why to an in-progress feature only where all else is done; a filed one has never had a task, unless the
// task map under `root` says that its tasks were moved away.
// PROCESS: FEATURE_CLOSES_WITH_REPORT.unclosed_said
fn faults(root: &Path, fs: &[Feature]) -> Vec<String> {
    let map = std::fs::read_to_string(root.join(MAP)).unwrap_or_default();
    let moves = parse(&map).unwrap_or_default();
    let emptied = |f: &Feature| {
        let number = f.name.split('-').next().unwrap_or_default();
        moves.iter().any(|m| m.from.0 == number)
    };
    let mut out: Vec<String> = fs
        .iter()
        .filter_map(|f| match f.state.as_str() {
            "in progress" if !f.why.is_empty() => Some(format!("  {}  {}", f.name, f.why)),
            "filed" if emptied(f) => Some(format!(
                "  {}  its tasks were moved away and none was done - close it by its status line, or file its next task",
                f.name
            )),
            _ => None,
        })
        .collect();
    if !out.is_empty() {
        out.insert(
            0,
            format!("FAULT - NO TASK OPEN AND NOT CLOSED ({})", out.len()),
        );
        out.push(String::new());
    }
    out
}

fn by_stage(group: &[&Feature], out: &mut Vec<String>) {
    for stage in STAGES.iter().copied().chain([""]) {
        let staged: Vec<&&Feature> = group.iter().filter(|f| f.owed == stage).collect();
        if staged.is_empty() {
            continue;
        }
        let named = if stage.is_empty() {
            "NO STAGE (make open-features CHECK=1 says how to set it)"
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
            "NOTHING NAMED (make open-features CHECK=1 says how to set it)"
        } else {
            tag
        };
        out.push(format!("  affects {named} ({})", tagged.len()));
        out.extend(tagged.iter().map(|f| format!("  {}", line(f, open_why(f)))));
    }
}

// The features by state, grouped by stage or by tag; `only` keeps the features carrying any of those tags.
//
// # Errors
// A feature's file, the vocabulary or a work-budget record that cannot be read.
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
    out.extend(faults(root, &fs));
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

// Puts the work budget's standing, which the project's listed program says, in place under the row of the feature that builds the engine's stages.
fn budget_under_444(out: &mut Vec<String>, root: &Path) -> Result<(), String> {
    let Some(at) = out.iter().position(|l| {
        l.trim_start_matches(karo_text::py_text::is_space)
            .starts_with("444-")
    }) else {
        return Ok(());
    };
    let view = karo_os::listed::told(root, (LANDING, "work-budget-view"), "")?.unwrap_or_default();
    let view: Vec<String> = view.lines().map(|l| format!("      {l}")).collect();
    out.splice(at + 1..=at, view);
    Ok(())
}
