// THE PROCESS RULE A TASK NAMES, TOLD TO ITS BUILDER AT THE START WHERE IT MAY FIT NO LONGER: the rule as its card has it, how that differs
// from what stood as the task was filed, and the rules added since that are near it. A task waits days before its start, and a rule that
// another change has moved meanwhile, or set a nearer one beside, is confirmed, or named again, before anything is built. Where neither is
// so, there is no file and the brief has no line (S2289). A new entry in the decision's history changes no rule: `make decide` puts it to
// the builder with the earlier attempts.
//
// IT IS A FILE OF ITS OWN, `<git common dir>/karo-task-rules/<feature>-<tasks>.md`, which one line of the brief names: a card's rule and
// what changed beside it would take the block past the prefix guard's 2,000 characters.
//
// ITS FOLDER IS NOT THE HANDOFFS': a file of `karo-handoffs/` that a brief names is one its builder may write its handoff to at the context
// cap, and one written there for a task is what the next builder is sent to read. This file is written whole at every brief, so a handoff
// left in it would be lost.
//
// WHAT STOOD AT THE FILING is the tree of the commit that first held the task: its file, or its line of a list before tasks were files,
// under the first id it had where it was moved ([`filing`]). One that no commit holds yet is compared with nothing. A task briefed
// again whose file says `rule-confirmed: <commit> <why>` is compared with that commit instead, the one its builder was told of: the line
// may stand uncommitted in a kept tree, so git cannot say when it was written (S2310). NEAR are the other rules of the decision, and the
// rules cited in the files the task names.
//
// It names no command to run: one named here would be a step of every builder's (`docs/process/builder-step-checklist.md`).
//
// Nothing here refuses: the brief asks, and the answer stands in the task's file. A task that names no rule, whose rule a program left
// unsettled or whose field cannot be read is told nothing here: each was a search from nothing (529 T12), and `make decide` refuses all
// three once the work is known (`change_refusal`). A task that is a line of a list, a
// repair and a close-out's round have no such file.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.confirmed_at_the_start

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;

use karo_gate_plan::plan::rule::{
    card, card_path, cited, of_line, read, Named, Said, Way, CONFIRMED, FIELD,
};
use karo_records::features::moved::{ids, moves, Reference};
use karo_records::features::task_view::{file_of, touches_of};
use karo_records::features::tasks::line_id;
use karo_text::names::STANDALONE;

use crate::tasks_of::feature_dir;

// The folder of these files under the common git directory.
const RULES: &str = "karo-task-rules";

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

// What has changed since the commit `at` of the rules `named`, and the rules added to their decisions, a line each.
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
                (Some(a), Some(b)) if a != b => format!("has other words; before: {a}"),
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

// The commit that the task `line` says its rule was last confirmed at, where `tree` holds it, and why it fitted then.
fn confirmed(tree: &Path, line: &str) -> Option<(String, String)> {
    let (_, rest) = line.split_once(&format!("[{CONFIRMED}: "))?;
    let (at, why) = rest.split_once(']')?.0.split_once(' ')?;
    let hex = at.len() >= 10 && at.chars().all(|c| c.is_ascii_hexdigit());
    let known = hex
        && !git(
            tree,
            &["rev-parse", "-q", "--verify", &format!("{at}^{{commit}}")],
        )
        .is_empty();
    known.then(|| (at.to_owned(), why.to_owned()))
}

// The rules `named` in the task's file at `rel`, each as its card has it, and what has changed since it was last confirmed, or else since
// the filing; none where nothing has, or where no commit holds the task yet.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.confirmed_at_the_start, BUILDER_STEP_WEIGHED.row_judged
fn of_named(tree: &Path, rel: &str, line: &str, named: &[Named]) -> Option<String> {
    let last = confirmed(tree, line);
    let (at, since) = match &last {
        Some((at, _)) => (at.clone(), "ITS RULE WAS LAST CONFIRMED"),
        None => (filing(tree, rel)?, "THE TASK WAS FILED"),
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
        return None;
    }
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
    let short = |at: &str| at.chars().take(10).collect::<String>();
    let _ = write!(md, "\nCHANGED SINCE {since} ({}):\n", short(&at));
    for what in told {
        let _ = writeln!(md, "- {what}");
    }
    if let Some((_, why)) = &last {
        let _ = writeln!(md, "\nIt was confirmed then: {why}.");
    }
    let now = short(&git(tree, &["rev-parse", "HEAD"]));
    let _ = writeln!(md, "\nBefore any other edit, write in the header of {rel}: `{CONFIRMED}: {now} <why the rule fits>`, with `{FIELD}` changed first where another fits now.");
    Some(md)
}

// What the builder of the task `line`, its file at `rel`, is told of its rule; none where there is nothing to say.
fn of_task(tree: &Path, rel: &str, line: &str) -> Option<String> {
    match read(of_line(line)?) {
        Ok(Said::Rules(named)) => of_named(tree, rel, line, &named),
        Ok(Said::Unsettled | Said::None(_)) | Err(_) => None,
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
