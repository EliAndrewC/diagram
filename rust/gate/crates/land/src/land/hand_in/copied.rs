//! A COPIED MEASUREMENT SCRIPT IS FLAGGED AT HAND-IN (461 T211; the GM 2026-11-29: "measurement / review tasks should default to
//! producing reusable metrics-gathering scripts, even if those scripts are rarely used"): a hand-in whose commit ADDS a `.py` or
//! `.sh` under `docs/records/measurements/` that repeats an earlier record's script, or is named for a measure subcommand, is told to promote
//! the analysis to `rust/gate/crates/measure/` - a NOTICE beside the hand-in's line, never a refusal: the measurement still lands.
//! WHY: 249 scripts were saved under `docs/records/measurements/` in November 2026 and none was reused as a tool (461 T210's count).
//!
//! CHEAP on purpose (the task's line: names and a content hash, no diff of every script): three git calls and one file read - the
//! scripts the commit adds (`git diff --name-only --diff-filter=A`), their blob ids at the commit and every earlier script's at the base
//! (`git ls-tree -r`, the blob id IS the content hash, so no script is read), and the measure subcommands from the dispatch's
//! `Some("<name>") =>` arms ([`DISPATCH`]). Each added script gets ONE reason, the first that holds:
//! 1. a COPY: its blob id is an earlier script's;
//! 2. the SAME NAME: its name past a `t<n>-` prefix, without its extension, is an earlier script's (`t214-census.py` after
//!    `t162-census.py`);
//! 3. a SUBCOMMAND'S NAME: the words of that name hold a measure subcommand's words in a row (`t300-task-time.sh`, `task-time`).
//!
//! A decision (the algorithmically easier route, the task line silent): "repeats an analysis" is read from the name and the bytes
//! alone; a script that repeats one under a new name and new bytes goes unflagged, the price of reading nothing.

use std::path::Path;

use super::must;
use super::RECORDS;

/// The measure crate's dispatch, whose `Some("<name>") =>` arms are the subcommands a script's name is held to.
pub(super) const DISPATCH: &str = "rust/gate/crates/measure/src/measure.rs";

/// A script: `.py` or `.sh`.
#[expect(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "the repository names its scripts in lower case; a `.PY` file is no script of its tooling"
)]
fn script(path: &str) -> bool {
    path.ends_with(".py") || path.ends_with(".sh")
}

/// A script's name past its directory and a `t<n>-` (or `t<n><letter>-`) task prefix, without its extension.
pub(super) fn stem(path: &str) -> &str {
    let name = path.rsplit('/').next().unwrap_or(path);
    let name = name.rsplit_once('.').map_or(name, |(s, _)| s);
    let rest = name.strip_prefix('t').unwrap_or_default();
    let digits = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    let tail = &rest[digits..];
    // one letter may follow the number (`t57b-`)
    let tail = match tail.as_bytes() {
        [c, b'-', ..] if c.is_ascii_lowercase() => &tail[1..],
        _ => tail,
    };
    match tail.strip_prefix('-') {
        Some(s) if digits > 0 && !s.is_empty() => s,
        _ => name,
    }
}

/// The words of a name, split at `-`, `_` and `.`.
fn words(name: &str) -> Vec<&str> {
    name.split(['-', '_', '.'])
        .filter(|w| !w.is_empty())
        .collect()
}

/// The subcommands the dispatch's text names, each `Some("<name>") =>` arm once.
pub(super) fn subcommands(dispatch: &str) -> Vec<String> {
    let mut names: Vec<String> = dispatch
        .lines()
        .filter_map(|l| l.trim().strip_prefix("Some(\""))
        .filter_map(|l| {
            l.split_once("\")")
                .filter(|(_, r)| r.trim_start().starts_with("=>"))
        })
        .map(|(n, _)| n.to_owned())
        .collect();
    names.dedup();
    names
}

/// The one reason each added script (`(blob, path)`) is flagged, against the earlier scripts and the subcommands; none for a script
/// that holds no reason.
pub(super) fn flags(
    added: &[(String, String)],
    earlier: &[(String, String)],
    subs: &[String],
) -> Vec<String> {
    let mut said = Vec::new();
    for (blob, path) in added {
        let mine = stem(path);
        let ws = words(mine);
        let held = |s: &String| {
            let sw = words(s);
            !sw.is_empty() && ws.windows(sw.len()).any(|w| w == sw.as_slice())
        };
        if let Some((_, from)) = earlier.iter().find(|(b, _)| b == blob) {
            said.push(format!("{path} is a copy of {from}"));
        } else if let Some((_, from)) = earlier.iter().find(|(_, p)| stem(p) == mine) {
            said.push(format!("{path} is named as {from} is"));
        } else if let Some(sub) = subs.iter().find(|s| held(s)) {
            said.push(format!(
                "{path} is named for the measure subcommand {sub} (l7r-gate measure {sub})"
            ));
        }
    }
    said
}

/// The `(blob, path)` pairs of `git ls-tree -r` output, scripts only.
fn listed(out: &str) -> Vec<(String, String)> {
    out.lines()
        .filter_map(|l| l.split_once('\t'))
        .filter(|(_, p)| script(p))
        .filter_map(|(meta, p)| Some((meta.split_whitespace().nth(2)?.to_owned(), p.to_owned())))
        .collect()
}

/// The hand-in's notice over the commit `head` against `base`, read in `tree`: "" where no added script is flagged, or a git call fails
/// (a notice never stops a hand-in).
pub(super) fn notice(tree: &Path, base: &str, head: &str) -> String {
    let added = must(
        tree,
        &[
            "diff",
            "--name-only",
            "--diff-filter=A",
            base,
            head,
            "--",
            RECORDS,
        ],
    )
    .unwrap_or_default();
    let added: Vec<&str> = added.lines().filter(|p| script(p)).collect();
    if added.is_empty() {
        return String::new();
    }
    let mut ls = vec!["ls-tree", "-r", head, "--"];
    ls.extend(&added);
    let added = listed(&must(tree, &ls).unwrap_or_default());
    let earlier = listed(&must(tree, &["ls-tree", "-r", base, "--", RECORDS]).unwrap_or_default());
    let subs = subcommands(&std::fs::read_to_string(tree.join(DISPATCH)).unwrap_or_default());
    let said = flags(&added, &earlier, &subs);
    if said.is_empty() {
        return String::new();
    }
    format!("hand-in: NOTICE (a flag, not a refusal - the work is handed in): {} - a repeated analysis is a tool, not a copy: promote the analysis to rust/gate/crates/measure/ as a measure subcommand with a make target, and have the next measurement run it (461 T211)\n", said.join("; "))
}

#[cfg(test)]
mod tests {
    use super::{flags, stem, subcommands};

    fn pairs(items: &[(&str, &str)]) -> Vec<(String, String)> {
        items
            .iter()
            .map(|(b, p)| ((*b).to_owned(), (*p).to_owned()))
            .collect()
    }

    #[test]
    fn a_stem_drops_the_directory_the_task_prefix_and_the_extension() {
        assert_eq!(stem("docs/records/measurements/x/t162-census.py"), "census");
        assert_eq!(stem("docs/records/measurements/x/t57b-census.sh"), "census");
        assert_eq!(stem("time.py"), "time");
        assert_eq!(stem("d/tasks.py"), "tasks");
        assert_eq!(stem("d/t-x.py"), "t-x");
        assert_eq!(stem("d/t12.py"), "t12");
        assert_eq!(stem("d/t12-.py"), "t12-");
        assert_eq!(stem("d/t12ab-x.py"), "t12ab-x");
        assert_eq!(stem("d/noext"), "noext");
    }

    #[test]
    fn the_subcommands_are_the_dispatch_s_arms() {
        let text = "        Some(\"census\") => census::cli(rest),\n        Some(\"task-time\") => x,\n    Some(\"no\")\n    let a = Some(\"x\");\n";
        assert_eq!(subcommands(text), ["census", "task-time"]);
    }

    #[test]
    fn each_script_takes_its_first_reason_and_a_new_one_none() {
        let earlier = pairs(&[("b1", "d/a/t1-census.py"), ("b2", "d/a/t2-other.sh")]);
        let subs = ["task-time".to_owned(), String::new()];
        let added = pairs(&[
            ("b1", "d/b/t9-census.py"),
            ("b3", "d/b/t9-census.sh"),
            ("b4", "d/b/t9-task-time-split.py"),
            ("b5", "d/b/t9-task.py"),
            ("b6", "d/b/t9-fresh.py"),
        ]);
        assert_eq!(
            flags(&added, &earlier, &subs),
            [
                "d/b/t9-census.py is a copy of d/a/t1-census.py",
                "d/b/t9-census.sh is named as d/a/t1-census.py is",
                "d/b/t9-task-time-split.py is named for the measure subcommand task-time (l7r-gate measure task-time)",
            ]
        );
    }
}
