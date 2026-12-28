// THE PROCESS RULE A TASK NAMES, TOLD TO ITS BUILDER AT THE START: the rule as its card has it, whether its card or its decision's
// history has changed since the task was filed, and the rules added since that are near it. A task waits days before its start, and a rule
// that another change has moved meanwhile is confirmed, or named again, before anything is built. A task a program filed, which had nobody
// to ask, names it now.
//
// IT IS A FILE OF ITS OWN, `<git common dir>/l7r-task-rules/<feature>-<tasks>.md`, which one line of the brief names: a card's rule and
// what changed beside it would take the block past the prefix guard's 2,000 characters.
//
// ITS FOLDER IS NOT THE HANDOFFS': a file of `l7r-handoffs/` that a brief names is one its builder may write its handoff to at the context
// cap, and one written there for a task is what the next builder is sent to read. This file is written whole at every brief, so a handoff
// left in it would be lost.
//
// WHAT STOOD AT THE FILING is the tree of the commit that first held the task: its file, or its line of a list before tasks were files,
// under the first id it had where it was moved ([`filing`]). One that no commit holds yet is compared with nothing. An entry of the history
// counts as changed where its text does, and as new by its heading, so one moved whole into a part of the history is neither. NEAR are
// the other rules of the decision, and the rules cited in the files the task names.
//
// It names no command to run: one named here would be a step of every builder's (`docs/process/builder-step-checklist.md`).
//
// Nothing here refuses: the brief asks, and the answer stands in the task's file. A task that names no rule is told nothing
// here: that ask was most of these files, each a search from nothing (529 T12). `make decide` asks it, once its work is known. A task that is a line of a list, a
// repair and a close-out's round have no such file.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.confirmed_at_the_start

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;

use l7r_gate_plan::plan::rule::{
    card, card_path, cited, of_line, read, Named, Said, Way, CONFIRMED, FIELD, FORM, HOME,
};
use l7r_records::features::moved::{ids, moves, Reference};
use l7r_records::features::task_view::{file_of, touches_of};
use l7r_records::features::tasks::line_id;
use l7r_text::names::STANDALONE;

use crate::tasks_of::feature_dir;

// The folder of these files under the common git directory.
const RULES: &str = "l7r-task-rules";

// `git -C tree <args>`'s output, "" where it fails: what did not stand at a commit is no text there.
fn git(tree: &Path, args: &[&str]) -> String {
    let (ok, out) = crate::git(tree, args);
    let out = if ok == Some(0) { out } else { Vec::new() };
    String::from_utf8_lossy(&out).into_owned()
}

// The rules of `ident`'s card at the commit `at`.
fn rules_at(tree: &Path, at: &str, ident: &str) -> Vec<(String, String)> {
    card(&git(tree, &["show", &format!("{at}:{}", card_path(ident))]))
}

// The names of `now` that `then` lacks.
fn added(now: &[(String, String)], then: &[(String, String)]) -> Vec<String> {
    let new = now
        .iter()
        .filter(|(n, _)| !then.iter().any(|(o, _)| o == n));
    new.map(|(n, _)| n.clone()).collect()
}

// The entries of `ident`'s history at the commit `at`, in all its files: each heading, and its text with its spaces made one.
fn entries_at(tree: &Path, at: &str, ident: &str) -> Vec<(String, String)> {
    let [whole, parts] = ["history.md", "history"].map(|f| format!("{HOME}/{ident}/{f}"));
    let files = git(
        tree,
        &["ls-tree", "-r", "--name-only", at, "--", &whole, &parts],
    );
    let mut out: Vec<(String, String)> = Vec::new();
    for file in files.lines() {
        let text = git(tree, &["show", &format!("{at}:{file}")]);
        for entry in format!("\n{text}").split("\n## ").skip(1) {
            let (heading, body) = entry.split_once('\n').unwrap_or((entry, ""));
            let body: Vec<&str> = body.split_whitespace().collect();
            out.push((heading.trim().to_owned(), body.join(" ")));
        }
    }
    out
}

// What has changed in `ident`'s history since the commit `at`, a line each: the entries new, of other words, and gone.
fn history_changes(tree: &Path, at: &str, ident: &str) -> Vec<String> {
    let [then, now] = [at, "HEAD"].map(|c| entries_at(tree, c, ident));
    let has = |of: &[(String, String)], heading: &str| of.iter().any(|(h, _)| h == heading);
    let mut out = Vec::new();
    for entry in now.iter().filter(|e| !then.contains(e)) {
        let what = if has(&then, &entry.0) {
            "an entry with other words"
        } else {
            "a new entry"
        };
        out.push(format!("{what} in {ident}'s history: {}", entry.0));
    }
    let gone = then.iter().filter(|(h, _)| !has(&now, h));
    out.extend(gone.map(|(h, _)| format!("an entry gone from {ident}'s history: {h}")));
    out
}

// Every name of the task whose file is at `rel`, the feature's key and its id, the oldest first: `ids`
// gives the name it has now and then the others as the map has them, which each move adds to at its end.
fn names(tree: &Path, rel: &str) -> Vec<Reference> {
    let name = Path::new(rel).file_stem().unwrap_or_default();
    let name = name.to_string_lossy();
    let of_feature = name.strip_prefix('F').and_then(|n| n.split_once('.'));
    let (key, id) = of_feature.unwrap_or((STANDALONE, &name));
    let mut all = ids(&moves(tree), key, id);
    all.rotate_left(1);
    all
}

// The commit that filed the task whose file is at `rel`: under its oldest name that any commit holds, the first with its line in the
// feature's list, or else with its file; none where no commit holds it yet. The paths are written out, which takes git 0.1 to 1.7 s
// where a pattern over `specs/` took it 7.
fn filing(tree: &Path, rel: &str) -> Option<String> {
    let first = |what: &str, paths: &[String]| {
        let mut args = vec!["log", "--format=%H", what, "--"];
        args.extend(paths.iter().map(String::as_str));
        // the last of the log: a file is added again where two branches meet
        git(tree, &args).lines().last().map(str::to_owned)
    };
    names(tree, rel).iter().find_map(|(key, id)| {
        if key == STANDALONE {
            let file = format!("specs/open/standalone-tasks/{id}.md");
            return first("--diff-filter=A", &[file]);
        }
        let slug = feature_dir(tree, key)?;
        let slug = slug.file_name()?.to_string_lossy().into_owned();
        let homes = ["specs", "specs/open/features", "specs/closed/features"];
        let of = |file: &str| homes.map(|h| format!("{h}/{slug}/{file}"));
        first(&format!("-S] {id} "), &of("tasks.md"))
            .or_else(|| first("--diff-filter=A", &of(&format!("tasks/F{key}.{id}.md"))))
    })
}

// What has changed since the commit `at` of the rules `named`, and of the cards and histories of their decisions, a line each.
fn changes(tree: &Path, at: &str, named: &[Named]) -> Vec<String> {
    let mut out = Vec::new();
    let idents: BTreeSet<&str> = named.iter().map(|n| n.ident.as_str()).collect();
    for ident in idents {
        let [then, now] = [at, "HEAD"].map(|c| rules_at(tree, c, ident));
        let ours: Vec<&Named> = named.iter().filter(|n| n.ident == ident).collect();
        for n in &ours {
            let text = |rules: &[(String, String)]| {
                let found = rules.iter().find(|(name, _)| *name == n.rule);
                found.map(|(_, words)| words.clone())
            };
            let what = match (text(&then), text(&now)) {
                (Some(a), Some(b)) if a != b => format!("has other words; at the filing: {a}"),
                (Some(_), None) => "is on the card no longer".to_owned(),
                (None, Some(_)) => "stands on the card, and did not".to_owned(),
                _ => continue,
            };
            out.push(format!("`{}` {what}", n.cited()));
        }
        let mut near = added(&now, &then);
        near.retain(|r| ours.iter().all(|n| n.rule != *r));
        if !near.is_empty() {
            out.push(format!("rules added to {ident}: {}", near.join(", ")));
        }
        out.extend(history_changes(tree, at, ident));
    }
    out
}

// The rules cited in the files `touches` names that no card had at the commit `at`, less those of the decisions `named` tells of.
fn near_in_files(tree: &Path, at: &str, touches: &str, named: &[Named]) -> Vec<String> {
    let files: Vec<&str> = touches.split(", ").filter(|f| *f != "none").collect();
    if files.is_empty() {
        return Vec::new();
    }
    let args = [&["grep", "-h", "-I", "PROCESS:", "HEAD", "--"], &files[..]].concat();
    let rules = cited(&git(tree, &args));
    let idents: BTreeSet<&str> = rules.iter().map(|(i, _)| i.as_str()).collect();
    let mut out = Vec::new();
    for ident in idents {
        if named.iter().any(|n| n.ident == ident) {
            continue;
        }
        let [then, now] = [at, "HEAD"].map(|c| rules_at(tree, c, ident));
        let new = added(&now, &then).into_iter();
        let new = new.filter(|r| rules.contains(&(ident.to_owned(), r.clone())));
        out.extend(new.map(|r| format!("{ident}.{r}")));
    }
    out
}

// The rules `named` in the task's file at `rel`, each as its card has it, and what has changed since the filing.
fn of_named(tree: &Path, rel: &str, line: &str, named: &[Named]) -> String {
    let mut md = String::new();
    for n in named {
        let rules = rules_at(tree, "HEAD", &n.ident);
        let stands = rules.iter().find(|(name, _)| *name == n.rule);
        let words = match stands {
            Some((_, words)) => words.as_str(),
            None if n.way == Way::Adds => &n.sentence,
            None => "(on no card now)",
        };
        let _ = writeln!(md, "- {} `{}`: {words}", n.way.word(), n.cited());
    }
    let Some(at) = filing(tree, rel) else {
        return md;
    };
    let mut told = changes(tree, &at, named);
    let near = near_in_files(tree, &at, touches_of(line).unwrap_or_default(), named);
    if !near.is_empty() {
        told.push(format!(
            "rules its files cite, added since: {}",
            near.join(", ")
        ));
    }
    if told.is_empty() {
        md.push_str("\nNothing of it has changed since the task was filed.\n");
        return md;
    }
    let short: String = at.chars().take(10).collect();
    let _ = write!(md, "\nCHANGED SINCE THE TASK WAS FILED ({short}):\n");
    for what in told {
        let _ = writeln!(md, "- {what}");
    }
    let confirmed = line.split_once(&format!("[{CONFIRMED}: "));
    if let Some((why, _)) = confirmed.and_then(|(_, rest)| rest.split_once(']')) {
        let _ = writeln!(
            md,
            "\nConfirmed already: {why}. Confirm it again only for what is newer."
        );
    } else {
        let _ = writeln!(md, "\nBefore any other edit, write in the header of {rel}: `{CONFIRMED}: <why the rule still fits>`, or in `{FIELD}` the rule that fits now.");
    }
    md
}

// What the builder of the task `line`, its file at `rel`, is told of its rule; none where there is nothing to say.
fn of_task(tree: &Path, rel: &str, line: &str) -> Option<String> {
    let ask = |why: &str| {
        format!("{why} Before any other edit, write it in the header of {rel}, `{FIELD}: ...`: {FORM}. Find the rule by docs/process/placement-checklist.md. `none` is for work that changes nothing of how our process behaves or what it asks.\n")
    };
    match read(of_line(line)?) {
        Ok(Said::Unsettled) => Some(ask("Its rule is unsettled: a program filed it.")),
        Err(why) => Some(ask(&format!("Its `{FIELD}` cannot be read: {why}."))),
        Ok(Said::None(_)) => None,
        Ok(Said::Rules(named)) => Some(of_named(tree, rel, line, &named)),
    }
}

// The brief's line that names the file of the rules of `lines`, tasks of feature `key` with their lines, written now in `common` from what
// `tree` holds; "" where there is nothing to say, or the file cannot be written, which stops no brief.
pub(super) fn line<T: AsRef<str>>(
    (tree, common): (&Path, &Path),
    (key, tasks): (&str, &[String]),
    lines: &[(T, String)],
) -> String {
    let Some(d) = feature_dir(tree, key) else {
        return String::new();
    };
    let mut md = String::new();
    for (task, line) in lines {
        let task = task.as_ref();
        let id = line_id(line).unwrap_or(task);
        let Some((path, _)) = file_of(&d, id) else {
            continue;
        };
        let rel = path
            .strip_prefix(tree)
            .unwrap_or(&path)
            .to_string_lossy()
            .into_owned();
        if let Some(said) = of_task(tree, &rel, line) {
            let _ = write!(md, "## {key} {task}: its process rule\n\n{said}\n");
        }
    }
    let dir = common.join(RULES);
    let file = dir.join(format!("{key}-{}.md", tasks.join("-")));
    let written = !md.is_empty()
        && std::fs::create_dir_all(&dir).is_ok()
        && std::fs::write(&file, md).is_ok();
    if written {
        format!("RULE: read {} before any edit.\n", file.display())
    } else {
        String::new()
    }
}

#[cfg(test)]
mod tests;
