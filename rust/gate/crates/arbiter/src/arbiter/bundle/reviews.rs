// The rounds of a review and the feature's own files, for the arbiter's bundle: a plan review's rounds, a spec review's from the
// subagent transcripts, a review unit's verdict record, and the feature's `request.md` and `spec.md`.

use std::collections::HashSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_check_rounds::checks::arbiter::subject_parts;
use l7r_check_rounds::checks::reply;
use l7r_records::features::lookup::PATTERN;
use l7r_records::features::review_record;
use serde_json::{json, Map, Value};

use super::marks::mark_rounds;
use super::sections::{field, g, json_file, since_arg, text, truthy};
use crate::record::bundle::{hit, py_str, pyre, relative, shown, sort_paths, write};
use crate::record::py_lines;
use crate::record::repo::{fail, read_text, Fail};

static SPEC_ROUND: LazyLock<Regex> = LazyLock::new(|| pyre(r"MODE (?:2|3)\b|SPECIFICATION REVIEW"));
static VERDICT: LazyLock<Regex> = LazyLock::new(|| {
    pyre(r"[Vv]erdict\W{0,6}(FAITHFUL|CHANGES REQUIRED|NOT FAITHFUL|BLOCKED|CLEAR)")
});
static REVIEWS: LazyLock<Regex> = LazyLock::new(|| {
    pyre(
        &[
            r"(?:^MODE 3 \(VERIFY\) - round \d+ of (?:feature |specs/)|",
            PATTERN,
            r")(\d+-[a-z0-9][a-z0-9-]*?)(?=[/,\s.']|$)",
        ]
        .concat(),
    )
});
static FEATURE_NUMBER: LazyLock<Regex> =
    LazyLock::new(|| pyre(r"(?:^|[^a-z0-9])f(\d{3})(?:[^0-9]|$)"));

// A JSON file's object, or {} where it does not parse.
fn object(path: &Path) -> Map<String, Value> {
    json_file(path)
        .ok()
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default()
}

// The rounds that the plan section of `subject` - a task, or a repair of it - has had in feature directory `d`
// ([`crate::plan::rounds_of`]), or those of its process rule judged alone. A repair's are those from the first that names its heading, as the review-round guard counts them.
pub fn task_rounds(d: &Path, subject: &str) -> Vec<Value> {
    let (task, repair) = subject_parts(subject).unwrap_or_else(|| (subject.to_owned(), None));
    let review = Value::Object(object(&review_record::path(d)));
    if subject.ends_with(review_record::RULE_SUBJECT) {
        let rounds = review_record::alone_rounds(&review, &task);
        return rounds.into_iter().cloned().collect();
    }
    let rounds = crate::plan::rounds_of(&review, &task);
    let from = repair.map_or(0, |r| {
        let opens = pyre(&format!(r"^#{{2,4}}\s+{r}\b"));
        let of_it = |v: &Value| {
            let blocks = v.get("blocks").and_then(Value::as_array);
            blocks.is_some_and(|b| b.iter().any(|k| hit(&opens, &py_str(k))))
        };
        let first = rounds.iter().position(|v| of_it(v));
        first.unwrap_or(rounds.len())
    });
    rounds.into_iter().skip(from).cloned().collect()
}

// An ask about a plan review carries that review's rounds: (lines, the plan's path). A plan round's trigger names its `task`, whose
// rounds alone are listed, since the newest round of the plan may be another task's.
pub fn plan_rounds(d: &Path, task: Option<&str>) -> (Vec<String>, PathBuf) {
    let mut review = object(&review_record::path(d));
    if let Some(t) = task {
        review.insert("block_reviews".to_owned(), json!(task_rounds(d, t)));
    }
    let rounds: Vec<&Value> = review
        .get("block_reviews")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|r| r.is_object())
        .collect();
    let plan = d.join("plan.md");
    let Some(last) = rounds.last() else {
        return (
            vec!["## The plan review's rounds\n\n- (none recorded)\n".to_owned()],
            plan,
        );
    };
    let blocks = |r: &Value| -> HashSet<String> {
        r.get("blocks")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .map(py_str)
            .collect()
    };
    let subject = blocks(last);
    let mut rows = Vec::new();
    for (i, r) in rounds
        .iter()
        .filter(|r| task.is_some() || !subject.is_disjoint(&blocks(r)))
        .enumerate()
    {
        rows.push(format!(
            "### Round {}: {} ({})\n",
            i + 1,
            field(r, "verdict", "?"),
            field(r, "reviewed", "?")
        ));
        let found: Vec<String> = r
            .get("decisions")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter(|x| x.is_object() && x.get("class").and_then(Value::as_str) != Some("within"))
            .map(|x| {
                let s = format!(
                    "- {} - {}: {} {}",
                    field(x, "id", "?"),
                    field(x, "class", "?"),
                    field(x, "summary", ""),
                    field(x, "why", "")
                );
                s.trim_end_matches(l7r_text::py_text::is_space).to_owned()
            })
            .collect();
        if found.is_empty() {
            rows.push("- every decision within".to_owned());
        } else {
            rows.extend(found);
        }
        rows.push(String::new());
    }
    let of = task.map_or_else(
        || "the blocks of the newest round".to_owned(),
        |t| format!("{t}'s, oldest first"),
    );
    (
        vec![format!(
            "## The plan review's rounds ({of})\n\n{}\n",
            rows.join("\n")
        )],
        plan,
    )
}

// The text a subagent was dispatched with: its transcript's first record. Only the first line is read, because this is asked of
// every subagent transcript on the machine, which are gigabytes.
fn first_prompt(transcript: &Path) -> String {
    let Ok(file) = std::fs::File::open(transcript) else {
        return String::new();
    };
    let mut bytes = Vec::new();
    let _ = std::io::BufRead::read_until(&mut std::io::BufReader::new(file), b'\n', &mut bytes);
    let line = String::from_utf8_lossy(&bytes);
    let line = line.as_ref();
    let first: Value = if line.is_empty() {
        json!({})
    } else {
        match serde_json::from_str(line) {
            Ok(v) => v,
            Err(_) => return String::new(),
        }
    };
    let content = first
        .get("message")
        .filter(|m| truthy(Some(m)))
        .and_then(|m| m.get("content"));
    match content {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(items)) => items
            .iter()
            .filter(|b| b.is_object())
            .map(|b| text(b, "text"))
            .collect(),
        _ => String::new(),
    }
}

// The feature a review's dispatch reviews.
fn reviewed_feature(prompt: &str) -> String {
    let p = prompt.trim_start_matches(l7r_text::py_text::is_space);
    REVIEWS
        .captures(p)
        .ok()
        .flatten()
        .and_then(|c| c.get(1))
        .map_or_else(String::new, |m| m.as_str().to_owned())
}

#[cfg(test)]
thread_local! {
    // The transcripts a test's spec rounds and replies read on its own thread: this machine's are thousands of files, slow to read, and
    // would make the test's result depend on them. `None` is no directory at all, never this machine's. The build of the binary has no
    // such seam.
    pub(crate) static TRANSCRIPTS: std::cell::RefCell<Option<PathBuf>> = const { std::cell::RefCell::new(None) };
}

// A spec review's rounds, each reviewer's whole reply beside the MANIFEST and its findings marked.
pub fn spec_rounds(out: &Path, subject: &str) -> Result<Vec<String>, Fail> {
    spec_rounds_in(&transcripts_base(), out, subject)
}

// Where the bundle reads the subagent transcripts: this machine's `~/.claude/projects`; in a test build, the directory the test
// gave ([`TRANSCRIPTS`]) and the empty path - which holds nothing - where it gave none.
pub(super) fn transcripts_base() -> PathBuf {
    #[cfg(test)]
    return TRANSCRIPTS.with(|t| t.borrow().clone()).unwrap_or_default();
    #[cfg(not(test))]
    super::marks::transcripts()
}

// [`spec_rounds`] over the transcripts under `base`.
#[expect(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "the transcript names Claude Code writes, as the Python's glob matched them"
)]
fn spec_rounds_in(base: &Path, out: &Path, subject: &str) -> Result<Vec<String>, Fail> {
    let mut found: Vec<(std::time::SystemTime, PathBuf)> = Vec::new();
    let mut all: Vec<PathBuf> = Vec::new();
    for a in std::fs::read_dir(base).into_iter().flatten().flatten() {
        for b in std::fs::read_dir(a.path()).into_iter().flatten().flatten() {
            for f in std::fs::read_dir(b.path().join("subagents"))
                .into_iter()
                .flatten()
                .flatten()
            {
                let n = f.file_name().to_string_lossy().into_owned();
                if n.starts_with("agent-") && n.ends_with(".jsonl") {
                    all.push(f.path());
                }
            }
        }
    }
    sort_paths(&mut all);
    for f in all {
        let prompt = first_prompt(&f);
        if reviewed_feature(&prompt) == subject
            && hit(&SPEC_ROUND, &prompt)
            && !prompt.contains("MODE 4")
        {
            found.push((
                std::fs::metadata(&f)
                    .and_then(|m| m.modified())
                    .map_err(fail)?,
                f,
            ));
        }
    }
    if found.is_empty() {
        return Ok(vec!["- (no spec review dispatch found in the subagent transcripts - read the Review history)\n".to_owned()]);
    }
    found.sort_by(|a, b| {
        a.0.cmp(&b.0)
            .then_with(|| a.1.components().cmp(b.1.components()))
    });
    let replies: Vec<String> = found
        .iter()
        .map(|(_, f)| reply::reply_of(&f.to_string_lossy(), ""))
        .collect();
    let mut lines = Vec::new();
    for (i, (r, marked)) in replies.iter().zip(mark_rounds(&replies, &[])).enumerate() {
        let i = i + 1;
        let verdict = if r.is_empty() {
            "no reply (stopped)".to_owned()
        } else {
            VERDICT
                .captures(r)
                .ok()
                .flatten()
                .map_or_else(|| "no verdict".to_owned(), |c| c[1].to_owned())
        };
        lines.push(format!("### Round {i}: spec-fidelity ({verdict})\n"));
        if !r.is_empty() {
            write(&out.join(format!("round-{i}-spec-fidelity.md")), r)?;
            lines.push(format!(
                "The whole reply: `round-{i}-spec-fidelity.md` beside this file."
            ));
        }
        if marked.is_empty() {
            lines.push(
                if r.is_empty() {
                    "- (no reply)"
                } else {
                    "- (no findings it numbers or bullets - read the whole reply)"
                }
                .to_owned(),
            );
        } else {
            lines.extend(marked.iter().map(|(m, f)| format!("- {m}: {f}")));
        }
        lines.push(String::new());
    }
    Ok(vec![lines.join("\n") + "\n"])
}

// The review ledger's rows of `check` that name `name`.
fn ledger_rows(root: &Path, check: &str, name: &str) -> Result<Vec<String>, Fail> {
    let mark = format!("| {check} |");
    // the folder's month files, read as one
    let mut text = String::new();
    for f in l7r_records::ledger::folder::files(&root.join(l7r_records::ledger::folder::DIR)) {
        text.push_str(&read_text(&f)?);
        text.push('\n');
    }
    Ok(py_lines(&text)
        .into_iter()
        .filter(|ln| ln.starts_with("| ") && ln.contains(&mark) && ln.contains(name))
        .map(str::to_owned)
        .collect())
}

// The measurements that verify a finding of `subject`, from every feature's `measurements.json`.
fn verifying(root: &Path, subject: &str) -> Vec<String> {
    let mut measured: Vec<PathBuf> = l7r_gate_core::spec_dir::all(root)
        .into_iter()
        .map(|d| d.join("measurements.json"))
        .filter(|p| p.is_file())
        .collect();
    sort_paths(&mut measured);
    measured
        .iter()
        .flat_map(|m| object(m).into_iter().collect::<Vec<_>>())
        .filter(|(_, v)| {
            v.is_object()
                && v.get("subject").and_then(Value::as_str) == Some(subject)
                && truthy(v.get("verifies"))
        })
        .map(|(k, v)| {
            format!(
                "- `{k}` verifies {}: {}",
                field(&v, "verifies", "None"),
                field(&v, "method", "")
            )
        })
        .collect()
}

// The commits on the unit's sheet since its verdict was written, as `edits-since-verdict.diff`.
fn sheet_edits(root: &Path, out: &Path, rec: &Path, name: &str) -> Result<(), Fail> {
    #[expect(clippy::cast_possible_wrap, reason = "an epoch")]
    let since = std::fs::metadata(rec)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs() as i64);
    // the sheet's folders, from the one pool walk
    let sheet: Vec<String> = l7r_gate_pool::walk(root)
        .in_tree(l7r_gate_pool::LIVE)
        .filter(|m| m.name == name)
        .map(l7r_gate_pool::Map::rel)
        .collect();
    let edits = if sheet.is_empty() {
        String::new()
    } else {
        let at = since_arg(since);
        let mut args = vec![
            "log",
            at.as_str(),
            "-p",
            "--format=--- %h %ad %s",
            "--date=iso",
            "--",
        ];
        args.extend(sheet.iter().map(String::as_str));
        g(root, &args)
    };
    write(
        &out.join("edits-since-verdict.diff"),
        if edits.is_empty() {
            "(no commit on the sheet since the verdict)\n"
        } else {
            &edits
        },
    )
}

// A review unit's earlier rounds from its verdict record and its ledger rows, where the check state holds none. The record and its
// dispositions are in the common git directory, where the review wrote them: a builder's tree's own git directory holds none.
pub fn review_verdicts(root: &Path, out: &Path, subject: &str) -> Result<Vec<String>, Fail> {
    let git_dir = l7r_text::layout::common_git_dir(root);
    let rec = git_dir
        .join("review-verdicts")
        .join(format!("{subject}.json"));
    if subject.is_empty() || !rec.is_file() {
        return Ok(Vec::new());
    }
    std::fs::copy(&rec, out.join("earlier-verdict.json")).map_err(fail)?;
    let (check, name) = (
        subject.split("--").next().unwrap_or(subject),
        subject.split_once("--").map_or(subject, |p| p.1),
    );
    let rows = ledger_rows(root, check, name)?;
    let dispo = git_dir
        .join("review-dispositions")
        .join(format!("{subject}.json"));
    if dispo.is_file() {
        std::fs::copy(&dispo, out.join("dispositions.json")).map_err(fail)?;
    }
    let verifies = verifying(root, subject);
    sheet_edits(root, out, &rec, name)?;
    let rows = if rows.is_empty() {
        "- (no ledger row names it)".to_owned()
    } else {
        rows.join("\n")
    };
    let verifies = if verifies.is_empty() {
        "- (no measurement verifies a finding)".to_owned()
    } else {
        verifies.join("\n")
    };
    Ok(vec![
        "## The earlier rounds (from the verdict record and the ledger; the check state kept none)\n".to_owned(),
        format!("`earlier-verdict.json` beside this file is the unit's last verdict record. Its ledger rows:\n\n{rows}\n"),
        "## What was done about the last round\n".to_owned(),
        format!("Each finding's disposition: `dispositions.json` (the review-accept rows, where there are any) and the measurements that verify a finding:\n\n{verifies}\n\nThe sheet's edits since the verdict: `edits-since-verdict.diff`.\n"),
    ])
}

// Where the feature's `request.md` and `spec.md` may be: the active feature, then the feature a trigger names by number.
fn feature_dirs(root: &Path, d: Option<&Path>, trigger: &str) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = d.map(Path::to_path_buf).into_iter().collect();
    if let Some(c) = FEATURE_NUMBER.captures(trigger).ok().flatten() {
        let prefix = format!("{}-", &c[1]);
        let mut named: Vec<PathBuf> = l7r_gate_core::spec_dir::all(root)
            .into_iter()
            .filter(|d| l7r_gate_core::spec_dir::name(d).starts_with(&prefix))
            .collect();
        sort_paths(&mut named);
        out.extend(named);
    }
    let mut seen: Vec<PathBuf> = Vec::new();
    for p in out {
        if !seen.contains(&p) && p.is_dir() {
            seen.push(p);
        }
    }
    seen
}

fn under(p: &Path, root: &Path) -> String {
    if p.starts_with(root) {
        relative(p, root)
    } else {
        shown(p)
    }
}

// Copy the feature's `request.md` and `spec.md` beside the MANIFEST and name only the ones copied.
pub fn feature_section(
    root: &Path,
    out: &Path,
    d: Option<&Path>,
    trigger: &str,
) -> Result<String, Fail> {
    let dirs = feature_dirs(root, d, trigger);
    let (mut copied, mut missing) = (Vec::new(), Vec::new());
    for (name, what) in [("request.md", "the GM's words"), ("spec.md", "the spec")] {
        let Some(src) = dirs.iter().map(|p| p.join(name)).find(|p| p.is_file()) else {
            missing.push(name);
            continue;
        };
        // each whole, its parts too where it is split
        let dir = src.parent().unwrap_or(root);
        let text = if name == "request.md" {
            l7r_records::features::archive::request::full(dir)
        } else {
            let mut whole = Vec::new();
            for f in l7r_records::features::archive::spec_parts::files(dir) {
                whole.push(std::fs::read_to_string(&f).map_err(fail)?);
            }
            whole.join("\n")
        };
        std::fs::write(out.join(name), text).map_err(fail)?;
        copied.push(format!(
            "`{name}` ({what}, from {})",
            under(src.parent().unwrap_or(root), root)
        ));
    }
    let mut text = "## The feature\n\n".to_owned();
    if !copied.is_empty() {
        let _ = writeln!(text, "Beside this file: {}.", copied.join("; "));
    }
    if !missing.is_empty() {
        let looked = dirs
            .iter()
            .map(|p| under(p, root))
            .collect::<Vec<_>>()
            .join(", ");
        let looked = if looked.is_empty() {
            "no feature directory resolved".to_owned()
        } else {
            looked
        };
        let _ = writeln!(
            text,
            "NOT in this bundle: {} - found in none of: {looked}. Rule from the sections above.",
            missing.join(", ")
        );
    }
    Ok(text)
}

#[cfg(test)]
mod tests;
