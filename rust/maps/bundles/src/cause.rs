// What owes a capped round: the record's owed units on its subject, each with the line of the round's change that shows its cause, and the
// commits on the subject's files since the last round. The round arbiter's bundle asks it as `round-cause`.

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_base::diff::{rows, Row};
use karo_gate_core::record::bundle::{pyre, write};
use karo_gate_core::record::py_lines;
use karo_gate_core::record::repo::{git, Fail};
use karo_gate_round_marks::since_arg;
use karo_maps_record::units::Unit;
use karo_text::py_text::strip;
use karo_text::pyjson::falsy;
use l7r_gate_owed::record::owed::unanswered;
use serde_json::Value;

use crate::{text, texts};

static MODAL_KEY: LazyLock<Regex> = LazyLock::new(|| pyre(r"^([A-Z][A-Za-z]*):"));
static PAGE_IN: LazyLock<Regex> = LazyLock::new(|| pyre(r"research/questions/([^ ]+?\.html)"));

// The record's unanswered units, for a capped round's cause (`record::owed::unanswered`). In the test build a test may give them
// instead ([`GIVEN`]): computing them takes about 35 `git` calls and 0.1 s, and the owed crate's own tests test that list. The build of the binary has no such seam.
fn owed_units(root: &Path) -> Result<Vec<Unit>, Fail> {
    #[cfg(test)]
    if let Some(given) = GIVEN.with(|g| g.borrow().clone()) {
        return given;
    }
    unanswered(root)
}

#[cfg(test)]
thread_local! {
    // The units a test gives [`owed_units`] on its own thread, `None` for the real computation.
    pub(crate) static GIVEN: std::cell::RefCell<Option<Result<Vec<Unit>, Fail>>> = const { std::cell::RefCell::new(None) };
}

// Whether the round's diff shows what owes a unit.
fn owe_evidence(slug: &str, diff: &str) -> String {
    let name = slug
        .split_once('#')
        .map_or_else(|| slug.split_once(':').map_or(slug, |p| p.1), |p| p.1);
    let changed = rows(diff).any(
        |row| matches!(row, Row::Added(_, text) | Row::Removed(_, text) if text.contains(name)),
    );
    if matches!(name, "unfootnoted" | "gloss") || changed {
        return "a changed line in `owes-round.diff` names it".to_owned();
    }
    if !slug.contains('#')
        && rows(diff).any(|row| match row {
            Row::File(path) | Row::Old(Some(path)) | Row::New(Some(path)) => {
                path.contains(&format!("/{name}-"))
            }
            _ => false,
        })
    {
        return format!("`owes-round.diff` changes a file of {name}");
    }
    if name.contains('/') {
        let keys = modal_changed_keys(name, diff);
        if !keys.is_empty() {
            return format!("`owes-round.diff` changes its {} line(s)", keys.join(", "));
        }
    }
    format!("NO changed line in `owes-round.diff` names `{name}` - its cause is not in this round's change; say so in the ruling")
}

// The keyed lines a diff changes in the modal file of `name`, and each research page it touches.
fn modal_changed_keys(name: &str, diff: &str) -> Vec<String> {
    let (mut keys, mut in_modal): (Vec<String>, bool) = (Vec::new(), false);
    for row in rows(diff) {
        let label = match row {
            Row::File(path) | Row::New(Some(path)) => {
                in_modal = path.contains(&format!("modals/{name}.md"));
                let page = PAGE_IN.captures(path).ok().flatten();
                page.map(|c| format!("the page {}", &c[1]))
            }
            Row::Added(_, text) | Row::Removed(_, text) if in_modal => {
                let key = MODAL_KEY.captures(text).ok().flatten();
                Some(key.map_or_else(|| "a continuation".to_owned(), |c| c[1].to_owned()))
            }
            _ => None,
        };
        keys.extend(label.filter(|l| !keys.contains(l)));
    }
    keys
}

// The earliest of each owing note's own last read, since a round may read only some of the notes.
fn key_since(rounds: &[Value], owing: &[Unit], since: f64) -> f64 {
    let mut starts = Vec::new();
    for u in owing {
        let key = u.subject().split_once('#').map_or("", |p| p.1);
        if key.is_empty() {
            continue;
        }
        let mine: Vec<f64> = rounds
            .iter()
            .filter(|r| {
                falsy(r.get("notes"))
                    || r.get("notes")
                        .and_then(Value::as_array)
                        .is_some_and(|n| n.iter().any(|x| x.as_str() == Some(key)))
            })
            .map(|r| r.get("t").and_then(Value::as_f64).unwrap_or(0.0))
            .collect();
        if let Some(m) = mine.into_iter().reduce(f64::max) {
            starts.push(m);
        }
    }
    if since == 0.0 {
        return since;
    }
    starts.into_iter().fold(since, f64::min)
}

// Whole seconds of an epoch.
#[expect(clippy::cast_possible_truncation, reason = "`int(since)`, an epoch")]
fn int(x: f64) -> i64 {
    x.trunc() as i64
}

// `args`, then `--` and the files.
fn with_files<'a>(mut args: Vec<&'a str>, files: &'a [String]) -> Vec<&'a str> {
    args.push("--");
    args.extend(files.iter().map(String::as_str));
    args
}

// The section `round-cause` of the object on the program's input: `check` and `subject` of the round, the subject's `files`, `rounds`, the
// dispatches kept of it, and the bundle's folder, `out`, where the round's change is written.
//
// # Errors
// The change cannot be written.
pub fn section(root: &Path, on: &Value) -> Result<Vec<String>, Fail> {
    let rounds = on.get("rounds").and_then(Value::as_array);
    let rounds = rounds.map_or(&[][..], Vec::as_slice);
    let since = rounds.last().and_then(|v| v.get("t"));
    let since = since.and_then(Value::as_f64).unwrap_or(0.0);
    let round = (text(on, "check"), text(on, "subject"));
    let files = texts(on, "files");
    capped_round_cause(
        root,
        Path::new(text(on, "out")),
        round,
        &files,
        since,
        rounds,
    )
}

// What owes the capped round itself: the record's owed reason now, and the commits since the last round.
fn capped_round_cause(
    root: &Path,
    out: &Path,
    (check, subject): (&str, &str),
    files: &[String],
    since: f64,
    rounds: &[Value],
) -> Result<Vec<String>, Fail> {
    let name = subject.split_once(':').map_or(subject, |p| p.1);
    let checks: Vec<&str> = if check == "modal-research" {
        vec!["modal-accuracy", "modal-references", "modal-gaps"]
    } else {
        vec![check]
    };
    let mut owed: Vec<String> = Vec::new();
    let owing: Vec<Unit> = match owed_units(root) {
        Ok(all) => all
            .into_iter()
            .filter(|u| {
                checks.contains(&u.check())
                    && [name.to_owned(), format!("{name}.drawing")]
                        .iter()
                        .any(|n| n == u.subject().split('#').next().unwrap_or(""))
            })
            .collect(),
        Err(e) => {
            owed = vec![format!("- (the record's owed list could not be read: {e})")];
            Vec::new()
        }
    };
    let since = key_since(rounds, &owing, since);
    let at = since_arg(int(since));
    let log = if since != 0.0 && !files.is_empty() {
        git(
            root,
            &with_files(vec!["log", &at, "--format=%h %ad %s", "--date=iso"], files),
        )
    } else {
        String::new()
    };
    let hunks = if strip(&log).is_empty() {
        String::new()
    } else {
        git(
            root,
            &with_files(
                vec!["log", &at, "-p", "--format=--- %h %ad %s", "--date=iso"],
                files,
            ),
        )
    };
    // against HEAD, not the index: a builder's staged edits are edits too
    let diff = hunks + &git(root, &with_files(vec!["diff", "HEAD"], files));
    write(
        &out.join("owes-round.diff"),
        if diff.is_empty() {
            "(no change since the last round)\n"
        } else {
            &diff
        },
    )?;
    if !owing.is_empty() {
        owed = owing
            .iter()
            .map(|u| {
                format!(
                    "- `{}`: {} - {}",
                    u.slug,
                    u.occasion,
                    owe_evidence(&u.slug, &diff)
                )
            })
            .collect();
    }
    let owed = if owed.is_empty() {
        "- (nothing listed as owed)".to_owned()
    } else {
        owed.join("\n")
    };
    let commits: Vec<String> = py_lines(&log).iter().map(|ln| format!("- {ln}")).collect();
    let commits = if commits.is_empty() {
        "- none; the working tree only".to_owned()
    } else {
        commits.join("\n")
    };
    Ok(vec![
        "## What owes the capped round\n".to_owned(),
        format!("The record owes it now:\n{owed}\n"),
        format!("Commits on the unit's files since the last round's dispatch (`owes-round.diff` beside this file holds their hunks and the working tree):\n{commits}\n"),
    ])
}

#[cfg(test)]
mod tests;
