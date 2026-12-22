// `make procedure-close F=<feature> T=<task> FORMAT=<verdict file> TRIAGE=<claims-triaged reply>` (485 T04,
// plan D6): a procedure task's close-out recorded as the plan review's verdict is - its row in the feature's `plan-review.json`,
// `"as": "procedure"`, CLEAR, its evidence paths beside - after each piece of evidence is checked. A refusal names the evidence
// missing and writes nothing; there is no escape, as `reviewer_records` has none.
//
// Each piece read in the form its writer gives it (485 T04's closing half): FORMAT, the process-format agent's reply counting 0
// findings for the ident with none BROKEN, on the newest of the ident's bundles that is a run ([`Runs`]: a verdict names it or an agent was sent on it, 495 T21; the stopping rule's last) - or, a third run or later,
// every finding new ground, fixed with no further run (`new_ground_fixed`, 485 T13) - or a round arbiter's reply on the format trigger, any ruling (485 T29); TRIAGE, the claims-triage
// reply naming a claim of the ident, or `NONE` saved beside its bundle's `triage.json` showing one, or any reply beside a `triage.json` naming one `checked` (owed nothing, 485 T20 - a triage owing nothing writes that `NONE` itself) or `cited` with none of its claims a unit owed a triage (485 T21); and the diffs of the commits carrying the task held to the opening check's scope ([`scope`]).
// A round arbiter's accept of the close-out (`RULED=<trigger>`, 485 T31: 485 T24's ask:t24-procedure-close) waives the scope
// refusals of the files its `what` names by path, recorded in the row as `ruled` and `waived`; the format and triage stand.
// No decision quiz is asked (485 T130, the GM 2026-12-16: "presumably we don't need the quiz going forward"): it was the trials'
// check, 8.7% of five close-outs' cost; `make decision-quiz` stays for a hand run.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK`

use std::path::{Path, PathBuf};

use serde_json::{json, Map, Value};

use l7r_records::procedure::close_out;

use super::super::status::RECORD;
use super::AS;

// A round arbiter's rulings on an ask (`.claude/agents/round-arbiter.md`'s reply; the `arbiter` crate's `RULINGS`): on the format
// trigger each binds as the process-format verdict (`docs/process/process-format.md`'s `old_text_to_arbiter`, 485 T29); an
// hour's `change-route` is none of them.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.reviewer_records`
const RULINGS: [&str; 3] = ["continue", "accept", "process-fault"];

// The process-format runs' directory under the git common directory, `<UTC>/<IDENT>.md` a bundle.
const RUNS: &str = "l7r-process-format";

// Where the close-out cycle saves each run's reply (`.claude/workflows/close-out.js`, 485 T94).
const CLOSE_OUT: &str = "l7r-close-out";

// The evidence `make procedure-close` is given, each a path.
pub(super) struct Evidence<'a> {
    pub format: &'a str,
    pub triage: &'a str,
}

// The one ident a task line names in backticks: an upper-case word of letters, digits and underscores (plan D4).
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

// Whether the process-format verdict `text` passes for `ident` as the last of the stopping rule's runs, read under `root` (its git
// common directory's `l7r-process-format/<UTC>/` the bundles): a round arbiter's reply recorded on the ident's format trigger
// ([`format_ruled`], 485 T79), whatever its ruling ([`RULINGS`], `{"ruling": "continue", ...}`, `.claude/agents/round-arbiter.md`'s reply), as the stopping rule binds it (485 T29:
// ask:gpf-format-run3's `continue` was refused, holding 485 T24's finished close-out), or the agent's reply (`.claude/agents/process-format.md`'s "Your reply") on
// the newest bundle written for the ident whose second line counts `0 finding(s)` for the ident with no rule ruled BROKEN - or,
// on a run no other follows ([`last_run`]), whose every finding is new ground ([`new_ground`]), fixed with no further run
// (`docs/process/process-format.md`'s `new_ground_fixed`, 485 T13). None passes; the refusal's text otherwise.
fn format_refusal(root: &Path, ident: &str, text: &str) -> Option<String> {
    let common = &l7r_check_rounds::checks::common_dir(root);
    if let Some(reply) = serde_json::from_str::<Value>(text)
        .ok()
        .filter(|v| RULINGS.iter().any(|r| v["ruling"] == *r))
    {
        return (!format_ruled(root, ident, &reply)).then(|| format!("is a ruling recorded on no format trigger of {ident} - give the round arbiter's reply to the one make arbiter-ask SUBJECT={ident}-format, as recorded in arbiter.jsonl (old_text_to_arbiter)"));
    }
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let Runs { named, all } = Runs::of(common, ident, text);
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
    let old: Vec<String> = findings(text)
        .into_iter()
        .filter(|f| !new_ground(&seen, f))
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

// The process-format runs of an ident under a git common directory, and the one a verdict was given on. A bundle is a run only where
// a verdict names it or an agent was sent on it (495 T21). WHY: `make process-format-bundle` with no IDENTS wrote 30 bundles,
// and the one of them no agent was sent on stood as 490 T92's newest, hiding the verdict of its run 3.
struct Runs {
    // The run the verdict's `BUNDLE:` line names.
    named: Option<String>,
    // Each run directory (its UTC time) of a bundle of the ident that is a run, oldest first.
    all: Vec<String>,
}

impl Runs {
    fn of(common: &Path, ident: &str, text: &str) -> Self {
        let home = std::env::var("HOME").unwrap_or_default();
        Self::read(
            common,
            &Path::new(&home).join(".claude/projects"),
            ident,
            text,
        )
    }

    // [`Runs::of`], the sessions' transcripts under `projects`.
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
        // the transcripts are read only where some bundle has no verdict
        if all.iter().any(|r| !judged.contains(r)) {
            let prompts = prompts(projects);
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
// `workflows/<run>/`): its `.meta.json` names its type, its transcript's first record its prompt.
fn prompts(projects: &Path) -> Vec<String> {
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
        .filter(|p| {
            let meta = std::fs::read_to_string(p).unwrap_or_default();
            let meta: Value = serde_json::from_str(&meta).unwrap_or_default();
            meta["agentType"] == "process-format"
        })
        .map(|p| {
            l7r_lane::builder_brief::live::prompt(&p.with_extension("").with_extension("jsonl"))
        })
        .collect()
}

// The runs of `all` before the one `named`; none where none is named.
fn earlier<'a>(all: &'a [String], named: Option<&str>) -> Vec<&'a str> {
    all.iter()
        .map(String::as_str)
        .filter(|r| named.is_some_and(|n| *r < n))
        .collect()
}

// Whether the run `named` is one no other follows: a third run or later (two of `earlier`), or a run whose bundle carries a
// previous verdict counting no finding - a close-out's closing run (`closing_run`, 495 T22), which follows a run that passed and
// so may be the ident's second.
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

// What a run saw: its bundle's text, and the ident's files kept beside it, `{path: text}` (`<IDENT>.files.json`, 490 T68), Null
// for a bundle written before them. WHY: a later run's bundle holds a changed file in its diff alone, so text round 1's fix wrote
// and run 2 judged was in no `### <file>` section and passed as new ground.
struct Seen {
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
                bundle: std::fs::read_to_string(path).ok()?,
                kept: serde_json::from_str(&kept.unwrap_or_default()).unwrap_or_default(),
            })
        })
        .collect()
}

// The run and the files found at fault of a process-format reply `text` on `ident` that ends the stopping rule by
// `new_ground_fixed` (490 T51): on the ident's newest bundle under `common`, a run no other follows ([`last_run`]), counting findings, every one
// new ground ([`new_ground`]) - the class [`format_refusal`] passes; None otherwise. Whether the fix stands is the caller's.
#[must_use]
pub fn new_ground_run(common: &Path, ident: &str, text: &str) -> Option<(String, Vec<String>)> {
    let Runs { named, all } = Runs::of(common, ident, text);
    let named = named.filter(|n| all.last() == Some(n))?;
    let counted = format!("process-format: {ident} - ");
    let earlier = earlier(&all, Some(&named));
    let found = findings(text);
    if !last_run(common, ident, Some(&named), &earlier)
        || found.is_empty()
        || !text.lines().any(|l| l.starts_with(&counted))
    {
        return None;
    }
    let seen = bundles(common, ident, &earlier);
    let files = found
        .iter()
        .map(|f| f.0.filter(|_| new_ground(&seen, f)).map(str::to_owned))
        .collect::<Option<Vec<_>>>()?;
    Some((named, files))
}

// Whether the round arbiter's `reply` is recorded on `ident`'s format trigger (485 T79): a row of some feature's `arbiter.jsonl`
// under `root` (the home tree's with the tree's own, `l7r_check_rounds::checks::arbiter::rulings_at`) with its ruling and `why`, whose
// trigger is an ask whose id says `format` and names the ident as a whole word in its id or its `asked` (`make arbiter-ask
// SUBJECT=<IDENT>-format`, or an earlier ask such as ask:gpf-format-run3 whose `asked` names its ident).
fn format_ruled(root: &Path, ident: &str, reply: &Value) -> bool {
    let text = |v: &Value, k: &str| v[k].as_str().unwrap_or_default().trim().to_owned();
    // every feature's, in either layout (498 T04)
    let dirs = l7r_records::features::feature_dirs(&root.join("specs"));
    dirs.iter()
        .flat_map(|d| l7r_check_rounds::checks::arbiter::rulings_at(root, d))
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

// Whether a finding `(file, words)` is new ground under `third_run_classed`: its words, whitespace collapsed, found in no
// earlier run's text of its file joined to one line (text a fix wrote, or a file new to the bundle). A finding with no
// file or words cannot be classed, so is not; one quoting several passages is new ground only where each is (490 T51, T53: the
// pair read as one string stood in no bundle, so a passage an earlier run saw passed as a fix's).
fn new_ground(seen: &[Seen], (file, words): &(Option<&str>, Option<&str>)) -> bool {
    let (Some(file), Some(words)) = (file, words) else {
        return false;
    };
    let one = |t: &str| t.split_whitespace().collect::<Vec<_>>().join(" ");
    let passages: Vec<String> = JOINED.split(words).map_while(Result::ok).map(one).collect();
    !seen.iter().any(|run| {
        let text = one(&run.text(file));
        passages.iter().any(|p| text.contains(p))
    })
}

// What joins two passages quoted on one `WORDS:` line: the first's closing quote, a comma or semicolon or `and`, the second's
// opening one.
static JOINED: std::sync::LazyLock<fancy_regex::Regex> = std::sync::LazyLock::new(|| {
    super::super::sections::re(r#""\s*(?:[,;]\s*(?:and\s+)?|and\s+)""#)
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

// Why the claims triage's reply `text`, read from `path`, does not stand for `ident`'s claims, none where it does: a `TOUCHES`
// line (`.claude/agents/claims-triage.md`'s "Your reply") whose key names the ident, or the one line `NONE` saved beside its
// bundle's `triage.json` (`make claims-triage KIND=process`'s, its `units` the claims shown), one of whose claims names the ident -
// so a `NONE` of another ident's triage is refused. Either form stands where that `triage.json` names a claim of the ident among
// those `checked`, owed nothing when the triage ran (485 T20: a triage owing nothing writes its own `NONE` and `triage.json`), or
// among those `cited`, every claim it read, with none of the ident's among the `units` it was owed (485 T21: a claim never judged
// is owed process-drift and no triage, so is neither `checked` nor a unit).
fn triage_refusal(path: &Path, text: &str, ident: &str) -> Option<String> {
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
    if text.trim() != "NONE" {
        let touched = text
            .lines()
            .any(|l| l.strip_prefix("TOUCHES ").is_some_and(|k| names(k, ident)));
        return (!touched).then(|| format!("names no claim of {ident} and is not NONE - triage the ident's process claims (make claims-triage KIND=process)"));
    }
    (!shown).then(|| format!("is NONE, but no triage.json beside it shows a claim of {ident} ({}) - save the reply in the triage's bundle directory, the one make claims-triage KIND=process printed", bundle.display()))
}

// Each refusal of `evidence` for a task naming `ident`, read under `root` (a relative path is the tree's).
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.reviewer_records`
pub(super) fn refusals(root: &Path, ident: &str, evidence: &Evidence) -> Vec<String> {
    let read = |p: &str| std::fs::read_to_string(root.join(p)).ok();
    let mut why = Vec::new();
    match read(evidence.format) {
        None => why.push(format!("FORMAT={} reads no file - give the last process-format verdict of the stopping rule's runs", evidence.format)),
        Some(t) => {
            if let Some(w) = format_refusal(root, ident, &t) {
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
            if let Some(w) = triage_refusal(&root.join(evidence.triage), &t, ident) {
                why.push(format!("TRIAGE={} {w}", evidence.triage));
            }
        }
    }
    why
}

// A round arbiter's accept of a close-out's scope (485 T31, `RULED=<trigger>`): its trigger and the text naming what it waives.
struct Waiver {
    trigger: String,
    what: String,
    // The repository's main checkout and its trees directory, as text: a word under either names a path tree-relative (485 T126).
    main: String,
    trees: String,
}

impl Waiver {
    // Whether the ruling names `path`: the path itself, whole, as a word of its `what` - never a bare file name, which would reach
    // a file of that name the ruling never waived (485 T31's plan review: a waiver matches the ruling's file set exactly) - bare or
    // under one of the repository's trees, `<main>/<path>` or `<trees>/<one tree>/<path>` (485 T126: 485 T68's
    // ask:485-T68-scope wrote its paths under `/diagram/.worktrees/coordinator/` and waived nothing).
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

// Whether `text` names task `task` of feature `number` (485 T120: 485 T66's accept wrote `T66's` and `F=485 T=T66`): `task` as a
// whole word, bare or after `<number> ` or `F=<number> T=` - never after another number there, which names another feature's task.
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

// The waiver `trigger` rules for task `<number> <task>`, read from the feature directory `dir`'s rulings (`arbiter.jsonl`, the home
// tree's with the tree's own, `l7r_check_rounds::checks::arbiter::rulings_at`): a ruling of `accept` whose `asked`, `why` or `what`
// names the task ([`names_task`]); the refusal otherwise.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.reviewer_records`
fn waiver(
    root: &Path,
    dir: &Path,
    trigger: &str,
    number: &str,
    task: &str,
) -> Result<Waiver, String> {
    let rulings = l7r_check_rounds::checks::arbiter::rulings_at(root, dir);
    let Some(row) = rulings.get(trigger) else {
        return Err(format!("RULED={trigger} names no ruling in {}'s arbiter.jsonl - give the trigger of the round arbiter's accept of this close-out", dir.display()));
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
    let layout = l7r_base::layout::Layout::of(root);
    let main = layout.as_ref().map_or_else(
        || root.to_path_buf(),
        l7r_base::layout::Layout::main_checkout,
    );
    let trees = layout.map_or_else(|| root.join(l7r_base::layout::WORKTREES), |l| l.trees_dir());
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

// `task`'s line in feature directory `dir`, open or archived (485 T174): a close-out lost from the record is written again after the
// tick archived the line.
fn line_of(dir: &Path, task: &str) -> String {
    let tasks = l7r_records::features::tasks::joined(
        &l7r_records::features::tasks::open_text(dir).unwrap_or_default(),
        &l7r_records::features::tasks::done_text(dir).unwrap_or_default(),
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

// Where a close-out's own steps write beside its conversion's files: its fix rounds' filings, the ledger and its figures (500 T62).
const CLOSE_OUT_WRITES: [&str; 3] = ["specs/", "docs/records/", "docs/process/audits/"];

// What `task` of feature directory `dir`, whose procedure replaces the plan review, changes out of its scope between `revs` (the base
// its hand-in is applied onto and the tree it is about to commit), each refusal as the close-out says it ([`scope::at_hand_in`], 495
// T60). A file a round arbiter's accept of the task names ([`waiver`]) is passed over: a repair handing the ruled work in again has no
// `RULED=` of `make procedure-close` to give here.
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
    let waivers: Vec<Waiver> = l7r_check_rounds::checks::arbiter::rulings_at(root, dir)
        .keys()
        .filter_map(|trigger| waiver(root, dir, trigger, number, task).ok())
        .collect();
    // a close-out (500 T62) changes what its conversion may, and the records its own steps write
    let closes = close_out::closes(&line);
    let waived = |p: &str| {
        waivers.iter().any(|w| w.names(p))
            || closes.is_some() && CLOSE_OUT_WRITES.iter().any(|d| p.starts_with(d))
    };
    // its conversion's feature may be another: this one is then its successor
    let of = closes
        .as_ref()
        .and_then(|(f, t)| Some((super::super::task::resolve(f, root)?, t.clone())));
    let (dir, task) = of.unwrap_or_else(|| (dir.to_owned(), task.to_owned()));
    scope::at_hand_in(root, &dir, revs, (&task, &ident), &waived)
}

// The record at `path`, empty where none reads.
fn record_at(path: &Path) -> Value {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_else(|| json!({}))
}

// `review` written to `path` in the record's own form (485 T174): 3ea992d338's two-space rewrite reformatted all 7,433 lines beside
// the row it added.
fn kept(path: &Path, review: &Value) -> Result<(), String> {
    std::fs::write(path, super::super::pretty(review))
        .map_err(|e| format!("procedure-close: {} not written: {e}\n", path.display()))
}

// The conversion's `row` written for its close-out task `own` too, in the record of the feature that task stands in (500 T62).
fn own_row(root: &Path, own: Option<&(String, String)>, row: Value) -> Result<(), String> {
    let Some((home, own)) = own else {
        return Ok(());
    };
    let dir = super::super::task::resolve(home, root).unwrap_or_default();
    let path = dir.join(RECORD);
    let mut review = record_at(&path);
    review["tasks"][own.as_str()] = row;
    kept(&path, &review)
}

// `l7r-gate plan procedure-close <feature> <task> <format> <triage> [<ruled trigger>]`: (code, what to print).
pub(in super::super) fn run(root: &Path, words: &[String], utc: &str) -> (i32, String) {
    let (feature, task, format, triage, ruled) = match words {
        [f, t, fo, tr] => (f, t, fo, tr, None),
        [f, t, fo, tr, r] => (f, t, fo, tr, Some(r.as_str())),
        _ => return (2, "usage: l7r-gate plan procedure-close <feature> <task> <format> <triage> [<ruled trigger>]\n".to_owned()),
    };
    let Some(dir) = super::super::task::resolve(feature, root) else {
        return (2, format!("procedure-close: no single feature {feature}\n"));
    };
    let found = super::replacing_in(&dir);
    let Some(name) = found.tasks.get(task) else {
        return (2, format!("procedure-close: refused - {task}'s line tags no procedure that replaces the plan review; its plan review is make decide's\n"));
    };
    let Some(ident) = ident_of(&line_of(&dir, task)) else {
        return (2, format!("procedure-close: refused - {task}'s line names no one ident in backticks (plan D4)\n"));
    };
    let evidence = Evidence { format, triage };
    let mut why = refusals(root, &ident, &evidence);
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
    if !why.is_empty() {
        return (1, format!("procedure-close: refused - {task} ({name}) closes out with evidence missing:\n  {}\n", why.join("\n  ")));
    }
    let path = dir.join(RECORD);
    let mut review = recorded(record_at(&path), task, &evidence, utc);
    if let Some(w) = &waiver {
        review["tasks"][task.as_str()]["evidence"]["ruled"] = json!(w.trigger);
        review["tasks"][task.as_str()]["evidence"]["waived"] = json!(spared);
    }
    // 500 T62: its close-out task closes with it, held by every reader on this one record
    let own = close_out::open_task(root, number, task);
    let row = review["tasks"][task.as_str()].clone();
    let written = kept(&path, &review).and_then(|()| own_row(root, own.as_ref(), row));
    if let Err(why) = written {
        return (2, why);
    }
    let with = own.map_or_else(String::new, |(home, own)| {
        format!(", with its close-out task {home} {own}")
    });
    (0, format!("procedure-close: {task}'s close-out ({name}){with} recorded in {} - its tick, push and landing now pass it\n", path.display()))
}

pub(super) mod scope;

#[cfg(test)]
mod tests;
