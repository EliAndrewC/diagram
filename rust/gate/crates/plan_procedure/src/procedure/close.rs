// `make procedure-close F=<feature> T=<task> FORMAT=<verdict file> TRIAGE=<claims-triage reply>` records the close-out of a task
// whose procedure replaces the plan review. Its row in the feature's plan review record (`"as": "procedure"`, CLEAR, the evidence
// paths beside it) then stands where a plan review's verdict would. Each piece of evidence is checked first; a refusal names what
// is missing and writes nothing, and there is no escape from it.
//
// The evidence:
//
// - FORMAT, the last process-format verdict on the ident ([`format_refusal`] says which verdicts pass), or a round arbiter's ruling
//   on the ident's format trigger.
// - TRIAGE, the claims triage's reply, showing that the ident's claims were triaged or owed no triage ([`triage_refusal`]).
// - The diffs of the commits carrying the task, held to the scope the procedure's opening check declared ([`scope`]). A round
//   arbiter's accept of the close-out (`RULED=<trigger>`) waives the scope refusals of the files its `what` names by path, and the
//   row records it as `ruled` and `waived`; it waives nothing of the format or the triage.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK`

use std::path::{Path, PathBuf};

use serde_json::{json, Map, Value};

use karo_records::procedure::close_out;

use karo_gate_plan::plan::{self, PROCEDURE_ROW as AS};
use karo_records::features::review_record;

// A round arbiter's rulings on an ask (`.claude/agents/round-arbiter.md`'s reply; the `arbiter` crate's `RULINGS`). On the format
// trigger each of them binds as the process-format verdict (`old_text_to_arbiter` in `docs/process/process-format.md`).
// `change-route`, a ruling on another kind of trigger, is not one of them.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.reviewer_records`
const RULINGS: [&str; 3] = ["continue", "accept", "process-fault"];

// The process-format runs' directory under the git common directory, `<UTC>/<IDENT>.md` a bundle.
const RUNS: &str = "karo-process-format";

// Where the close-out cycle saves each run's reply (`.claude/workflows/close-out.js`).
const CLOSE_OUT: &str = "karo-close-out";

// The evidence `make procedure-close` is given, each a path.
pub(super) struct Evidence<'a> {
    pub format: &'a str,
    pub triage: &'a str,
}

// The one ident a task line names in backticks: an upper-case word of letters, digits and underscores. None where the line names no
// ident, or several.
#[must_use]
pub fn ident_of(line: &str) -> Option<String> {
    let named: Vec<&str> = line
        .split('`')
        .skip(1)
        .step_by(2)
        .filter(|w| {
            w.len() > 1
                && w.chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
                && w.starts_with(|c: char| c.is_ascii_uppercase())
        })
        .collect();
    match named.as_slice() {
        [one] => Some((*one).to_owned()),
        _ => None,
    }
}

// Why the process-format verdict `text` does not pass for `ident`, none where it does. The ident's bundles are read from the git
// common directory of `root`. Three verdicts pass:
//
// - a round arbiter's reply, whatever its ruling ([`RULINGS`]), that is recorded on the ident's format trigger ([`format_ruled`]);
// - the process-format agent's reply on the ident's newest run, counting `0 finding(s)` with no rule ruled BROKEN;
// - the agent's reply on a newest run that no other follows ([`last_run`]), where every finding is on new ground ([`new_ground`]):
//   such findings are fixed with no further run (`new_ground_fixed` in `docs/process/process-format.md`).
fn format_refusal(root: &Path, projects: &Path, ident: &str, text: &str) -> Option<String> {
    let common = &karo_check_rounds::checks::common_dir(root);
    if let Some(reply) = serde_json::from_str::<Value>(text)
        .ok()
        .filter(|v| RULINGS.iter().any(|r| v["ruling"] == *r))
    {
        return (!format_ruled(root, ident, &reply)).then(|| format!("is a ruling recorded on no format trigger of {ident} - give the round arbiter's reply to the one make arbiter-ask SUBJECT={ident}-format, as recorded in arbiter.jsonl (old_text_to_arbiter)"));
    }
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let Runs { named, all } = Runs::read(common, projects, ident, text);
    let clean = !lines.iter().any(|l| l.ends_with(": BROKEN"))
        && lines.contains(&format!("process-format: {ident} - 0 finding(s)").as_str());
    let earlier = earlier(&all, named.as_deref());
    if !clean && !last_run(common, ident, named.as_deref(), &earlier) {
        return Some(format!("does not pass (its reply counts findings for {ident}, or rules a rule BROKEN) - fix and run process-format again under its stopping rule, or give the round arbiter's ruling on the format trigger"));
    }
    match (&named, all.last()) {
        (Some(n), Some(m)) if n == m => {}
        (n, m) => return Some(format!("is not the verdict on {ident}'s newest process-format bundle (it names run {}, the newest is {}) - give the last run's verdict", n.as_deref().unwrap_or("none"), m.map_or("none", String::as_str))),
    }
    if clean {
        return None;
    }
    let seen = bundles(common, ident, &earlier);
    let judged = bundles(common, ident, named.as_deref().as_slice());
    let old: Vec<String> = findings(text)
        .into_iter()
        .filter(|f| !new_ground(&seen, &judged, f))
        .map(|(at, words)| {
            format!(
                "{} \"{}\"",
                at.unwrap_or("(no AT)"),
                words.unwrap_or("(no WORDS)")
            )
        })
        .collect();
    (!old.is_empty()).then(|| format!("counts findings on text an earlier run saw ({}) - put them to the round arbiter in one make arbiter-ask SUBJECT={ident}-format and give its ruling (old_text_to_arbiter)", old.join("; ")))
}

// The process-format runs of an ident under a git common directory, and the one a verdict was given on. A bundle counts as a run
// only where a verdict names it or an agent was sent on it: `make process-format-bundle` with no IDENTS writes a bundle for many
// idents at once, and one that nobody judged would otherwise stand as the newest and hide the verdict of the real last run.
struct Runs {
    // The run the verdict's `BUNDLE:` line names.
    named: Option<String>,
    // Each run's directory name (its UTC time), oldest first.
    all: Vec<String>,
}

impl Runs {
    // The runs under `common`, the sessions' transcripts under `projects`.
    fn read(common: &Path, projects: &Path, ident: &str, text: &str) -> Self {
        let run = |p: &Path| p.file_name().map(|n| n.to_string_lossy().into_owned());
        let named = bundle_named(text).and_then(|b| b.parent().and_then(run));
        let mut all: Vec<String> = entries(&common.join(RUNS))
            .into_iter()
            .filter(|d| d.join(format!("{ident}.md")).is_file())
            .filter_map(|d| run(&d))
            .collect();
        all.sort();
        let mut judged: Vec<String> = verdicts(common)
            .iter()
            .filter_map(|t| bundle_named(t))
            .filter(|b| b.file_name().is_some_and(|n| *n == *format!("{ident}.md")))
            .filter_map(|b| b.parent().and_then(run))
            .collect();
        judged.extend(named.clone());
        // the transcripts are read only where some bundle has no verdict, and none from before the oldest such bundle: an agent sent
        // on a bundle has its files written after it. A run whose name is no time bounds nothing.
        let unjudged = all.iter().filter(|r| !judged.contains(r));
        let oldest = unjudged
            .map(|r| karo_os::iso::parse(r).unwrap_or(f64::MIN))
            .reduce(f64::min);
        if let Some(oldest) = oldest {
            let prompts = prompts(projects, oldest);
            let sent = |r: &&String| {
                let path = format!("{RUNS}/{r}/{ident}.md");
                prompts.iter().any(|p| p.contains(&path))
            };
            judged.extend(all.iter().filter(sent).cloned().collect::<Vec<_>>());
        }
        all.retain(|r| judged.contains(r));
        Self { named, all }
    }
}

// The paths in directory `dir`, none where it cannot be read.
fn entries(dir: &Path) -> Vec<PathBuf> {
    let listed = std::fs::read_dir(dir).into_iter().flatten().flatten();
    listed.map(|e| e.path()).collect()
}

// The bundle a process-format reply's `BUNDLE:` line names.
fn bundle_named(text: &str) -> Option<&Path> {
    let line = text
        .lines()
        .find_map(|l| l.trim().strip_prefix("BUNDLE: "))?;
    Some(Path::new(line))
}

// The verdicts saved under `common`: each file of the close-out cycle's replies ([`CLOSE_OUT`]), and each `*verdict*` file under
// [`RUNS`], beside the runs or in one (the bundles there name themselves, so are none).
fn verdicts(common: &Path) -> Vec<String> {
    let runs = entries(&common.join(RUNS));
    let beside = runs.iter().flat_map(|d| entries(d)).chain(runs.clone());
    let saved = beside.filter(|p| {
        p.file_name()
            .is_some_and(|n| n.to_string_lossy().contains("verdict"))
    });
    entries(&common.join(CLOSE_OUT))
        .into_iter()
        .chain(saved)
        .filter_map(|p| std::fs::read_to_string(p).ok())
        .collect()
}

// The prompt of each process-format agent under `projects` (`<project>/<session>/subagents/`, a workflow's under its
// `workflows/<run>/`): its `.meta.json` names its type, its transcript's first record its prompt. A `.meta.json` last written before
// `since` is passed over by its file time, unopened: the sessions keep thousands of them (17,769 on 2026-12-24, 526 T45).
fn prompts(projects: &Path, since: f64) -> Vec<String> {
    let sessions = entries(projects).into_iter().flat_map(|p| entries(&p));
    sessions
        .map(|s| s.join("subagents"))
        .flat_map(|dir| {
            let mut dirs = entries(&dir.join("workflows"));
            dirs.push(dir);
            dirs
        })
        .flat_map(|dir| entries(&dir))
        .filter(|p| p.to_string_lossy().ends_with(".meta.json"))
        .filter(|p| !written_before(p, since))
        .filter(|p| {
            let meta = std::fs::read_to_string(p).unwrap_or_default();
            let meta: Value = serde_json::from_str(&meta).unwrap_or_default();
            meta["agentType"] == "process-format"
        })
        .map(|p| {
            karo_lane_facts::builder_brief::live::prompt(
                &p.with_extension("").with_extension("jsonl"),
            )
        })
        .collect()
}

// Whether `path` was last written before `since`, in epoch seconds; not where the file system gives no time.
fn written_before(path: &Path, since: f64) -> bool {
    let modified = std::fs::metadata(path).and_then(|m| m.modified()).ok();
    modified
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .is_some_and(|d| d.as_secs_f64() < since)
}

// The runs of `all` before the one `named`; none where none is named.
fn earlier<'a>(all: &'a [String], named: Option<&str>) -> Vec<&'a str> {
    all.iter()
        .map(String::as_str)
        .filter(|r| named.is_some_and(|n| *r < n))
        .collect()
}

// Whether the run `named` is one no other follows: a third run or later (two of `earlier`), or a close-out's closing run
// (`closing_run` in `docs/process/process-format.md`), known by a previous verdict in its bundle that counts no finding. A closing
// run follows a run that passed, so it may be the ident's second.
fn last_run(common: &Path, ident: &str, named: Option<&str>, earlier: &[&str]) -> bool {
    let follows_a_pass = |run: &str| {
        let path = common.join(RUNS).join(run).join(format!("{ident}.md"));
        let bundle = std::fs::read_to_string(path).unwrap_or_default();
        let passed = format!("process-format: {ident} - 0 finding(s)");
        bundle
            .lines()
            .skip_while(|l| !l.starts_with("## The previous run's verdict ("))
            .skip(1)
            .take_while(|l| !l.starts_with("## "))
            .any(|l| l.trim() == passed)
    };
    earlier.len() >= 2 || named.is_some_and(follows_a_pass)
}

// What a run saw: its bundle's text, and the ident's files kept beside it as `{path: text}` (`<IDENT>.files.json`), Null for a
// bundle written without them. The bundle alone is not enough: a later run's bundle holds a changed file only as a diff, so text
// that an earlier run did judge would be missed there and pass as new ground.
struct Seen {
    // The run's directory name, its UTC time.
    run: String,
    bundle: String,
    kept: Value,
}

impl Seen {
    // The text of `file` as the run saw it, empty where it saw none.
    fn text(&self, file: &str) -> String {
        self.kept[file]
            .as_str()
            .map_or_else(|| section(&self.bundle, file), str::to_owned)
    }
}

// What each of `runs` saw of `ident`.
fn bundles(common: &Path, ident: &str, runs: &[&str]) -> Vec<Seen> {
    runs.iter()
        .filter_map(|r| {
            let path = common.join(RUNS).join(r).join(format!("{ident}.md"));
            let kept = std::fs::read_to_string(path.with_extension("files.json"));
            Some(Seen {
                run: (*r).to_owned(),
                bundle: std::fs::read_to_string(path).ok()?,
                kept: serde_json::from_str(&kept.unwrap_or_default()).unwrap_or_default(),
            })
        })
        .collect()
}

// The run and the files found at fault of a process-format reply `text` that ends the stopping rule by `new_ground_fixed`: the
// reply is on the ident's newest run under `common`, no other run follows it ([`last_run`]), and every one of its findings is on
// new ground. [`format_refusal`] passes the same class; None for any other reply. Whether the findings were fixed is for the caller
// to ask.
//
// The sessions' transcripts are under `projects`, a value because a session keeps thousands of them: a reply that its own words rule
// out, another ident's or one with no finding, is passed over before any is read.
#[must_use]
pub fn new_ground_run(
    common: &Path,
    projects: &Path,
    ident: &str,
    text: &str,
) -> Option<(String, Vec<String>)> {
    let counted = format!("process-format: {ident} - ");
    let found = findings(text);
    if found.is_empty() || !text.lines().any(|l| l.starts_with(&counted)) {
        return None;
    }
    let Runs { named, all } = Runs::read(common, projects, ident, text);
    let named = named.filter(|n| all.last() == Some(n))?;
    let earlier = earlier(&all, Some(&named));
    if !last_run(common, ident, Some(&named), &earlier) {
        return None;
    }
    let seen = bundles(common, ident, &earlier);
    let judged = bundles(common, ident, &[&named]);
    let files = found
        .iter()
        .map(|f| {
            f.0.filter(|_| new_ground(&seen, &judged, f))
                .map(str::to_owned)
        })
        .collect::<Option<Vec<_>>>()?;
    Some((named, files))
}

// Whether the round arbiter's `reply` is recorded on `ident`'s format trigger: some feature's rulings under `root`
// (`karo_check_rounds::checks::arbiter::rulings_at`) hold a row with its ruling and its `why`, on an ask whose id says `format` and
// which names the ident as a whole word, in its id or in its `asked`. `make arbiter-ask SUBJECT=<IDENT>-format` writes the ident
// into the id; other asks name it in `asked` alone.
fn format_ruled(root: &Path, ident: &str, reply: &Value) -> bool {
    let text = |v: &Value, k: &str| v[k].as_str().unwrap_or_default().trim().to_owned();
    // every feature's, open or closed
    let dirs = karo_records::features::feature_dirs(&root.join("specs"));
    dirs.iter()
        .flat_map(|d| karo_check_rounds::checks::arbiter::rulings_at(root, d))
        .any(|(trigger, row)| {
            let on = trigger
                .strip_prefix("ask:")
                .is_some_and(|id| id.contains("format"))
                && (names(&trigger, ident) || names(&text(&row, "asked"), ident));
            on && text(&row, "ruling") == text(reply, "ruling")
                && text(&row, "why") == text(reply, "why")
        })
}

// Each BROKEN block of a process-format reply: its `AT:` file (the line's text before its first `, `) and its `WORDS:` (the
// quotation's inside), either None where the block has none.
pub(super) fn findings(text: &str) -> Vec<(Option<&str>, Option<&str>)> {
    let mut out: Vec<(Option<&str>, Option<&str>)> = Vec::new();
    for line in text.lines().map(str::trim) {
        if line.ends_with(": BROKEN") {
            out.push((None, None));
        } else if let Some(last) = out.last_mut() {
            if let Some(at) = line.strip_prefix("AT: ") {
                last.0 = Some(at.split_once(", ").map_or(at, |(file, _)| file));
            } else if let Some(words) = line.strip_prefix("WORDS: ") {
                last.1 = Some(words.trim_matches('"'));
            }
        }
    }
    out
}

// Whether a finding `(file, words)` is on new ground (`third_run_classed` in `docs/process/process-format.md`): its words stand in
// no earlier run's text of its file, white space collapsed on both sides, so they are text a fix wrote or a file new to the bundle.
// A finding with no file or no words cannot be classed, so it is not new ground. One that quotes several passages is new ground
// only where each of them is: read as one string, the pair would stand in no bundle and always pass. Words that stand whole in the
// run they were `judged` on are one passage whatever quotations it holds: split at those, a line a fix wrote would be refused for a
// phrase it quotes (S1420, 524 T46's closing run).
fn new_ground(seen: &[Seen], judged: &[Seen], finding: &(Option<&str>, Option<&str>)) -> bool {
    matches!(finding, (Some(_), Some(_))) && first_seen(seen, judged, finding).is_none()
}

// The earliest of the runs `seen` whose text of the finding's file holds a passage of its words; None where none does, or where the
// finding has no file or no words.
fn first_seen<'a>(
    seen: &'a [Seen],
    judged: &[Seen],
    (file, words): &(Option<&str>, Option<&str>),
) -> Option<&'a str> {
    let (file, words) = ((*file)?, (*words)?);
    let one = |t: &str| t.split_whitespace().collect::<Vec<_>>().join(" ");
    let whole = one(words);
    let passages: Vec<String> = if judged.iter().any(|r| one(&r.text(file)).contains(&whole)) {
        vec![whole]
    } else {
        JOINED.split(words).map_while(Result::ok).map(one).collect()
    };
    let holds = |run: &&Seen| {
        let text = one(&run.text(file));
        passages.iter().any(|p| text.contains(p))
    };
    seen.iter().find(holds).map(|run| run.run.as_str())
}

// What joins two passages quoted on one `WORDS:` line: the first's closing quote, a comma or semicolon or `and`, the second's
// opening one.
static JOINED: std::sync::LazyLock<fancy_regex::Regex> = std::sync::LazyLock::new(|| {
    karo_text::regex::build(r#""\s*(?:[,;]\s*(?:and\s+)?|and\s+)""#)
        .unwrap_or_else(|e| unreachable!("{e}"))
});

// The fenced text a bundle holds under its `### <file>` heading (`checks::process_idents::review`'s `bundle_text`), empty where
// it holds none.
fn section(bundle: &str, file: &str) -> String {
    let mut lines = bundle
        .lines()
        .skip_while(|l| l.trim() != format!("### {file}"));
    let fence = lines
        .by_ref()
        .skip(1)
        .find(|l| !l.trim().is_empty())
        .unwrap_or_default();
    let fence = fence.chars().take_while(|c| *c == '`').collect::<String>();
    if fence.len() < 3 {
        return String::new();
    }
    lines
        .take_while(|l| l.trim_end() != fence)
        .collect::<Vec<_>>()
        .join("\n")
}

// Whether `word` names `ident` as a whole word (a claim key `<path>::<unit>#<IDENT>[+<IDENT>...]` names each it cites).
fn names(word: &str, ident: &str) -> bool {
    word.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .any(|w| w == ident)
}

// Why the claims triage's reply `text`, read from `path`, does not stand for `ident`'s claims; none where it does. The
// `triage.json` beside the reply (written by `make claims-triage KIND=process`) says which claims the triage read. A reply stands
// in one of these cases:
//
// - that file lists a claim of the ident under `checked`: it was owed nothing when the triage ran;
// - it lists one under `cited`, every claim the triage read, and none under `units`, the claims it was owed: a claim never judged
//   is owed the process-drift agent instead of a triage;
// - `cited` lists claims and none of the ident, whose `ident.json` stands under `root`: nothing cites the decision, as a retired one,
//   so it has no claim to triage;
// - the reply has a `TOUCHES` line (`.claude/agents/claims-triage.md`) whose key names the ident;
// - `units` shows a claim of the ident, and every `TOUCHES` line's key is one of `units`: the reply is that bundle's, and a claim it
//   was shown and does not name is cleared, as `make claims-triaged` records it;
// - the reply is the one line `NONE`, and `units` shows a claim of the ident. Without that last condition the `NONE` of another
//   ident's triage would pass.
fn triage_refusal(root: &Path, path: &Path, text: &str, ident: &str) -> Option<String> {
    let bundle = path.with_file_name("triage.json");
    let beside = std::fs::read_to_string(&bundle)
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .unwrap_or_default();
    let listed = |key: &str| {
        beside[key]
            .as_array()
            .is_some_and(|c| c.iter().filter_map(Value::as_str).any(|k| names(k, ident)))
    };
    let shown = beside["units"]
        .as_object()
        .is_some_and(|u| u.keys().any(|k| names(k, ident)));
    if listed("checked") || (listed("cited") && !shown) {
        return None;
    }
    let uncited = !shown
        && beside["cited"].as_array().is_some_and(|c| !c.is_empty())
        && root
            .join("docs/process")
            .join(ident)
            .join("ident.json")
            .is_file();
    if uncited {
        return None;
    }
    if text.trim() != "NONE" {
        let touched: Vec<&str> = text
            .lines()
            .filter_map(|l| l.strip_prefix("TOUCHES "))
            .filter_map(|l| l.split(" - ").next())
            .map(str::trim)
            .collect();
        if touched.iter().any(|k| names(k, ident)) {
            return None;
        }
        if beside.is_null() {
            return Some(format!("names no claim of {ident}, and no triage.json beside it ({}) shows what the triage read - save the reply in the triage's bundle directory, the one make claims-triage KIND=process printed", bundle.display()));
        }
        let its_own =
            !touched.is_empty() && touched.iter().all(|k| beside["units"].get(*k).is_some());
        return (!(shown && its_own)).then(|| format!("names no claim of {ident} and is not NONE - triage the ident's process claims (make claims-triage KIND=process IDENT={ident})"));
    }
    (!shown).then(|| format!("is NONE, but no triage.json beside it shows a claim of {ident} ({}) - save the reply in the triage's bundle directory, the one make claims-triage KIND=process printed", bundle.display()))
}

// Each refusal of `evidence` for a task naming `ident`; a relative path is read from `root`. The sessions' transcripts are under `projects`,
// a value so that a test never reads the thousands the machine holds.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.reviewer_records`
pub(super) fn refusals(
    root: &Path,
    projects: &Path,
    ident: &str,
    evidence: &Evidence,
) -> Vec<String> {
    let read = |p: &str| std::fs::read_to_string(root.join(p)).ok();
    let mut why = Vec::new();
    match read(evidence.format) {
        None => why.push(format!("FORMAT={} reads no file - give the last process-format verdict of the stopping rule's runs", evidence.format)),
        Some(t) => {
            if let Some(w) = format_refusal(root, projects, ident, &t) {
                why.push(format!("FORMAT={} {w}", evidence.format));
            }
        }
    }
    match read(evidence.triage) {
        None => why.push(format!(
            "TRIAGE={} reads no file - give the claims triage's recorded reply",
            evidence.triage
        )),
        Some(t) => {
            if let Some(w) = triage_refusal(root, &root.join(evidence.triage), &t, ident) {
                why.push(format!("TRIAGE={} {w}", evidence.triage));
            }
        }
    }
    why
}

// A round arbiter's accept of a close-out's scope (`RULED=<trigger>`): its trigger and the text naming what it waives.
struct Waiver {
    trigger: String,
    what: String,
    // The repository's main checkout and its directory of trees, as text: arbiters write absolute paths under either.
    main: String,
    trees: String,
}

impl Waiver {
    // Whether the ruling names `path`: the whole path as a word of its `what`, either relative to the tree or absolute under one of
    // the repository's trees (`<main>/<path>`, `<trees>/<one tree>/<path>`). A bare file name does not count, since it would reach
    // other files of that name, which the ruling never waived.
    fn names(&self, path: &str) -> bool {
        let part = |c: char| c.is_ascii_alphanumeric() || "_-./".contains(c);
        let relative = |w: &str| -> Option<String> {
            if let Some(rest) = w.strip_prefix(&format!("{}/", self.trees)) {
                return rest.split_once('/').map(|(_, rel)| rel.to_owned());
            }
            w.strip_prefix(&format!("{}/", self.main))
                .map(str::to_owned)
        };
        self.what
            .split(|c: char| !part(c))
            .map(|w| w.trim_end_matches('.'))
            .any(|w| w == path || relative(w).as_deref() == Some(path))
    }
}

// Whether `text` names task `task` of feature `number`: the task's id as a whole word, bare or after `<number> ` or `F=<number>
// T=`. After another number in that place it is another feature's task, and does not count.
fn names_task(text: &str, number: &str, task: &str) -> bool {
    let word = |c: char| c.is_ascii_alphanumeric();
    text.match_indices(task).any(|(i, _)| {
        let before = &text[..i];
        if text[i + task.len()..].starts_with(word) || before.ends_with(word) {
            return false;
        }
        let before = before.strip_suffix("T=").unwrap_or(before);
        let before = before.strip_suffix(' ').unwrap_or(before);
        let digits = before.len() - before.trim_end_matches(|c: char| c.is_ascii_digit()).len();
        digits == 0
            || &before[before.len() - digits..] == number
                && !before[..before.len() - digits].ends_with(word)
    })
}

// The waiver that `trigger` rules for task `<number> <task>`, read from the rulings of the feature directory `dir`
// (`karo_check_rounds::checks::arbiter::rulings_at`). Only a ruling of `accept` whose `asked`, `why` or `what` names the task
// ([`names_task`]) is one; anything else gives the refusal.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.reviewer_records`
fn waiver(
    root: &Path,
    dir: &Path,
    trigger: &str,
    number: &str,
    task: &str,
) -> Result<Waiver, String> {
    let rulings = karo_check_rounds::checks::arbiter::rulings_at(root, dir);
    let Some(row) = rulings.get(trigger) else {
        return Err(format!("RULED={trigger} names no ruling in {} - give the trigger of the round arbiter's accept of this close-out", dir.display()));
    };
    let text = |k: &str| row[k].as_str().unwrap_or_default().to_owned();
    let ruling = text("ruling");
    if ruling != "accept" {
        return Err(format!("RULED={trigger}'s ruling is `{ruling}`, not `accept` - only an accept waives a close-out's scope"));
    }
    if !["asked", "why", "what"]
        .iter()
        .any(|k| names_task(&text(k), number, task))
    {
        return Err(format!("RULED={trigger} names no {number} {task} in its asked, why or what ({task}, {number} {task} or F={number} T={task}) - the waiver is the ruled task's alone"));
    }
    let layout = karo_text::layout::Layout::of(root);
    let main = layout.as_ref().map_or_else(
        || root.to_path_buf(),
        karo_text::layout::Layout::main_checkout,
    );
    let trees = layout.map_or_else(
        || root.join(karo_text::layout::WORKTREES),
        |l| l.trees_dir(),
    );
    Ok(Waiver {
        trigger: trigger.to_owned(),
        what: text("what"),
        main: main.display().to_string(),
        trees: trees.display().to_string(),
    })
}

// `review` with `task`'s close-out row written: CLEAR, `as` [`AS`], its evidence and when.
pub(super) fn recorded(mut review: Value, task: &str, evidence: &Evidence, utc: &str) -> Value {
    if !review.is_object() {
        review = Value::Object(Map::new());
    }
    if !review.get("tasks").is_some_and(Value::is_object) {
        review["tasks"] = Value::Object(Map::new());
    }
    review["tasks"][task] = json!({
        "verdict": "CLEAR",
        "as": AS,
        "recorded": utc,
        "evidence": {"format": evidence.format, "triage": evidence.triage},
    });
    review
}

// `task`'s line in feature directory `dir`, open or archived: a row lost from the record has to be written again after the tick has
// archived the line.
fn line_of(dir: &Path, task: &str) -> String {
    let tasks = karo_records::features::tasks::joined(
        &karo_records::features::tasks::open_text(dir).unwrap_or_default(),
        &karo_records::features::tasks::done_text(dir).unwrap_or_default(),
    );
    tasks
        .lines()
        .find(|l| {
            l.trim_start().starts_with(&format!("- [ ] {task} "))
                || l.trim_start().starts_with(&format!("- [x] {task} "))
        })
        .unwrap_or_default()
        .to_owned()
}

// Where a close-out's own steps write beside its conversion's files: the tasks its fix rounds file and its figures. The review ledger
// they write too stands with the tools' logs.
const CLOSE_OUT_WRITES: &[&str] = &[
    "specs/",
    "docs/process/audits/",
    "docs/process/CLOSE_OUT_RUN_BY_SCRIPT/measurements/",
];

// What `task` of feature directory `dir`, whose procedure replaces the plan review, changes outside its scope between `revs` (the
// base its hand-in is applied onto, and the tree it is about to commit), each refusal worded as the close-out words it
// ([`scope::at_hand_in`]). A file that any accept of the task names ([`waiver`]) is passed over: a repair that hands the ruled work
// in again has no `RULED=` to give here.
#[must_use]
pub fn scope_at_hand_in(root: &Path, dir: &Path, revs: (&str, &str), task: &str) -> Vec<String> {
    let line = line_of(dir, task);
    let Some(ident) = ident_of(&line) else {
        return vec![format!(
            "{task}'s line names no one ident in backticks (plan D4)"
        )];
    };
    let feature = dir.file_name().unwrap_or_default().to_string_lossy();
    let number = feature.split('-').next().unwrap_or_default();
    let waivers: Vec<Waiver> = karo_check_rounds::checks::arbiter::rulings_at(root, dir)
        .keys()
        .filter_map(|trigger| waiver(root, dir, trigger, number, task).ok())
        .collect();
    // a close-out task changes what its conversion may, and the records its own steps write
    let closes = close_out::closes(&line);
    let waived = |p: &str| {
        waivers.iter().any(|w| w.names(p))
            || closes.is_some()
                && (CLOSE_OUT_WRITES.iter().any(|d| p.starts_with(d))
                    || karo_text::logs_dir::holds(p))
    };
    // the conversion may stand in another feature, of which this one is then the successor
    let of = closes
        .as_ref()
        .and_then(|(f, _)| plan::resolve_feature(f, root));
    let dir = of.unwrap_or_else(|| dir.to_owned());
    scope::at_hand_in(root, &dir, revs, &ident, &waived)
}

// The review record of feature directory `dir`, empty where none reads.
fn record_of(dir: &Path) -> Value {
    review_record::value(dir).unwrap_or_else(|| json!({}))
}

// `review`, made from `was`, written into the record of `dir`, outside git.
fn kept(dir: &Path, was: &Value, review: &Value) -> Result<(), String> {
    review_record::store(dir, was, review)
        .map_err(|why| format!("procedure-close: not written: {why}\n"))
}

// The conversion's `row` written for its close-out task `own` too, in the record of the feature that task stands in.
fn own_row(root: &Path, own: Option<&(String, String)>, row: Value) -> Result<(), String> {
    let Some((home, own)) = own else {
        return Ok(());
    };
    let dir = plan::resolve_feature(home, root).unwrap_or_default();
    let was = record_of(&dir);
    let mut review = was.clone();
    review["tasks"][own.as_str()] = row;
    kept(&dir, &was, &review)
}

// `karo-gate plan procedure-close <feature> <task> <format> <triage> [<ruled trigger>]`: (code, what to print).
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.reviewer_records`
pub(super) fn run(root: &Path, words: &[String], utc: &str) -> (i32, String) {
    let (feature, task, format, triage, ruled) = match words {
        [f, t, fo, tr] => (f, t, fo, tr, None),
        [f, t, fo, tr, r] => (f, t, fo, tr, Some(r.as_str())),
        _ => return (2, "usage: karo-gate plan procedure-close <feature> <task> <format> <triage> [<ruled trigger>]\n".to_owned()),
    };
    let Some(dir) = plan::resolve_feature(feature, root) else {
        return (2, format!("procedure-close: no single feature {feature}\n"));
    };
    let Some(name) = plan::procedure_of(&dir, task) else {
        return (2, format!("procedure-close: refused - {task}'s line tags no procedure that replaces the plan review; its plan review is make decide's\n"));
    };
    let Some(ident) = ident_of(&line_of(&dir, task)) else {
        return (2, format!("procedure-close: refused - {task}'s line names no one ident in backticks (plan D4)\n"));
    };
    let evidence = Evidence { format, triage };
    let home = std::env::var("HOME").unwrap_or_default();
    let projects = Path::new(&home).join(".claude/projects");
    let mut why = refusals(root, &projects, &ident, &evidence);
    let name_of = dir
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let number = name_of.split('-').next().unwrap_or_default();
    let waiver = match ruled.map(|r| waiver(root, &dir, r, number, task)) {
        Some(Err(w)) => {
            why.push(w);
            None
        }
        Some(Ok(w)) => Some(w),
        None => None,
    };
    let (out, spared) = scope::waived_refusals(root, &dir, task, &ident, &|p| {
        waiver.as_ref().is_some_and(|w| w.names(p))
    });
    why.extend(out);
    // its close-out task closes with it, so that task's own work is asked its scope too, while it can still change
    let own = close_out::open_task(root, number, task);
    why.extend(own.iter().flat_map(|o| held::refusals(root, o)));
    if !why.is_empty() {
        return (1, format!("procedure-close: refused - {task} ({name}) closes out with evidence missing:\n  {}\n", why.join("\n  ")));
    }
    let was = record_of(&dir);
    let mut review = recorded(was.clone(), task, &evidence, utc);
    if let Some(w) = &waiver {
        review["tasks"][task.as_str()]["evidence"]["ruled"] = json!(w.trigger);
        review["tasks"][task.as_str()]["evidence"]["waived"] = json!(spared);
    }
    // the same row is written for its close-out task too, since each task is judged by its own row
    let row = review["tasks"][task.as_str()].clone();
    let written = kept(&dir, &was, &review).and_then(|()| own_row(root, own.as_ref(), row));
    if let Err(why) = written {
        return (2, why);
    }
    let with = own.map_or_else(String::new, |(home, own)| {
        format!(", with its close-out task {home} {own}")
    });
    (0, format!("procedure-close: {task}'s close-out ({name}){with} recorded in {} - its tick, push and landing now pass it\n", review_record::path(&dir).display()))
}

mod held;
pub(super) mod scope;
pub(super) mod sort;

#[cfg(test)]
mod tests;
