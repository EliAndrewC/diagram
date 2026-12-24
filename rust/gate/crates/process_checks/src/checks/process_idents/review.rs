// The bundles for the review of the judged format standards. `check process-idents --format-owed` (`make process-format-owed`) lists
// each new-layout ident whose directory the tree's delta touches. `--format-bundle [--idents A,B]` (`make process-format-bundle
// [IDENTS=]`) writes one bundle for each ident named, or for each one owed where none is named, under
// `<git common dir>/l7r-process-format/<UTC stamp>/<IDENT>.md`, and prints one `process-format` dispatch line each.
//
// A first run's bundle holds the standards file and every file of the ident's directory but its measurement runs, which it only
// names; a later run's holds what changed since the last in place of the rest (`later.rs`). A converted ident's bundle also carries
// the `decision.md` and `history.md` it replaced (`replaced.rs`). Beside the bundle, `<IDENT>.files.json` keeps the text of the ident's files for the
// next run's diff.
//
// Each ident has a bundle of its own so that a fresh agent reads that one file and nothing under the repository, where a read would
// attach instructions it does not need. The verdicts are review ledger rows, as every reviewer's are (`ledger.rs`'s `CHECKS`), never
// a file here.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::format::{CHECKED_HERE, HELD_ELSEWHERE, STANDARDS};
use super::later::Previous;
use super::{place, DIR};
use crate::checks::Outcome;

// The agent a bundle is dispatched to.
const AGENT: &str = "process-format";
// This many bundles or more are dispatched as one `check-wave` workflow: the number at which the project's rule for agents of one type
// (the root `CLAUDE.md`) counts them as a wave.
// PROCESS: AGENT_WAVE_THROUGH_WORKFLOW.wave_through_check_wave
const WAVE: usize = 4;
// The run directories, named in a bundle and not given: a run's data is no part of the format.
const RUNS: [&str; 2] = ["measurements/results", "measurements/quiz"];

// Whether `name` is a new-layout ident of `root`: its directory holds `CLAUDE.md` and `why.md` and no `decision.md`.
pub(super) fn new_layout(root: &Path, name: &str) -> bool {
    let dir = root.join(DIR).join(name);
    dir.join("CLAUDE.md").is_file()
        && dir.join("why.md").is_file()
        && !dir.join("decision.md").exists()
}

// The new-layout idents the delta's files touch, sorted, each once.
fn owed(root: &Path) -> Vec<String> {
    let mut names: Vec<String> = super::super::delta_files(root)
        .iter()
        .filter_map(|f| {
            f.strip_prefix(&format!("{DIR}/"))?
                .split_once('/')
                .map(|(n, _)| n.to_owned())
        })
        .filter(|n| new_layout(root, n))
        .collect();
    names.sort();
    names.dedup();
    names
}

// Every file under `dir`, sorted.
fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            files(&p, out);
        } else {
            out.push(p);
        }
    }
}

// A fence longer than any run of backticks in `text`.
pub(super) fn fenced(text: &str) -> String {
    let longest = text.split(|c| c != '`').map(str::len).max().unwrap_or(0);
    let fence = "`".repeat(longest.max(3) + 1);
    format!("{fence}text\n{text}\n{fence}\n")
}

// The files of the ident `name` a bundle is built from, by path, with their text, and the run directories it names alone.
fn texts(root: &Path, name: &str) -> (BTreeMap<String, String>, Vec<String>) {
    let dir = root.join(DIR).join(name);
    let mut all = Vec::new();
    files(&dir, &mut all);
    let mut runs = Vec::new();
    let mut now = BTreeMap::new();
    for p in all {
        let rel = p.strip_prefix(&dir).unwrap_or(&p).display().to_string();
        // a run is a directory of its own there; a file beside the runs (the quiz's questions) is bundled
        let held = RUNS.iter().find_map(|r| {
            rel.strip_prefix(&format!("{r}/"))?
                .split_once('/')
                .map(|(unit, _)| (r, unit.to_owned()))
        });
        if let Some((run, unit)) = held {
            let named = format!("{run}/{unit}/");
            if !runs.contains(&named) {
                runs.push(named);
            }
            continue;
        }
        let text = String::from_utf8_lossy(&std::fs::read(&p).unwrap_or_default()).into_owned();
        now.insert(format!("{}{rel}", place(name)), text);
    }
    (now, runs)
}

// One ident's bundle, written to `path`: a first run's, as the tests build it.
#[cfg(test)]
pub(super) fn bundle_text(root: &Path, name: &str, path: &Path) -> String {
    bundle_with(root, name, path, None).unwrap().0
}

// The text of one ident's bundle, which the caller writes to `path`, a later run's where `previous` gives the run before it; and the
// ident's files it was built from, which the caller keeps beside it for the run after.
//
// # Errors
//
// Where the decision a conversion replaced cannot be read.
fn bundle_with(
    root: &Path,
    name: &str,
    path: &Path,
    previous: Option<&Previous>,
) -> Result<(String, BTreeMap<String, String>), String> {
    let standards = std::fs::read_to_string(root.join(STANDARDS)).unwrap_or_default();
    let mut md = format!(
        "# process-format, {name} (483 T14)\n\nBUNDLE: {}\nIDENT: {name}\n\nRule every judged rule of the standards below on this ident's files, by your agent file, and reply in its form. The checked rules ({}) are check-process-idents'; report one only where these files show it broken.\n\n## The standards ({STANDARDS})\n\n{}",
        path.display(),
        CHECKED_HERE.iter().chain(&HELD_ELSEWHERE).copied().collect::<Vec<_>>().join(", "),
        fenced(&standards)
    );
    let dir = root.join(DIR).join(name);
    let (now, runs) = texts(root, name);
    // a later run's verdict and diff, and the files it carries whole beside them (`later::carried`)
    let before = previous.map(|p| &p.files);
    if let Some(prev) = previous {
        md.push_str(&super::later::section(name, prev, &now));
    }
    // the decision a conversion replaced, so that its rules are compared with the new ones
    md.push_str(&super::replaced::section(root, name, previous.is_some())?);
    let _ = write!(md, "\n## The ident's files ({})\n", place(name));
    let mut unchanged = Vec::new();
    for (at, text) in &now {
        let rel = at.strip_prefix(&place(name)).unwrap_or(at);
        let (carried, same) = match (previous, before) {
            (Some(prev), Some(before)) => (
                super::later::carried(prev, at, rel, text),
                before.get(at).is_some_and(|b| super::later::same(b, text)),
            ),
            _ => (true, false),
        };
        if carried {
            let _ = write!(md, "\n### {at}\n\n{}", fenced(text));
        } else if same {
            unchanged.push(rel.to_owned());
        }
    }
    if !unchanged.is_empty() {
        let _ = writeln!(
            md,
            "\nUNCHANGED SINCE THE PREVIOUS RUN AND NAMED BY NO FINDING OF IT, NOT BUNDLED: {}",
            unchanged.join(", ")
        );
    }
    if !runs.is_empty() {
        let _ = writeln!(
            md,
            "\nRUNS NOT BUNDLED (their data, no part of the format): {}",
            runs.join(", ")
        );
    }
    // each entry's named source, so that `reasons_sourced` judges a reason against its text; on a later run, those of the entries
    // new or changed since alone
    if dir.join("history.md").is_file() {
        // history.md and its parts as one, the previous bundle's read so too
        let history = super::history::text(&dir);
        let judged = match previous {
            Some(prev) => {
                let at = place(name);
                let before = super::history::join(
                    prev.files
                        .iter()
                        .filter(|(f, _)| {
                            f.strip_prefix(&at)
                                .is_some_and(|r| super::history::holds(Path::new(r)))
                        })
                        .map(|(f, t)| (f.clone(), t.clone()))
                        .collect(),
                );
                super::later::changed_entries(&before, &history)
            }
            None => history,
        };
        let listed = if judged.is_empty() {
            "\nNo entry of history.md changed since the previous run: `reasons_sourced` has nothing new to judge.\n".to_owned()
        } else {
            super::capture::sources(root, &judged) + &super::replaced::history(root, name)?
        };
        let _ = write!(
            md,
            "\n## The sources history.md's entries name\n\nUnder each entry's heading, the text of each source it names: a task's line, whole, a plan decision, amendment or section, a research section, a brief, a reviewer note, an `ask:` ruling; then, for a converted ident, the history.md it replaced, a source of any entry's reason, for `reasons_sourced`{}.\n{listed}",
            if previous.is_some() { " - on a later run, the entries new or changed since alone" } else { "" }
        );
    }
    Ok((md, now))
}

// `--format-owed [ROOT]`.
fn owed_cli(root: &Path) -> Outcome {
    let names = owed(root);
    if names.is_empty() {
        return Outcome::out(
            "process-format-owed: no new-layout ident in the delta - none owed\n".to_owned(),
        );
    }
    Outcome::out(format!(
        "process-format-owed: {} owed - {}; make process-format-bundle writes their bundles\n",
        names.len(),
        names.join(", ")
    ))
}

// The git common directory of `root`, absolute.
pub(super) fn common(root: &Path) -> Option<PathBuf> {
    let mut ask = Command::new("git");
    ask.arg("-C").arg(root);
    ask.args(["rev-parse", "--path-format=absolute", "--git-common-dir"]);
    let done = l7r_base::spawn::output(&mut ask)
        .ok()
        .filter(|o| o.status.success())?;
    Some(PathBuf::from(String::from_utf8_lossy(&done.stdout).trim()))
}

// `--format-bundle [--idents A,B] [ROOT]`.
fn bundle_cli(root: &Path, named: Option<&str>, previous: Option<&str>, changed: bool) -> Outcome {
    let idents: Vec<String> = match named {
        Some(list) => list
            .split([',', ' '])
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .collect(),
        None => owed(root),
    };
    for n in &idents {
        if !new_layout(root, n) {
            return Outcome::usage(&format!("process-format-bundle: {n} is no new-layout ident ({DIR}/{n}/ holding CLAUDE.md and why.md) - an old-layout ident is reviewed once the roll-out rewrites it (483 spec FR-001)\n"));
        }
    }
    if previous.is_some() && idents.len() != 1 {
        return Outcome::usage("process-format-bundle: --previous carries one ident's verdict - name that ident alone (IDENTS=<IDENT> PREVIOUS=<its last verdict file>)\n");
    }
    let previous = match previous
        .map(|p| super::later::read(p, &place(&idents[0])))
        .transpose()
    {
        Ok(p) => p,
        Err(e) => return Outcome::refuse(format!("process-format-bundle: {e}\n")),
    };
    if idents.is_empty() {
        return Outcome::out("process-format-bundle: no new-layout ident in the delta and none named (IDENTS=) - nothing to bundle\n".to_owned());
    }
    // with `--changed`, a close-out's closing run is owed only where a file changed since its last run
    if changed
        && previous
            .as_ref()
            .is_some_and(|p| !super::later::moved(p, &texts(root, &idents[0]).0))
    {
        return Outcome::out(format!("process-format-bundle: none owed - no file of {} but refs.json changed since the bundle its last run read\n", idents[0]));
    }
    let Some(git) = common(root) else {
        return Outcome::refuse(format!(
            "process-format-bundle: {} is in no git repository\n",
            root.display()
        ));
    };
    let stamp = l7r_gate_core::record::repo::utc_now().replace([':', '-'], "");
    // PROCESS: NONE - where a bundle is written
    let out = git.join("l7r-process-format").join(stamp);
    if let Err(e) = std::fs::create_dir_all(&out) {
        return Outcome::refuse(format!(
            "process-format-bundle: {} cannot be made: {e}\n",
            out.display()
        ));
    }
    let mut said = format!(
        "process-format-bundle: {} bundle(s), one an ident, under {}\n",
        idents.len(),
        out.display()
    );
    if idents.len() >= WAVE {
        said.push_str("Dispatch them AT ONCE as a check-wave (agentType process-format, a unit an ident), each a fresh agent, never the ident's author:\n");
    } else {
        said.push_str("Dispatch each to a fresh agent, never the ident's author:\n");
    }
    for n in &idents {
        let path = out.join(format!("{n}.md"));
        let (md, now) = match bundle_with(root, n, &path, previous.as_ref()) {
            Ok(built) => built,
            Err(e) => return Outcome::refuse(format!("process-format-bundle: {e}\n")),
        };
        let wrote = std::fs::write(&path, md).and_then(|()| {
            std::fs::write(
                super::later::kept(&path),
                serde_json::json!(now).to_string(),
            )
        });
        if let Err(e) = wrote {
            return Outcome::refuse(format!(
                "process-format-bundle: {} cannot be written: {e}\n",
                path.display()
            ));
        }
        let _ = writeln!(said, "  Agent(subagent_type: \"{AGENT}\", prompt: \"Read the bundle {} and rule the ident in it.\")", path.display());
    }
    said.push_str("Record each pass's findings as review ledger rows: make ledger-owed names them owed, WRITE= writes them\n");
    Outcome::out(said)
}

// The two modes, `args` after the mode word: `--idents <list>` (bundle alone) and the root.
pub(super) fn cli(mode: &str, args: &[String]) -> Outcome {
    let usage = || {
        Outcome::usage("usage: l7r-gate check process-idents --format-owed [ROOT] | --format-bundle [--idents A,B [--previous <verdict file> [--changed]]] [ROOT]\n")
    };
    let mut rest = args;
    let mut named = None;
    if mode == "--format-bundle" && rest.first().map(String::as_str) == Some("--idents") {
        let Some(list) = rest.get(1) else {
            return usage();
        };
        named = Some(list.as_str());
        rest = &rest[2..];
    }
    let mut previous = None;
    if named.is_some() && rest.first().map(String::as_str) == Some("--previous") {
        let Some(file) = rest.get(1) else {
            return usage();
        };
        previous = Some(file.as_str());
        rest = &rest[2..];
    }
    let changed = previous.is_some() && rest.first().map(String::as_str) == Some("--changed");
    if changed {
        rest = &rest[1..];
    }
    if rest.len() > 1 || rest.first().is_some_and(|a| a.starts_with("--")) {
        return usage();
    }
    let root = PathBuf::from(rest.first().map_or(".", String::as_str));
    if mode == "--format-owed" {
        owed_cli(&root)
    } else {
        bundle_cli(&root, named, previous, changed)
    }
}
