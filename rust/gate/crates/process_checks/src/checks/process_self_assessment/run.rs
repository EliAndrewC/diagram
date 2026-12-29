// A self-assessment run's record and its two bundles: `make self-assessment-start`, `make self-assessment-bundle
// ROLE=measurer|assessor` and `make self-assessment-close`.
//
// WHY: one agent gathers the figures and another judges them, and the author fills the checklist first and the assessor judges it
// again without seeing the author's answers, so that no judgment already made can bend the figures or the second verdict. So a run
// is a directory, `docs/process/<IDENT>/assessments/<YYYY-MM-DD>/`, of four files written in order by different hands, and the
// record `bundled.json` (below): `author.md` (the author's filled copy, committed first), `figures.md` (the measurer's, each figure
// with its method), `assessor.md` (the assessor's, ruled on those figures alone) and `findings.jsonl` (each item the two copies'
// verdicts differ on, and each answer to the open question, a proposed item), written by the close, a dispute's rounds added to it.
//
// What each hand may see is held here, not asked of it. The measurer's bundle holds the recorded commands and each item's evidence
// requirement, never a value or a verdict. The assessor's holds the checklist, the files directly in the decision's directory and
// `figures.md`, never `author.md`, and is refused until `author.md` is committed and complete. It records `author.md`'s committed
// blob in `bundled.json`, committed alone as it is written, and the close (and any later assessor's bundle) is refused where
// `author.md` no longer matches it, so an author cannot amend after seeing `assessor.md`. The close is held while the assessor
// leaves an item NEEDS-MEASUREMENT, and the measurer's next bundle then holds those items alone.

use std::path::{Path, PathBuf};
use std::process::Command;

use karo_os::spawn;

use super::{read, reply, QUESTION};
use crate::checks::process_coverage::ledger::ident_form;
use crate::checks::process_idents::DIR;

pub mod dispute;
pub mod seed;

// Which agent a bundle is for.
#[derive(Clone, Copy)]
pub enum Role {
    Measurer,
    Assessor,
}

impl Role {
    fn parse(word: &str) -> Option<Self> {
        match word {
            "measurer" => Some(Self::Measurer),
            "assessor" => Some(Self::Assessor),
            _ => None,
        }
    }

    fn word(self) -> &'static str {
        match self {
            Self::Measurer => "measurer",
            Self::Assessor => "assessor",
        }
    }
}

// An open-question answer that proposes nothing, never recorded as a proposed item.
const NOTHING: [&str; 2] = ["none", "nothing"]; // PROCESS: GUESS

// `ident`'s directory, refused where the name is no ident or no directory holds it.
fn ident_dir(root: &Path, ident: &str) -> Result<PathBuf, String> {
    if !ident_form(ident) {
        return Err(format!("{ident} is not an ident - upper snake case, two words or more (docs/process/process-idents.md)"));
    }
    let dir = root.join(DIR).join(ident);
    if dir.is_dir() {
        Ok(dir)
    } else {
        Err(format!(
            "{DIR}/{ident}/ is no ident's directory - make it first (docs/process/process-idents.md)"
        ))
    }
}

// The run read: its date and its directory as a path from the root.
struct Run {
    date: String,
    rel: String,
    dir: PathBuf,
}

// The run of `date`, else the latest run by its date (the directory names sort as dates) that is no seeded run.
fn run_of(root: &Path, ident: &str, date: Option<&str>) -> Result<Run, String> {
    let dir = ident_dir(root, ident)?.join("assessments");
    let date = match date {
        Some(d) => d.to_owned(),
        // PROCESS: DECISION_SELF_ASSESSED.assessor_tested_by_seeded_flaw
        // no DATE= reads the latest run, never a seeded one, which is named by date too
        None => std::fs::read_dir(&dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.path().is_dir())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|name| !seed::seeded(root, ident, name))
            .max()
            .ok_or_else(|| {
                format!("{ident} has no run - make self-assessment-start IDENT={ident}")
            })?,
    };
    let rel = format!("{DIR}/{ident}/assessments/{date}");
    if !dir.join(&date).is_dir() {
        return Err(format!(
            "{ident} has no run of {date} - {rel}/ does not exist"
        ));
    }
    Ok(Run {
        dir: dir.join(&date),
        date,
        rel,
    })
}

fn git(root: &Path, args: &[&str]) -> Option<String> {
    let done = spawn::output(Command::new("git").arg("-C").arg(root).args(args)).ok()?;
    done.status
        .success()
        .then(|| String::from_utf8_lossy(&done.stdout).trim().to_owned())
}

// Whether `rel` is committed as it stands: tracked, and no change to it in the index or the tree.
fn committed(root: &Path, rel: &str) -> bool {
    git(root, &["ls-files", "--error-unmatch", "--", rel]).is_some()
        && git(root, &["status", "--porcelain", "--", rel]).is_some_and(|s| s.is_empty())
}

// The run's record of `author.md` as the assessor's bundle was written: its committed blob.
const BUNDLED: &str = "bundled.json"; // PROCESS: NONE - the record's name

// `author.md`'s committed blob, and the one the assessor's bundle recorded (none before that bundle).
fn author_blobs(root: &Path, run: &Run) -> (String, Option<String>) {
    let now = git(root, &["rev-parse", &format!("HEAD:{}/author.md", run.rel)]).unwrap_or_default();
    let then = std::fs::read_to_string(run.dir.join(BUNDLED))
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| v.get("author_md")?.as_str().map(str::to_owned));
    (now, then)
}

// The refusal of an `author.md` changed since the assessor's bundle: the assessor judged without seeing it, so a copy amended after
// would make the comparison the author's second look, not two first ones. Putting it back mends nothing: the amend stays in the
// run's history, which the close reads.
fn amended(ident: &str, run: &Run) -> String {
    format!(
        "{rel}/author.md changed since the assessor's bundle was written - the author's copy is judged as it stood then (spec SC-016), \
         and this run cannot close: start another run, make self-assessment-start IDENT={ident} on a later day",
        rel = run.rel,
    )
}

// PROCESS: DECISION_SELF_ASSESSED.author_first_assessor_blind
// Refuses a run unless `bundled.json` is committed, the commit that wrote it left `author.md` alone, and no commit after it changed
// either. WHY: `bundled.json` sits beside `author.md` in the author's own tree, so an author who saw `assessor.md` could rewrite both
// and match them; only git's history shows the amend.
fn unchanged_since_record(root: &Path, ident: &str, run: &Run) -> Result<(), String> {
    let record = format!("{}/{BUNDLED}", run.rel);
    let author = format!("{}/author.md", run.rel);
    if !committed(root, &record) {
        return Err(format!(
            "{record} is not committed as the assessor's bundle committed it (spec SC-016): put it back, git checkout -- {record}, \
             or start another run, make self-assessment-start IDENT={ident} on a later day"
        ));
    }
    let writes = git(
        root,
        &[
            "log",
            "--full-history",
            "--reverse",
            "--format=%H",
            "--",
            &record,
        ],
    )
    .unwrap_or_default();
    let wrote = writes.lines().next().unwrap_or_default();
    let short = &wrote[..wrote.len().min(10)];
    let refuse = |when: String| {
        format!(
            "{author} or {record} changed in {when} (spec SC-016): the record no longer shows the assessor judged blind - \
             start another run, make self-assessment-start IDENT={ident} on a later day",
        )
    };
    let same = git(
        root,
        &[
            "diff-tree",
            "--root",
            "--no-commit-id",
            "--name-only",
            "-r",
            wrote,
            "--",
            &author,
        ],
    )
    .unwrap_or_default();
    if !same.is_empty() {
        return Err(refuse(format!("the commit that wrote the record, {short}")));
    }
    let after = git(
        root,
        &[
            "log",
            "--full-history",
            "--format=%h",
            &format!("{wrote}..HEAD"),
            "--",
            &record,
            &author,
        ],
    )
    .unwrap_or_default();
    if after.is_empty() {
        return Ok(());
    }
    Err(refuse(format!(
        "a commit after the one that wrote the record, {short}: {}",
        after.lines().collect::<Vec<_>>().join(", ")
    )))
}

// A filled copy's completeness problems, `make self-assessment-check`'s, the copy missing named.
fn complete(run: &Run, file: &str) -> Result<String, String> {
    let at = format!("{}/{file}", run.rel);
    let Ok(text) = std::fs::read_to_string(run.dir.join(file)) else {
        return Err(format!(
            "{} has no {file} - {at} is written first",
            run.date
        ));
    };
    let problems = reply(&text).problems;
    if problems.is_empty() {
        return Ok(text);
    }
    Err(format!(
        "{at} fails make self-assessment-check FILE={at}:\n  {}",
        problems.join("\n  ")
    ))
}

// `make self-assessment-start IDENT=`: the run of `date` made, the checklist copied into `author.md` for the author to fill.
pub(super) fn start(root: &Path, ident: &str, date: &str) -> Result<String, String> {
    let dir = ident_dir(root, ident)?;
    let Ok(checklist) = std::fs::read_to_string(dir.join("self-assessment.md")) else {
        return Err(format!("{DIR}/{ident}/ holds no self-assessment.md - a run fills its checklist (docs/process/process-idents.md)"));
    };
    let rel = format!("{DIR}/{ident}/assessments/{date}");
    let run = dir.join("assessments").join(date);
    if run.exists() {
        return Err(format!(
            "{rel}/ already stands - a run a day; DATE={date} names it to the bundle and the close"
        ));
    }
    std::fs::create_dir_all(&run)
        .and_then(|()| std::fs::write(run.join("author.md"), checklist))
        .map_err(|e| format!("{rel}/author.md cannot be written: {e}"))?;
    Ok(format!(
        "self-assessment-start: {rel}/author.md - the author fills it (each item a verdict and what backs it), then \
         make self-assessment-check FILE={rel}/author.md and commits it; next make self-assessment-bundle IDENT={ident} ROLE=measurer\n"
    ))
}

// Where a bundle goes with no `OUT=`: under the git common directory, outside every tree.
fn default_out(root: &Path, ident: &str, run: &Run, role: Role) -> Result<PathBuf, String> {
    let common = git(
        root,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    )
    .ok_or_else(|| format!("{} is in no git repository", root.display()))?;
    // PROCESS: NONE - where a bundle is written
    let out = PathBuf::from(common)
        .join("karo-self-assessment")
        .join(format!("{ident}-{}-{}", run.date, role.word()));
    let _ = std::fs::remove_dir_all(&out);
    Ok(out)
}

// PROCESS: DECISION_SELF_ASSESSED.measurer_apart_from_assessor
// The items the assessor left NEEDS-MEASUREMENT, by their words; none where there is no `assessor.md`.
fn returned(run: &Run) -> Vec<String> {
    let text = std::fs::read_to_string(run.dir.join("assessor.md")).unwrap_or_default();
    reply(&text)
        .answers
        .into_iter()
        .filter(|a| a.verdict == Some("NEEDS-MEASUREMENT"))
        .map(|a| a.title)
        .collect()
}

// PROCESS: MEASURING_DESCRIBED_ONCE.bundles_name_it
// How each measurement is taken and its known limits, named in both bundles by its path, not its text.
const MEASUREMENT_DOC: &str = "docs/process/measurement.md";
// Its parts, split by its headings to stay within the size bar for a document: both bundles name them beside its head.
const MEASUREMENT_PARTS: &str = "docs/process/measurement/part-N.md";

// PROCESS: DECISION_SELF_ASSESSED.measurer_apart_from_assessor
// The measurer's bundle: the recorded commands and each item's evidence requirement - no value, no verdict.
fn measurer(ident: &str, dir: &Path, run: &Run) -> String {
    let checklist = std::fs::read_to_string(dir.join("self-assessment.md")).unwrap_or_default();
    let commands: Vec<String> = std::fs::read_to_string(dir.join("measurements.jsonl"))
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .filter_map(|v| {
            let command = v.get("command")?.as_str()?;
            let date = v.get("date").and_then(|d| d.as_str()).unwrap_or("undated");
            Some(format!("- `{command}` (recorded {date})"))
        })
        .collect();
    let back = returned(run);
    let items: Vec<String> = read(&checklist)
        .items
        .into_iter()
        .filter(|i| back.is_empty() || back.contains(&i.title))
        .map(|i| {
            let needs = i
                .fields
                .iter()
                .find(|f| f.key == "evidence")
                .map_or("", |f| f.value.as_str());
            format!("- {}\n  evidence: {needs}", i.title)
        })
        .collect();
    let which = if back.is_empty() {
        "## The evidence each item needs".to_owned()
    } else {
        "## The items returned to be measured, and the evidence each needs".to_owned()
    };
    let commands = if commands.is_empty() {
        "- none recorded: measure by what each item's evidence names".to_owned()
    } else {
        commands.join("\n")
    };
    format!(
        "# {ident}: the measurer's bundle, run {date}\n\n\
         You are the measurer (spec FR-026). Run each recorded command below, and what else each item's evidence names, \
         read-only. Write each figure with its method - the command run and its output - to {rel}/figures.md, adding to it \
         and keeping the figures already there. Rule on nothing: what a figure means is the assessor's. How each measurement is \
         taken, and its known limits: {MEASUREMENT_DOC} and its parts, {MEASUREMENT_PARTS}.\n\n\
         ## The recorded measurement commands\n\n{commands}\n\n{which}\n\n{}\n",
        items.join("\n"),
        date = run.date,
        rel = run.rel,
    )
}

// PROCESS: DECISION_SELF_ASSESSED.measurer_apart_from_assessor, DECISION_SELF_ASSESSED.author_first_assessor_blind
// The assessor's bundle, refused until `author.md` is committed and complete and `figures.md` is written.
fn assessor(root: &Path, ident: &str, dir: &Path, run: &Run, out: &Path) -> Result<(), String> {
    let author = format!("{}/author.md", run.rel);
    if !committed(root, &author) {
        return Err(format!("{author} is not committed - the author's copy is recorded before the assessor sees the checklist (spec FR-023): fill it, make self-assessment-check FILE={author}, commit it"));
    }
    complete(run, "author.md")?;
    let Ok(figures) = std::fs::read_to_string(run.dir.join("figures.md")) else {
        return Err(format!("{} has no figures.md - the assessor rules on the measurer's figures alone: make self-assessment-bundle IDENT={ident} ROLE=measurer DATE={}", run.rel, run.date));
    };
    let (now, then) = author_blobs(root, run);
    if let Some(then) = &then {
        if *then != now {
            return Err(amended(ident, run));
        }
    }
    let write = |rel: &Path, text: &str| {
        let path = out.join(rel);
        std::fs::create_dir_all(path.parent().unwrap_or(out))
            .and_then(|()| std::fs::write(&path, text))
            .map_err(|e| format!("{} cannot be written: {e}", path.display()))
    };
    write(Path::new("figures.md"), &figures)?;
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_file() {
            let text = std::fs::read_to_string(&path).unwrap_or_default();
            write(&Path::new("ident").join(entry.file_name()), &text)?;
            if entry.file_name() == "self-assessment.md" {
                write(Path::new("checklist.md"), &text)?;
            }
        }
    }
    write(Path::new("bundle.md"), &format!(
        "# {ident}: the assessor's bundle, run {date}\n\n\
         You are the assessor (spec FR-023, FR-026). Fill a copy of checklist.md as {rel}/assessor.md: each item one verdict - \
         MET with its evidence, NOT MET with its short, N/A with its why, or NEEDS-MEASUREMENT - ruled on figures.md alone. \
         Never measure again: where the figures do not settle an item, its verdict is NEEDS-MEASUREMENT and it goes back to the \
         measurer. Answer the open question, `{QUESTION}`, under its heading; each answer is a proposed item. ident/ holds the \
         decision's directory. Judge a MEASURED value or a figure knowing how {MEASUREMENT_DOC} (and its parts, {MEASUREMENT_PARTS}) says it was measured, its \
         known limits included. Then make self-assessment-check FILE={rel}/assessor.md and make self-assessment-close IDENT={ident} \
         DATE={date}.\n",
        date = run.date,
        rel = run.rel,
    ))?;
    // Recorded once the bundle is written, so a record always means the assessor was handed one.
    if then.is_none() {
        std::fs::write(
            run.dir.join(BUNDLED),
            format!("{}\n", serde_json::json!({ "author_md": now })),
        )
        .map_err(|e| format!("{}/{BUNDLED} cannot be written: {e}", run.rel))?;
        commit_record(root, ident, run)?;
    }
    Ok(())
}

// PROCESS: DECISION_SELF_ASSESSED.author_first_assessor_blind
// `bundled.json` committed alone as it is written: the record's commit comes before the assessor is dispatched, so no author can
// amend `author.md`, commit it and rewrite the record to match before the record's first commit - a history the close could not
// tell from an honest one. A record that cannot be committed is taken back, so the next bundle writes it again.
fn commit_record(root: &Path, ident: &str, run: &Run) -> Result<(), String> {
    let record = format!("{}/{BUNDLED}", run.rel);
    let message = format!(
        "self-assessment: {ident} run {}'s record of author.md, written with the assessor's bundle (spec SC-016)",
        run.date
    );
    let done = git(root, &["add", "--", &record]).is_some()
        && git(
            root,
            &["commit", "-q", "--only", "-m", &message, "--", &record],
        )
        .is_some();
    if done {
        return Ok(());
    }
    let _ = git(root, &["reset", "-q", "--", &record]);
    let _ = std::fs::remove_file(run.dir.join(BUNDLED));
    Err(format!(
        "{record} cannot be committed - the record is committed as the assessor's bundle writes it (spec SC-016): clear what holds \
         git's commit (git -C {} status), then make self-assessment-bundle IDENT={ident} ROLE=assessor DATE={}",
        root.display(),
        run.date
    ))
}

// `make self-assessment-bundle IDENT= ROLE=`: the role's bundle of the run of `date` (else the latest), in `out` or under the git
// common directory.
pub(super) fn bundle(
    root: &Path,
    ident: &str,
    role: Role,
    date: Option<&str>,
    out: Option<&Path>,
) -> Result<String, String> {
    let run = run_of(root, ident, date)?;
    let dir = root.join(DIR).join(ident);
    let out = match out {
        Some(o) => o.to_path_buf(),
        None => default_out(root, ident, &run, role)?,
    };
    match role {
        Role::Measurer => {
            let text = measurer(ident, &dir, &run);
            std::fs::create_dir_all(&out)
                .and_then(|()| std::fs::write(out.join("bundle.md"), text))
                .map_err(|e| format!("{} cannot be written: {e}", out.display()))?;
        }
        Role::Assessor => assessor(root, ident, &dir, &run, &out)?,
    }
    let first = match role {
        Role::Measurer => String::new(),
        Role::Assessor => format!("{}/{BUNDLED} committed - ", run.rel),
    };
    Ok(format!(
        "self-assessment-bundle: the {}'s bundle of {}: {} - {first}dispatch the {} on it\n",
        role.word(),
        run.rel,
        out.join("bundle.md").display(),
        role.word()
    ))
}

// The answers written under the open question, one for each list item or paragraph; an answer of "none" or "nothing" is dropped.
fn open_answers(text: &str) -> Vec<String> {
    let Some(at) = read(text).question else {
        return Vec::new();
    };
    let mut answers: Vec<String> = Vec::new();
    let mut fresh = true;
    for line in text.lines().skip(at) {
        if line.starts_with('#') {
            break;
        }
        let t = line.trim();
        if t.is_empty() || t.starts_with("<!--") {
            fresh = true;
            continue;
        }
        let bullet = ["- [ ] ", "- [x] ", "- ", "* "]
            .iter()
            .find_map(|p| t.strip_prefix(p));
        match (bullet, answers.last_mut()) {
            (None, Some(last)) if !fresh => {
                last.push(' ');
                last.push_str(t);
            }
            _ => answers.push(bullet.unwrap_or(t).trim().to_owned()),
        }
        fresh = false;
    }
    answers.retain(|a| !NOTHING.contains(&a.trim_end_matches('.').to_lowercase().as_str()));
    answers
}

// PROCESS: DECISION_SELF_ASSESSED.author_first_assessor_blind, DECISION_SELF_ASSESSED.measurer_apart_from_assessor
// `make self-assessment-close IDENT=`: each item the two copies' verdicts differ on and each open-question answer a line of
// `findings.jsonl`; held while the assessor leaves an item NEEDS-MEASUREMENT.
pub(super) fn close(root: &Path, ident: &str, date: Option<&str>) -> Result<String, String> {
    let run = run_of(root, ident, date)?;
    // a seeded run's close records whether the assessor found the planted flaw, never a finding of the decision
    if seed::seeded(root, ident, &run.date) {
        return seed::close(root, ident, &run, &karo_gate_core::record::bundle::today());
    }
    let author_at = format!("{}/author.md", run.rel);
    if !committed(root, &author_at) {
        return Err(format!(
            "{author_at} is not committed - the author's copy is recorded first (spec FR-023)"
        ));
    }
    let (now, then) = author_blobs(root, &run);
    match then {
        None => {
            return Err(format!(
                "{} holds no {BUNDLED}: no assessor's bundle is recorded, so nothing shows the assessor judged blind - \
                 make self-assessment-bundle IDENT={ident} ROLE=assessor DATE={}",
                run.rel, run.date
            ))
        }
        Some(then) if then != now => return Err(amended(ident, &run)),
        Some(_) => {}
    }
    unchanged_since_record(root, ident, &run)?;
    // a close writes findings.jsonl whole, so once a dispute has begun on it its rounds would be lost
    if dispute::begun(&run) {
        return Err(format!("{}/findings.jsonl holds a dispute's rounds - its findings stand as closed; start another run to close again", run.rel));
    }
    let author = complete(&run, "author.md")?;
    let assessor = complete(&run, "assessor.md")?;
    let back = returned(&run);
    if !back.is_empty() {
        return Err(format!(
            "{} item(s) stand NEEDS-MEASUREMENT in {}/assessor.md - each goes back to the measurer before the run closes (spec SC-019): {}; \
             make self-assessment-bundle IDENT={ident} ROLE=measurer DATE={}",
            back.len(),
            run.rel,
            back.iter().map(|t| format!("\"{t}\"")).collect::<Vec<_>>().join(", "),
            run.date
        ));
    }
    let mine = reply(&author).answers;
    let theirs = reply(&assessor).answers;
    let verdict = |list: &[super::Answer], title: &str| {
        list.iter()
            .find(|a| a.title == title)
            .and_then(|a| a.verdict)
    };
    let mut lines = Vec::new();
    let mut titles: Vec<&str> = mine.iter().map(|a| a.title.as_str()).collect();
    titles.extend(
        theirs
            .iter()
            .map(|a| a.title.as_str())
            .filter(|t| !mine.iter().any(|a| a.title == *t)),
    );
    for title in &titles {
        let (a, b) = (verdict(&mine, title), verdict(&theirs, title));
        if a != b {
            lines.push(
                serde_json::json!({"kind": "differs", "item": title, "author": a, "assessor": b}),
            );
        }
    }
    let differ = lines.len();
    for (by, text) in [("author", &author), ("assessor", &assessor)] {
        for item in open_answers(text) {
            lines.push(serde_json::json!({"kind": "proposed", "by": by, "item": item}));
        }
    }
    let body: String = lines
        .iter()
        .flat_map(|l| [l.to_string(), "\n".to_owned()])
        .collect();
    std::fs::write(run.dir.join("findings.jsonl"), body)
        .map_err(|e| format!("{}/findings.jsonl cannot be written: {e}", run.rel))?;
    Ok(format!(
        "self-assessment-close: {}: {} item(s), {differ} differ, {} proposed; {}/findings.jsonl written - commit the run\n",
        run.rel,
        titles.len(),
        lines.len() - differ,
        run.rel
    ))
}

const USAGE: &str = "usage: karo-gate check process-self-assessment --start <IDENT> <ROOT> [--date <YYYY-MM-DD>]\n       \
                     karo-gate check process-self-assessment --bundle <IDENT> measurer|assessor <ROOT> [--date <run>] [--out <dir>]\n       \
                     karo-gate check process-self-assessment --close <IDENT> <ROOT> [--date <run>]\n";

// `check process-self-assessment --start | --bundle | --close ...`.
pub(super) fn cli(args: &[String]) -> super::Outcome {
    let mut words: Vec<&str> = Vec::new();
    let (mut date, mut out) = (None, None);
    let mut rest = args[1..].iter();
    while let Some(a) = rest.next() {
        match a.as_str() {
            "--date" => date = rest.next().map(String::as_str),
            "--out" => out = rest.next().map(PathBuf::from),
            _ if a.starts_with("--") => return super::Outcome::usage(USAGE),
            _ => words.push(a),
        }
    }
    let done = match (args[0].as_str(), &words[..]) {
        ("--start", &[ident, root]) => start(
            Path::new(root),
            ident,
            &date.map_or_else(karo_gate_core::record::bundle::today, str::to_owned),
        ),
        ("--bundle", &[ident, role, root]) => {
            let Some(role) = Role::parse(role) else {
                return super::Outcome::usage(USAGE);
            };
            bundle(Path::new(root), ident, role, date, out.as_deref())
        }
        ("--close", &[ident, root]) => close(Path::new(root), ident, date),
        _ => return super::Outcome::usage(USAGE),
    };
    match done {
        Ok(said) => super::Outcome::out(said),
        Err(why) => super::Outcome::refuse(format!("check-process-self-assessment: {why}\n")),
    }
}

#[cfg(test)]
mod tests;
