// PROCESS: RESEARCH_QUESTION_SIZE_CAPPED.prose_capped
// PROCESS: RESEARCH_QUESTION_SIZE_CAPPED.claim_not_trimmed
// PROCESS: RESEARCH_QUESTION_SIZE_CAPPED.own_limit
// A research question's prose stays under a size cap, on the questions a change touches. The cap is about what a check reads in one turn,
// and only unusually large questions are over it (`docs/guidance/research/research-record-rules/part-4.md`, "A question has a size"); each
// one over it is split along its topics by the session that works its page. A run is recorded by `usage_log` under `USAGE_LOG_TOOL`.
//
// Its HTML comments count: what the cap bounds is a check agent's read, and a check's bundle copies the page whole, comments and all
// (`record-format` and `modal-research` read the `Evidence:` and `Grounds:` lines, a removed claim's history). They are about a fifth of
// the record's question pages, so a cap on the visible words alone would leave that much of the read unbounded.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use super::moves::moved_only;
use super::{git_text, Outcome};

pub(super) const USAGE_LOG_TOOL: &str = "check-question-size";
const USAGE: &str = "usage: l7r-gate check question-size [--report | --all] [--base <rev>]\n";
const CAP: usize = 20_000;
const RECORD: &str = "research";
const COMPANIONS: [&str; 2] = [".notes.html", ".originals.html"];

fn with_commas(n: usize) -> String {
    let digits = n.to_string();
    digits
        .chars()
        .enumerate()
        .fold(String::new(), |mut out, (at, c)| {
            if at > 0 && (digits.len() - at) % 3 == 0 {
                out.push(',');
            }
            out.push(c);
            out
        })
}

fn is_question(rel: &str) -> bool {
    let (dirs, name) = rel.rsplit_once('/').unwrap_or(("", rel));
    let pattern = l7r_text::regex::build(r"^[0-9]{4}-[^.]+(?:\.drawing)?\.html$").unwrap();
    pattern.is_match(name).unwrap_or(false) && dirs.split('/').any(|p| p == "questions")
}

// A question's notes or originals file names the question it belongs to; a question is itself.
fn question_of(rel: &str) -> String {
    COMPANIONS
        .iter()
        .find_map(|s| rel.strip_suffix(s).map(|head| format!("{head}.html")))
        .unwrap_or_else(|| rel.to_owned())
}

// The question's prose in bytes, its HTML comments with it (see the module's head). A money mark is markup around words already counted,
// and an item tag is data no reader of the page reads, its label and its pop-up bullet, so neither counts. The cap, `make question-sizes`
// and the size-edit rule all read this one measure: by the file's bytes, a page's item tags could make a plain correction read as an edit
// to fit the cap.
fn prose(text: &str) -> usize {
    let money = l7r_text::regex::build(r#"(?s)<span class="money"[^>]*>(.*?)</span>"#).unwrap();
    l7r_gate_research::record::items::strip(&money.replace_all(text, "$1")).len()
}

fn size(path: &Path) -> usize {
    prose(&std::fs::read_to_string(path).unwrap_or_default())
}

fn merge_base(root: &Path) -> String {
    l7r_gate_core::delta_base::of(root)
}

#[cfg(test)]
fn changed(root: &Path) -> Vec<String> {
    changed_from(root, &merge_base(root))
}

fn changed_from(root: &Path, base: &str) -> Vec<String> {
    let against = if base.is_empty() { "HEAD" } else { base };
    let names = git_text(root, &["diff", "--name-only", against, "--", RECORD]);
    let mut all: Vec<String> = names.split_whitespace().map(str::to_owned).collect();
    all.extend(l7r_base::untracked::under(root, &[RECORD]));
    let moved = moved_only(root, base, &all);
    let wanted: BTreeSet<String> = all
        .iter()
        .filter(|n| !moved.contains(*n))
        .map(|n| question_of(n))
        .filter(|q| is_question(q) && root.join(q).is_file())
        .collect();
    wanted.into_iter().collect()
}

fn every(root: &Path) -> Vec<String> {
    let mut found: Vec<PathBuf> = std::fs::read_dir(root.join(RECORD).join("questions"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .collect();
    found.sort();
    found
        .iter()
        .map(|p| {
            format!(
                "{RECORD}/questions/{}",
                p.file_name().unwrap_or_default().to_string_lossy()
            )
        })
        .filter(|q| is_question(q))
        .collect()
}

fn report(root: &Path) -> Outcome {
    let limits = limits::read(root, CAP).unwrap_or_default();
    let mut over: Vec<(usize, String)> = every(root)
        .into_iter()
        .map(|q| (size(&root.join(&q)), q))
        .filter(|(n, q)| *n > limits.get(q).copied().unwrap_or(CAP))
        .collect();
    over.sort_by(|a, b| b.cmp(a));
    let mut out = String::new();
    for (n, q) in &over {
        let _ = writeln!(out, "{:>7}  {q}", with_commas(*n));
    }
    let _ = writeln!(
        out,
        "{} question(s) over {} bytes of prose",
        over.len(),
        with_commas(CAP)
    );
    Outcome::out(out)
}

const SPLIT: &str = "HTML comments count: a check's bundle copies the page whole, so its agent reads them; split it along its topics (a finding stays with its decision; each part its own question and heading; the joins point, they do not restate). Why and how: docs/guidance/research/research-record-rules.md, 'A question has a size'";

// The refusal of a size edit of `q` (the page over its limit at `base`, or the words it removed putting it back over) that
// drops a claim-bearing token the page and the pages its split pointers (`<a class="moved">`) name no longer hold.
fn size_edit_refusal(root: &Path, base: &str, q: &str, limit: usize) -> Option<String> {
    let old = git_text(root, &["show", &format!("{base}:{q}")]);
    let new = std::fs::read_to_string(root.join(q)).unwrap_or_default();
    if old.is_empty() || old == new {
        return None;
    }
    let removed = size_edit::removed_bytes(&old, &new);
    let (before, after) = (prose(&old), prose(&new));
    if !size_edit::is_size_edit(before, after, removed, limit) {
        return None;
    }
    // Only a split's pointer, `<a class="moved" href=...>`, carries a token: the triage (POINTER in
    // `rust/gate/crates/owed/src/record/triage/change.rs`) follows no other link, so a section kept behind a plain link would pass here and be
    // owed as removed there.
    let link = l7r_text::regex::build(
        r#"<a\s+class="moved"\s+href="(\d{4}-[a-z0-9-]+(?:\.drawing)?\.html)(?:#[^"]*)?""#,
    )
    .unwrap();
    let dir = root.join(RECORD).join("questions");
    let linked: Vec<String> = link
        .captures_iter(&new)
        .map_while(Result::ok)
        .filter_map(|c| c.get(1).map(|m| m.as_str().to_owned()))
        .filter_map(|name| std::fs::read_to_string(dir.join(name)).ok())
        .collect();
    let lost = size_edit::lost(&old, &new, &linked);
    if lost.is_empty() {
        return None;
    }
    let mut out = format!("question-size: {q} is a SIZE EDIT ({} bytes of prose at the base, {} now, {removed} removed, against its {} limit) and it drops claim-bearing words the page no longer holds:\n", with_commas(before), with_commas(after), with_commas(limit));
    for l in &lost {
        let _ = writeln!(out, "  [{}] {} `{}`", l.block, l.kind.word(), l.token);
    }
    let _ = writeln!(out, "  No edit to fit the cap may change a claim (the GM 2026-11-23). Put the words back and split the page instead: a new question (`make reserve KIND=question KEY=\"<heading>\"`) takes a section whole, and the source page keeps a sentence where the section was, pointing to it in the split's form `<a class=\"moved\" href=\"NNNN-<slug>.html\">` - a token standing on that page counts as kept; a plain link does not, as the pop-up and claims triage follow only that form. A page that is one indivisible topic: a limit of its own in research/size-limits.json, with the size-exception check's INDIVISIBLE verdict (.claude/agents/size-exception.md). A correction, not a fit to the cap: SIZE_EDIT_OK=\"<why>\".");
    Some(out)
}

// `l7r-gate check question-size [--report | --all] [--base <rev>]`: the questions a change touched (`make quick`), each held to its limit
// and, if the change is a size edit, to keeping every claim; or with `--all` every question of the record held to its limit (`make
// static`), since one over the cap that no change touches would otherwise stand unseen. `--base` names the base a delta run diffs against,
// by default the hand-in's base where one is named, else the merge base with `origin/main`.
pub(super) fn cli(args: &[String], root: &Path) -> Outcome {
    let escape = std::env::var("SIZE_EDIT_OK").ok();
    logged_to(args, root, escape.as_deref(), &l7r_os::log::dir())
}

// The size edit of `q` that `SIZE_EDIT_OK` let through, kept in the guard log at `log`.
// PROCESS: GUARD_ESCAPE_STATES_REASON.escape_recorded
fn record_size_edit(root: &Path, q: &str, why: &str, log: &Path) {
    let entry = l7r_os::log::Entry {
        guard: "question-size",
        event: "escaped",
        detail: &format!("{q}: {why}"),
        rule: "size-edit-ok",
        context: None,
        input: &serde_json::json!({ "cwd": root.to_string_lossy() }),
        session_name: "",
    };
    let _ = l7r_os::log::write_at(log, &entry, std::time::SystemTime::now());
}

// [`cli`] with `SIZE_EDIT_OK`'s value handed in and an escape kept in the guard log at `log`.
fn logged_to(args: &[String], root: &Path, escape: Option<&str>, log: &Path) -> Outcome {
    if args.iter().any(|a| a == "--report") {
        return report(root);
    }
    let limits = match limits::read(root, CAP) {
        Ok(l) => l,
        Err(bad) => return Outcome::refuse(bad.join("\n") + "\n"),
    };
    let limit = |q: &str| limits.get(q).copied().unwrap_or(CAP);
    let all = args.iter().any(|a| a == "--all");
    let base = match args
        .iter()
        .position(|a| a == "--base")
        .map(|i| args.get(i + 1))
    {
        None => merge_base(root),
        // `^{commit}` keeps a rev from being read as an option and asks for a commit. One that fails, or none given, is refused, since the
        // run would otherwise be on whatever an empty base diffs to.
        Some(None) => return Outcome::usage(USAGE),
        Some(Some(b)) => {
            let sha = git_text(
                root,
                &[
                    "rev-parse",
                    "--verify",
                    "--quiet",
                    &format!("{b}^{{commit}}"),
                ],
            );
            if sha.trim().is_empty() {
                return Outcome::usage(&format!(
                    "question-size: --base {b} names no commit\n{USAGE}"
                ));
            }
            sha.trim().to_owned()
        }
    };
    let pages = if all {
        every(root)
    } else {
        changed_from(root, &base)
    };
    let mut err = String::new();
    for q in &pages {
        let n = size(&root.join(q));
        if n > limit(q) {
            let _ = writeln!(
                err,
                "question-size: {q} is {} bytes of prose, over the {} {} - {SPLIT}.",
                with_commas(n),
                with_commas(limit(q)),
                if limit(q) == CAP {
                    "cap"
                } else {
                    "limit recorded for it"
                }
            );
        }
    }
    let mut note = String::new();
    if !all {
        for q in &pages {
            if let Some(refusal) = size_edit_refusal(root, &base, q, limit(q)) {
                match escape {
                    Some(why) if l7r_base::escape::enough(why) => {
                        record_size_edit(root, q, why, log);
                        let _ = writeln!(note, "question-size: {q}: a size edit's claim check stood aside - SIZE_EDIT_OK: {why}");
                    }
                    _ => err.push_str(&refusal),
                }
            }
        }
    }
    if err.is_empty() {
        return Outcome::out(note);
    }
    if all {
        let _ = writeln!(err, "question-size: every question is held to its limit, whoever touched it last - `make question-sizes` lists them largest first; split each by page session (make page-session), never cut a claim to fit.");
    }
    Outcome::refuse(err)
}

mod limits;
mod size_edit;

// The record's question pages at least, and the first page that was split to come under the cap: what `every` must still find.
// PROCESS: CHECK_PROVEN_TO_FIRE.subjects_counted
const PAGES_LEAST: usize = 400;
const FIRST_SPLIT: &str = "/0115-servants-in-a-samurai-household";

// The scan of the record's pages (`tree_scans.rs`): they are found, and the cap still admits the first one split to meet it.
// `check question-size --all` holds every page to the cap, but would be green over a record it did not find.
pub(super) fn scan(root: &Path) -> Vec<String> {
    let found = every(root);
    let mut bad = Vec::new();
    if found.len() <= PAGES_LEAST {
        bad.push(format!("only {} question pages found under {RECORD}/questions, where more than {PAGES_LEAST} stand - the listing in question_size.rs lost them", found.len()));
    }
    let split = found.iter().find(|q| q.contains(FIRST_SPLIT));
    if !split.is_some_and(|q| size(&root.join(q)) <= CAP) {
        bad.push(format!("the page {RECORD}/questions{FIRST_SPLIT}*.html, split to come under the cap, is gone or over it - split it again, or name another page here where it was renamed"));
    }
    bad
}

#[cfg(test)]
mod tests;
