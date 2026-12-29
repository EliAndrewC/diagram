// An unmerged file whose two changes come apart by a rule, so that no later hand-in need be reverted with the failing one for it.
//
// Every process change writes its decision's `history.md`, `ident.json` and `refs.json`, each at the end of a list, so two hand-ins of
// one decision always stop the revert of the first, though neither touches what the other wrote.

use std::path::Path;

use karo_gate_process_checks::checks::process_idents::{merge_ident_json, DIR};

use super::super::carry::{hunks, ident_json, new_layout, refs_ident, PAGE};
use super::put_back::put_back;
use super::{git, must, untick};

// Whether a tool writes `path` whole from the tree: a decision's `refs.json` or the page of the make targets. It is written again after
// a revert, so its conflict is nobody's work and never a stop.
pub(super) fn generated(path: &str) -> bool {
    path == PAGE || refs_ident(path).is_some()
}

// Settles the generated files among `unmerged`, where the revert stopped on `stops` besides. A list is put back as `tip` has it, for
// [`super::lists`] to write once the reverts are made. The page is written from the Makefile the revert leaves; while a stop stands
// that file may hold a conflict, so the page is then as the tip has it. Two of them stop the revert after all: the list of a decision
// that the revert takes away, since a later hand-in changed what names it and so rests on it, and a page that cannot be written.
// PROCESS: RED_CHANGE_TAKEN_OFF_STAGING.come_apart_no_stop
pub(super) fn written(
    tree: &Path,
    tip: &str,
    unmerged: &[String],
    stops: &mut Vec<String>,
) -> Result<(), String> {
    let (page, lists): (Vec<_>, Vec<_>) = unmerged.iter().cloned().partition(|p| p == PAGE);
    let stands = |p: &String| refs_ident(p).is_some_and(|name| new_layout(tree, name));
    let (stand, gone): (Vec<_>, Vec<_>) = lists.into_iter().partition(stands);
    put_back(tree, tip, &stand)?;
    stops.extend(gone);
    if page.is_empty() {
        return Ok(());
    }
    if !stops.is_empty() {
        return put_back(tree, tip, &page);
    }
    if karo_gate_cohort::make_docs::write(tree).code == 0 {
        must(tree, &["add", "--", PAGE])?;
    } else {
        stops.extend(page);
    }
    Ok(())
}

// Merges the unmerged file `path` again by the rule of its kind, and writes and stages the result. False, the file still unmerged,
// where its kind has no rule, a side lacks it, or the conflict stands by the rule too. The kinds:
//
// - a Rust file, with its three sides in the one comment form, each `///` and `//!` read as `//`
//   (`karo_gate_comments::comment_form::plain`). Without this, the revert of a change written in the old form stops on each file whose doc
//   lines were rewritten since beside the change's own lines, and to revert the commit that rewrote them would touch thousands of files;
// - a decision's history, with the change's own entries taken out from among those added beside them ([`without`]);
// - a decision's `ident.json`, its lists by whole entry as a carry merges them, the rest as text.
// PROCESS: RED_CHANGE_TAKEN_OFF_STAGING.come_apart_no_stop
pub(super) fn merged(tree: &Path, path: &str) -> Result<bool, String> {
    let rust = Path::new(path).extension().is_some_and(|e| e == "rs");
    if !rust && !is_history(path) && ident_json(path).is_none() {
        return Ok(false);
    }
    let mut sides = Vec::new();
    for stage in [2, 1, 3] {
        let (rc, text) = git(tree, &["show", &format!(":{stage}:{path}")])?;
        if rc != 0 {
            return Ok(false);
        }
        sides.push(text);
    }
    let [ours, base, theirs] = [&*sides[0], &*sides[1], &*sides[2]];
    let text = if rust {
        let plain = |text: &str| karo_gate_comments::comment_form::plain(text, &|_| true);
        clean(tree, [&plain(ours), &plain(base), &plain(theirs)])
    } else if is_history(path) {
        hunks(
            &merge_file(tree, &["--diff3"], [ours, base, theirs])?.1,
            &mut without,
        )
    } else {
        merge_ident_json([base, ours, theirs], &|[b, o, t]| clean(tree, [o, b, t]))
    };
    let Ok(text) = text else {
        return Ok(false);
    };
    untick::put(tree, path, &text)?;
    must(tree, &["add", "--", path])?;
    Ok(true)
}

// Whether `path` is a decision's `history.md` or a part of it, `history/<nn>.md`.
fn is_history(path: &str) -> bool {
    path.strip_prefix(DIR)
        .and_then(|p| p.strip_prefix('/')?.split_once('/'))
        .is_some_and(|(_, file)| file == "history.md" || file.starts_with("history/"))
}

// git's merge of three texts, ours first, with its exit (0 where no conflict is left); `form` is how a conflict is shown.
fn merge_file(tree: &Path, form: &[&str], sides: [&str; 3]) -> Result<(i32, String), String> {
    let scratch = karo_os::tempdir::TempDir::new("karo-eject-sides");
    let mut args = ["merge-file", "-p", "-q"].map(str::to_owned).to_vec();
    args.extend(form.iter().map(|f| (*f).to_owned()));
    for (name, text) in ["ours", "base", "theirs"].iter().zip(sides) {
        untick::put(scratch.path(), name, text)?;
        args.push(scratch.path().join(name).to_string_lossy().into_owned());
    }
    git(tree, &args.iter().map(String::as_str).collect::<Vec<_>>())
}

// [`merge_file`]'s text where no conflict is left, else an error.
fn clean(tree: &Path, sides: [&str; 3]) -> Result<String, String> {
    match merge_file(tree, &[], sides)? {
        (0, text) => Ok(text),
        _ => Err("a conflict".to_owned()),
    }
}

// One conflict of a history's revert - the tip's lines, the change's and those from before it - with the change's entries taken out of
// the tip's. An error, the conflict left standing, unless the change only added there, whole entries, which the tip holds once,
// unedited and together, with no line of another's written on under them.
fn without([ours, base, theirs]: &[String; 3]) -> Result<String, String> {
    // lines that open with an entry's heading, or hold nothing
    let entries = |lines: &[&str]| {
        let first = lines.iter().find(|l| !l.trim().is_empty());
        first.is_none_or(|l| l.starts_with("## "))
    };
    let [tip, own] = [ours, base].map(|s| s.split_inclusive('\n').collect::<Vec<_>>());
    if !theirs.is_empty() || own.is_empty() || !entries(&own) {
        return Err("no whole entries added".to_owned());
    }
    let at: Vec<usize> = (0..tip.len())
        .filter(|i| tip[*i..].starts_with(&own))
        .collect();
    match at[..] {
        [i] if entries(&tip[i + own.len()..]) => {
            Ok(tip[..i].concat() + &tip[i + own.len()..].concat())
        }
        _ => Err("the entries do not stand once and whole".to_owned()),
    }
}
