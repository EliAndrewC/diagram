// A later process-format run's part of its bundle: `--format-bundle --idents <IDENT> --previous <the last run's verdict file>`. It
// carries that verdict verbatim, the diff of the ident's files since the bundle its `BUNDLE:` line names, and the sources of only
// those history.md entries that are new or changed since. A later run judges the changed text and the previous run's BROKEN items
// only, because runs that each judge the whole bundle keep reporting faults in text that has stood there from the start.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use karo_gate_core::difflib::unified_diff;

// PROCESS: DECISION_FILES_HELD_TO_FORMAT.later_run_reads_change
// The previous run: its verdict file, its text and the ident's files as that run's bundle was built from them, by path.
pub(super) struct Previous {
    pub path: PathBuf,
    pub verdict: String,
    pub files: BTreeMap<String, String>,
}

// The file beside the bundle at `bundle` that keeps the ident's files it was built from, `{path: text}`. A later run's bundle holds a
// changed file as a diff alone, and gives no text for an unchanged one unless the verdict before it named that file. A run after it that
// read the bundle for the previous texts would miss those files and mark all their lines as added.
pub(super) fn kept(bundle: &Path) -> PathBuf {
    bundle.with_extension("files.json")
}

// The previous run read from its verdict file at `path` for the ident at `place`, or why it cannot be. A bundle with no readable kept
// files beside it is read for those it carries whole.
pub(super) fn read(path: &str, place: &str) -> Result<Previous, String> {
    let verdict = std::fs::read_to_string(path)
        .map_err(|e| format!("the previous verdict {path} cannot be read: {e}"))?;
    let Some(named) = verdict
        .lines()
        .next()
        .and_then(|l| l.strip_prefix("BUNDLE:"))
        .map(str::trim)
    else {
        return Err(format!("the previous verdict {path} names no bundle on its first line (BUNDLE: <path>), as process-format's reply opens - pass the verdict file the run's wait saved"));
    };
    let bundle = std::fs::read_to_string(named).map_err(|e| {
        format!("the previous verdict {path}: the bundle it names, {named}, cannot be read: {e}")
    })?;
    let files = std::fs::read_to_string(kept(Path::new(named)))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_else(|| files(&bundle, place));
    Ok(Previous {
        path: PathBuf::from(path),
        verdict,
        files,
    })
}

// Each file a bundle holds under a `### <place><file>` heading, by its path there, with its fenced text, read in order so a
// heading inside a file's text is never taken for one.
pub(super) fn files(bundle: &str, place: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let mut lines = bundle.lines();
    while let Some(line) = lines.next() {
        let Some(rel) = line.strip_prefix("### ").filter(|r| r.starts_with(place)) else {
            continue;
        };
        let Some(open) = lines.by_ref().find(|l| !l.trim().is_empty()) else {
            break;
        };
        let fence: String = open.chars().take_while(|c| *c == '`').collect();
        let text: Vec<&str> = lines.by_ref().take_while(|l| *l != fence).collect();
        out.insert(rel.to_owned(), text.join("\n"));
    }
    out
}

// The history.md entries of `now` new or changed since `before`: each `## ` heading with its body, joined.
pub(super) fn changed_entries(before: &str, now: &str) -> String {
    let entries = |text: &str| -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for line in text.lines() {
            if line.starts_with("## ") || out.is_empty() {
                out.push(String::new());
            }
            if let Some(last) = out.last_mut() {
                last.push_str(line);
                last.push('\n');
            }
        }
        out.into_iter().filter(|e| e.starts_with("## ")).collect()
    };
    let old = entries(before);
    entries(now)
        .into_iter()
        .filter(|e| !old.iter().any(|o| o.trim_end() == e.trim_end()))
        .collect()
}

// The later run's sections: its instruction, the previous verdict and the diff since, each file of `now` (by its path as
// bundled) against its text at the previous run.
pub(super) fn section(name: &str, previous: &Previous, now: &BTreeMap<String, String>) -> String {
    let before = &previous.files;
    let mut md = format!(
        "\n## LATER RUN of {name}: judge the diff below and the previous run's BROKEN items only\n\nThis bundle follows the run whose verdict is below. Rule each judged rule on the text the diff adds or changes, and rule each BROKEN item of that verdict again - HOLDS where the fix answered it, BROKEN where it did not. Text the diff leaves unchanged is the context only: a finding on it is no finding of this run. Each changed file stands whole in the diff, its lines marked ` ` unchanged, `-` removed and `+` added; an unchanged file the verdict names stands whole below; the rest are named, not bundled.\n\n## The previous run's verdict ({})\n\n````text\n{}\n````\n\n## The diff since the previous run\n\n",
        previous.path.display(),
        previous.verdict.trim_end()
    );
    let mut hunks = Vec::new();
    let paths: std::collections::BTreeSet<&String> = before.keys().chain(now.keys()).collect();
    for path in paths {
        // the generated references are the check's own to judge (`refs_generated`), so their diff is not carried
        if path.ends_with("/refs.json")
            && before
                .get(path)
                .map(|t| same(t, now.get(path).map_or("", String::as_str)))
                != Some(true)
        {
            hunks.push(format!(
                "{path}: regenerated since (`refs_generated` checks it) - its diff is not carried"
            ));
            continue;
        }
        let a: Vec<&str> = before.get(path).map_or(Vec::new(), |t| t.lines().collect());
        let b: Vec<&str> = now.get(path).map_or(Vec::new(), |t| t.lines().collect());
        // the whole file in one hunk, its lines marked, so a changed file is carried once
        hunks.extend(unified_diff(
            &a,
            &b,
            &format!("{path} (previous)"),
            &format!("{path} (now)"),
            a.len().max(b.len()),
        ));
    }
    if hunks.is_empty() {
        md.push_str("No file of the ident changed since the previous run.\n");
    } else {
        let text = hunks.join("\n");
        let fence = "`".repeat(
            text.split(|c| c != '`')
                .map(str::len)
                .max()
                .unwrap_or(0)
                .max(3)
                + 1,
        );
        let _ = writeln!(md, "{fence}diff\n{text}\n{fence}");
    }
    md
}

// Whether a file of `now` differs from what the previous run read: rewritten, added or gone. `refs.json` is left out, since
// `make process-refs` writes it.
pub(super) fn moved(previous: &Previous, now: &BTreeMap<String, String>) -> bool {
    let text = |of: &BTreeMap<String, String>| -> BTreeMap<String, Vec<String>> {
        of.iter()
            .filter(|(path, _)| !path.ends_with("/refs.json"))
            .map(|(path, t)| (path.clone(), t.lines().map(str::to_owned).collect()))
            .collect()
    };
    text(&previous.files) != text(now)
}

// Whether two texts hold the same lines.
pub(super) fn same(a: &str, b: &str) -> bool {
    a.lines().eq(b.lines())
}

// Whether a later run carries the file at `at` (`rel` within the ident) whole beside the diff. It does where the previous verdict
// names the file and it is unchanged since that run: a changed one stands whole in the diff. `refs.json` is carried where it is named,
// changed or not, since its diff never is.
pub(super) fn carried(previous: &Previous, at: &str, rel: &str, text: &str) -> bool {
    let unchanged = previous.files.get(at).is_some_and(|b| same(b, text));
    previous.verdict.contains(rel) && (unchanged || rel == "refs.json")
}
