// A held feature's tasks refused at `make task-start`. A hold written only in a status line is a thing to remember, so it is asked for
// here, at the one place a task becomes active.
//
// A feature is held by a hold of the whole of it (`make pool-hold TASKS="384" ON="F417"`), read where the pool keeps it: a spec's words
// hold nothing, so holding a feature or letting it go changes no file git tracks. A held feature's engine task has no escape; any other starts with `HOLD_OK="<reason>"`. A task is not an
// engine task only when that is sure: it names a path outside the engine and no engine path or module, and is not `research: physical`.
// Anything else, a task not found or one that names nothing, counts as engine.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_lane::pool_hold;
use l7r_queue::builder_queue::hold_on;
use l7r_records::features::lookup;
use l7r_records::features::splitlines;
use l7r_text::py_text::{strip, SPACE_CLASS};

use crate::re;
use crate::tick::text::lstrip;
use crate::tick::Raise;

// `rust/` is there for the rebuilt phases' crates.
static ENGINE: LazyLock<Regex> = LazyLock::new(|| re(r"(?<![\w/.-])(?:map-data|pool|rust)/"));
static OUTSIDE: LazyLock<Regex> = LazyLock::new(|| {
    re(r"(?<![\w/.-])(?:scripts|tests|research|docs|specs|dev|\.claude)/|\bMakefile\b")
});
static WORD: LazyLock<Regex> = LazyLock::new(|| re(r"[A-Za-z_][A-Za-z0-9_]*"));
static PHYSICAL: LazyLock<Regex> =
    LazyLock::new(|| re(&format!(r"research:[{SPACE_CLASS}]*physical")));

fn found(pattern: &Regex, text: &str) -> bool {
    pattern.is_match(text).unwrap_or(false)
}

// Every path under `dir` as `rglob("*")` walks it: symlinked directories not entered.
fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let path = e.path();
        let real_dir = e.file_type().is_ok_and(|t| t.is_dir());
        out.push(path.clone());
        if real_dir {
            walk(&path, out);
        }
    }
}

// Every engine module's name, longer than three characters: the stems of `map-data/**/*.py` and `pool/**/*.py` (a `.gen` suffix dropped),
// packages included and `__init__` not; and the stems of `rust/**/*.rs`, `lib`, `mod` and `main` not. They are read under the gate's own
// tree.
fn engine_modules(tree: &Path) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let stem = |p: &Path| {
        p.file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default()
    };
    let ends = |p: &Path, ext: &str| {
        p.file_name().is_some_and(|n| {
            let n = n.to_string_lossy();
            n.ends_with(ext) && n.len() > ext.len()
        })
    };
    for top in [l7r_text::map_data::DIR, "pool"] {
        let mut all = Vec::new();
        walk(&tree.join(top), &mut all);
        for p in all.iter().filter(|p| ends(p, ".py")) {
            let s = stem(p);
            if s != "__init__" {
                names.insert(s.strip_suffix(".gen").unwrap_or(&s).to_owned());
            }
        }
        if top == l7r_text::map_data::DIR {
            names.extend(
                all.iter()
                    .filter(|p| p.is_dir() && p.join("__init__.py").is_file())
                    .map(|p| {
                        p.file_name()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .into_owned()
                    }),
            );
        }
    }
    let mut rust = Vec::new();
    walk(&tree.join("rust"), &mut rust);
    names.extend(
        rust.iter()
            .filter(|p| ends(p, ".rs"))
            .map(|p| stem(p))
            .filter(|s| !matches!(s.as_str(), "lib" | "mod" | "main")),
    );
    names.retain(|n| n.chars().count() > 3);
    names
}

// What holds the whole feature at `d`: each condition of its hold not yet met, or the command that lifts one with none; None where no
// hold of it stands.
fn holder(d: &Path) -> Option<String> {
    let root = lookup::place_of(d).0;
    let common = l7r_text::layout::common_dir(&root)?;
    let key = l7r_text::names::key_of(&d.file_name()?.to_string_lossy());
    let hold = pool_hold::read(&common)
        .into_iter()
        .find(|h| h.name == key)?;
    if hold.on.is_empty() {
        return Some(format!("make pool-hold CLEAR=1 TASKS={key} lifts it"));
    }
    let on = hold.on.iter();
    let unmet: Vec<String> = on
        .filter_map(|w| hold_on::unmet(&root, &common, w))
        .collect();
    (!unmet.is_empty()).then(|| format!("{} is done", unmet.join(", ")))
}

// The task's line in `tasks.md` and the indented lines under it ('' when the task is not there).
fn task_lines(d: &Path, task: &str) -> Raise<String> {
    // the whole open tasks, a rolled-over part's too
    let text = l7r_records::features::tasks::open_text(d)?;
    let head = re(&format!(
        r"^[{SPACE_CLASS}]*- \[[ xX]\] {}\b",
        fancy_regex::escape(task)
    ));
    let mut out: Vec<&str> = Vec::new();
    for line in splitlines(&text) {
        if found(&head, line) {
            out = vec![line];
        } else if !out.is_empty()
            && (line.starts_with(' ') || line.starts_with('\t'))
            && !lstrip(line).starts_with("- [")
        {
            out.push(line);
        } else if !out.is_empty() {
            break;
        }
    }
    Ok(out.join("\n"))
}

fn is_engine_task(tree: &Path, d: &Path, task: &str, section: Option<&str>) -> Raise<bool> {
    let lines = task_lines(d, task)?;
    if lines.is_empty() {
        return Ok(true); // unsure counts as engine
    }
    let text = format!("{lines}\n{}", section.unwrap_or_default());
    let names = engine_modules(tree);
    if found(&ENGINE, &text)
        || found(&PHYSICAL, &lines)
        || WORD
            .find_iter(&text)
            .map_while(Result::ok)
            .any(|w| names.contains(w.as_str()))
    {
        return Ok(true);
    }
    Ok(!found(&OUTSIDE, &text)) // sure only when it names somewhere outside the engine
}

// '' when the task may start, else why not and what to do; `tree` is where the engine's modules are read.
pub fn refusal(
    tree: &Path,
    d: &Path,
    task: &str,
    section: Option<&str>,
    hold_ok: &str,
) -> Raise<String> {
    let Some(by) = holder(d) else {
        return Ok(String::new());
    };
    let name = d.file_name().unwrap_or_default().to_string_lossy();
    if is_engine_task(tree, d, task, section)? {
        return Ok(format!("task-start: REFUSED - {name} is ON HOLD until {by}, and {task} changes the engine (its task or plan section names an engine path or module, or names nothing outside the engine, or it is research: physical). An engine task of a held feature has no escape (feature 417 FR-010)."));
    }
    if strip(hold_ok).is_empty() {
        let number = name.split('-').next().unwrap_or_default();
        return Ok(format!("task-start: REFUSED - {name} is ON HOLD until {by}. {task} does not change the engine, so it may start with a reason: make task-start F={number} T={task} HOLD_OK=\"<why it cannot wait>\""));
    }
    Ok(String::new())
}

#[cfg(test)]
mod tests;
