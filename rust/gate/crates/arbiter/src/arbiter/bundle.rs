// The round arbiter's bundle: what `round-arbiter` reads to rule on a trigger, built mechanically from the loop's own record and
// copied out of the repository. `l7r-gate arbiter bundle <trigger> [--root DIR] [--out DIR] [--missing-ok REASON] [--evidence "F F"]`,
// `--batch [--triggers "T T"]`, and `--check-ask WHY [--evidence ...]`.

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_check_rounds::checks::arbiter as core;
use l7r_check_rounds::checks::reply;
use l7r_check_rounds::checks::rounds::subject_of_path;
use l7r_check_rounds::checks::{load, state_path, store::load_all};
use l7r_records::features::{review_record, task_view};
use l7r_text::env::Rooted;
use l7r_text::py_text::split;
use serde_json::{Map, Value};

use crate::record::args::{parse_with, Spec};
use crate::record::bundle::earlier::dispatches;
use crate::record::bundle::{
    dashed, default_root, hit, py_path, py_str, pyre, relative, remove_tree, resolve, shown, write,
    Run,
};
use crate::record::repo::{fail, read_text, tree_of, Fail};
use crate::Reply;

pub use l7r_gate_bundle::arbiter::bundle::marks;
mod reviews;
mod sections;

use marks::{last_edits, mark_rounds, reply_in, subject_files, Transcripts};
use reviews::{feature_section, plan_rounds, review_verdicts, spec_rounds, transcripts_base};
use sections::{
    capped_round_cause, claims_section, evidence_section, field, flow_sections, g, red_gate_runs,
    round_counter, text,
};

static PLAN_REVIEW: LazyLock<Regex> =
    LazyLock::new(|| pyre(r"(?i)\bplan(?:'s)? (?:review|round)s?\b|\bplan-delta\b"));
static TRIGGER_FEATURE: LazyLock<Regex> =
    LazyLock::new(|| pyre(r"\|(?:plan:)?(\d+-[a-z0-9][a-z0-9-]*)(?:#|@|$)"));
static MADE_UP: LazyLock<Regex> = LazyLock::new(|| pyre(r"^round-\d+@"));

// Why a bundle cannot be built: a refusal, what the loop's record lacks, or something it reads, writes or runs that failed.
pub enum Stop {
    Value(String),
    Missing(Vec<String>),
    Fail(Fail),
}

impl From<Fail> for Stop {
    fn from(why: Fail) -> Self {
        Self::Fail(why)
    }
}

// (check, subject, files, unit) of a trigger; a reversal caught at an edit names a file and no check.
fn target(root: &Path, trigger: &str, owed: &Value) -> (String, String, Vec<String>, String) {
    let unit = owed
        .get("unit")
        .filter(|u| sections::truthy(Some(u)))
        .map_or_else(|| core::unit_of(trigger), py_str);
    let (mut check, mut subject) = unit
        .split_once('|')
        .map_or((unit.clone(), String::new()), |(c, s)| {
            (c.to_owned(), s.to_owned())
        });
    let mut files = Vec::new();
    if trigger.starts_with("reversal:") && !unit.contains('|') {
        let tgt = if unit.is_empty() {
            let rest = trigger.split_once(':').map_or("", |p| p.1);
            rest.rsplit_once('@').map_or(rest, |p| p.0).to_owned()
        } else {
            unit.clone()
        };
        check = String::new();
        if tgt.starts_with("q:") || tgt.starts_with("modal:") {
            subject = tgt;
        } else {
            let path = py_path(&tgt);
            subject = subject_of_path(&shown(&path));
            let real = std::fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
            files = vec![if path.is_absolute() && real.starts_with(root) {
                relative(&real, root)
            } else {
                shown(&path)
            }];
        }
    }
    (check, subject, files, unit)
}

// What the Rounds section found: its lines, the rounds, the rounds with no reply, the last reply.
struct Rounds {
    lines: Vec<String>,
    kept: Vec<Value>,
    missing: Vec<String>,
    last: String,
}

// One round's lines: its verdict, what owed it, its reply beside the MANIFEST, its findings marked.
fn round_lines(
    out: &Path,
    i: usize,
    v: &Value,
    r: &str,
    marked: &[(String, String)],
    missing: &mut Vec<String>,
) -> Result<Vec<String>, Fail> {
    let c = field(v, "check", "None");
    let verdict = l7r_event_log::guards::event_log_hooks::verdict_of(r);
    let shown_verdict = if verdict.is_empty() {
        "no reply kept"
    } else {
        &verdict
    };
    let mut parts = vec![format!(
        "### Round {i}: {c} ({}; verdict: {shown_verdict})\n",
        field(v, "state", "None")
    )];
    let owed: Vec<String> = v
        .get("owed")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|o| format!("Owed by: {}", py_str(o)))
        .collect();
    if owed.is_empty() {
        parts.push(
            "Owed by: (not recorded - a dispatch before feature 374 kept no occasion)".to_owned(),
        );
    } else {
        parts.extend(owed);
    }
    if r.is_empty() {
        let bundle = v
            .get("manifest")
            .filter(|m| sections::truthy(Some(m)))
            .map_or_else(|| "?".to_owned(), py_str);
        missing.push(format!("round {i} ({c}, bundle {bundle})"));
    } else {
        write(&out.join(format!("round-{i}-{c}.md")), r)?;
        parts.push(format!(
            "The whole reply: `round-{i}-{c}.md` beside this file."
        ));
    }
    if marked.is_empty() {
        let none = if r.is_empty() {
            "- (no reply kept for this round)"
        } else {
            "- (no findings it numbers or bullets - read the whole reply)"
        };
        parts.push(none.to_owned());
    } else {
        parts.extend(marked.iter().map(|(m, f)| format!("- {m}: {f}")));
    }
    parts.push(String::new());
    Ok(parts)
}

// The Rounds section: each dispatch of the check (or of every check, for a reversal) on the subject.
fn rounds_section(
    root: &Path,
    out: &Path,
    check: &str,
    subject: &str,
    trigger: &str,
) -> Result<Rounds, Fail> {
    let state = load_all(
        &state_path(&root.to_string_lossy()).unwrap_or_else(|| PathBuf::from("/nonexistent")),
    );
    let on = |v: &&Value| {
        v.get("subjects")
            .and_then(Value::as_array)
            .is_some_and(|s| s.iter().any(|x| x.as_str() == Some(subject)))
    };
    // a round's reply is read from the transcripts the spec rounds read, in a test its own and never this machine's
    let at = Transcripts::new(&transcripts_base());
    let every: Vec<Value> = dispatches(&state).into_iter().filter(on).cloned().collect();
    let of = |v: &Value| v.get("check").and_then(Value::as_str).map(str::to_owned);
    let rounds: Vec<Value> = every
        .iter()
        .filter(|v| check.is_empty() || of(v).as_deref() == Some(check))
        .cloned()
        .collect();
    let others: Vec<(String, String)> = every
        .iter()
        .filter(|v| !check.is_empty() && of(v).as_deref() != Some(check))
        .flat_map(|v| {
            reply::blocks(&reply_in(v, &at))
                .into_iter()
                .map(|(_, o, n)| (o, n))
        })
        .collect();
    let replies: Vec<String> = rounds.iter().map(|v| reply_in(v, &at)).collect();
    let n = if trigger.starts_with("round:") {
        trigger.rsplit_once('@').map_or("", |p| p.1)
    } else {
        ""
    };
    let mut lines = vec![format!(
        "## Rounds - {} on {subject}\n",
        if check.is_empty() {
            "every check"
        } else {
            check
        }
    )];
    if !n.is_empty() {
        lines.push(format!("The owed round is the counter's round {n}: it counts the dispatches let through on this unit under any feature, a first reading of new notes or of text only other checks' EDITs added not counted, so the list below - every dispatch kept - may run longer.\n"));
    }
    let mut missing = Vec::new();
    for (i, (v, marked)) in rounds
        .iter()
        .zip(mark_rounds(&replies, &others))
        .enumerate()
    {
        lines.extend(round_lines(
            out,
            i + 1,
            v,
            &replies[i],
            &marked,
            &mut missing,
        )?);
    }
    let last = replies
        .iter()
        .rev()
        .find(|r| !r.is_empty())
        .cloned()
        .unwrap_or_default();
    Ok(Rounds {
        lines,
        kept: rounds,
        missing,
        last,
    })
}

// The feature directory a round trigger names, if it exists (`round:spec-fidelity|413-money-tooltip-on-the-record#1@6`).
fn trigger_feature_dir(root: &Path, trigger: &str) -> Option<PathBuf> {
    let c = TRIGGER_FEATURE.captures(trigger).ok().flatten()?;
    // a plan round naming a task that the map moved is read in the feature it moved to
    let number: String = c[1].chars().take_while(char::is_ascii_digit).collect();
    let now = l7r_records::features::moved::feature_in(root, &number, trigger);
    if now != number {
        return core::feature_now(root, &number, trigger);
    }
    let d = l7r_gate_core::spec_dir::dir(root, &c[1]);
    d.is_dir().then_some(d)
}

// The room table's questions, asked of the tree the scripts live in.
fn cohort(tree: &Path, args: &[&str]) -> Reply {
    let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
    crate::cohort::cli(&args, tree)
}

// What the plan review's rounds add, and the plan as the bundle's file.
fn with_plan(
    root: &Path,
    d: &Path,
    task: Option<&str>,
    parts: &mut Vec<String>,
    files: &mut Vec<String>,
) {
    let (plan_parts, plan) = plan_rounds(d, task);
    parts.extend(plan_parts);
    if !files.is_empty() {
        return;
    }
    let of = task.map(|t| t.strip_suffix(review_record::RULE_SUBJECT).unwrap_or(t));
    if let Some((own, _)) = of.and_then(|t| task_view::file_of(d, t)) {
        // the plan of a task that is a file of its own is that file, open or finished
        files.push(relative(&own, root));
    } else if plan.is_file() {
        // plan.md and each rolled-over part it lists, so that the edits shown are those to any part of the plan
        let whole = l7r_records::features::archive::plan_parts::files(d);
        files.extend(whole.iter().map(|f| relative(f, root)));
    }
}

fn ask_parts(
    root: &Path,
    out: &Path,
    owed: &Value,
    evidence: &[String],
    parts: &mut Vec<String>,
) -> Result<(), Fail> {
    let detail = field(owed, "detail", "");
    parts.push(format!("## The question\n\n{detail}\n\nA process question the session would have put to the GM. `continue`: go on as the question proposes; `accept`: it stands as it is (a waiver); `process-fault`: the process is wrong - name the fix as `tooling_fix`. Say in `what` exactly what the session does next.\n"));
    parts.extend(evidence_section(out, evidence)?);
    let tree = tree_of(root);
    if cohort(&tree, &["names-fit", &detail]).code == 0 {
        parts.push(cohort(&tree, &["room-table"]).stdout);
    }
    let mut texts = vec![detail];
    for f in evidence {
        let p = py_path(f);
        if p.is_file() {
            texts.push(read_text(&p)?);
        }
    }
    parts.extend(claims_section(root, &texts)?);
    Ok(())
}

// The spec review's and the ask's own sections, with the plan as a file where they read one.
fn review_parts(
    root: &Path,
    out: &Path,
    (trigger, owed, d): (&str, &Value, Option<&Path>),
    (check, subject): (&str, &str),
    evidence: &[String],
    (parts, files): (&mut Vec<String>, &mut Vec<String>),
) -> Result<(), Fail> {
    if check == "spec-fidelity" && trigger.contains("|plan:") && d.is_some() {
        let task = plan_round_of(trigger).map(|(t, _)| t);
        with_plan(root, d.unwrap_or(root), task, parts, files);
    } else if check == "spec-fidelity" {
        parts.push(format!("## Rounds - the spec review of {subject}\n\nIts rounds are `spec.md`'s Review history (beside this file): each round's verdict and what was applied. Rule as for any round cap: `accept` lets the spec stand as the last round left it (the review gate takes the ruling as its verdict).\n"));
        parts.extend(spec_rounds(out, subject)?);
    }
    if trigger.starts_with("ask:") {
        ask_parts(root, out, owed, evidence, parts)?;
        if let Some(d) = d.filter(|_| hit(&PLAN_REVIEW, &field(owed, "detail", ""))) {
            with_plan(root, d, None, parts, files);
        }
    }
    Ok(())
}

// The subject (a task, or a repair of it) and round number of a plan review's round trigger
// (`round:spec-fidelity|plan:<feature>#<subject>@<n>`), or None.
fn plan_round_of(trigger: &str) -> Option<(&str, u64)> {
    let unit = trigger.strip_prefix("round:spec-fidelity|plan:")?;
    let (subject, n) = unit.split_once('#')?.1.rsplit_once('@')?;
    Some((subject, n.parse().ok()?))
}

// What the tree read lacks of a plan round's record: its task's section written, and the rounds before it, which the review-round
// guard counted in the tree that tripped the cap. Fewer here means that the record is another tree's.
fn plan_gaps(d: &Path, trigger: &str) -> Vec<String> {
    let Some((task, n)) = plan_round_of(trigger) else {
        return Vec::new();
    };
    let mut gaps = Vec::new();
    let plan = l7r_records::features::archive::plan_parts::full(d);
    if crate::plan::unwritten(&plan).contains(task) {
        gaps.push(format!("{task}'s plan section is the unfilled stub"));
    }
    let had = reviews::task_rounds(d, task).len() as u64;
    let before = n.saturating_sub(1);
    if had < before {
        gaps.push(format!(
            "the plan review's record holds {had} of the {before} rounds before round {n} of {task}"
        ));
    }
    gaps
}

// The count behind a plan or spec review's round trigger, or None for any other: the trigger's own number, and for a plan review the
// record's rounds listed above it, more where the review-round guard left some out. The pair guard's count ([`round_counter`]) keeps
// neither review, so it would say 0 beside any trigger.
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.round_capped
fn fidelity_counter(d: Option<&Path>, trigger: &str) -> Option<String> {
    let (unit, n) = trigger
        .strip_prefix("round:spec-fidelity|")?
        .rsplit_once('@')?;
    let before = n.parse::<u64>().ok()?.saturating_sub(1);
    let head = format!("## The round counter\n\nThe trigger is round {n}: the review-round guard counted {before} before it");
    let Some((task, _)) = plan_round_of(trigger) else {
        let pass = unit.rsplit_once('#')?.1;
        return Some(format!("{head} in pass {pass} of the spec review. The list above holds every pass, so it may run longer.\n"));
    };
    let had = reviews::task_rounds(d?, task).len() as u64;
    let more = if had > before {
        "; the guard leaves out those before an arbiter's accept, those that judged another task's section too, and a CLEAR that no review gave"
    } else {
        ""
    };
    Some(format!("{head}. {task}'s record, listed above, holds {had}{more}. A round of the task's unfilled stub is in neither count.\n"))
}

// The MANIFEST's line naming the tree a plan review's trigger was read in, or None for any other trigger.
fn tree_line(root: &Rooted, trigger: &str, owed: &Value) -> Option<String> {
    let plan = trigger.starts_with("round:spec-fidelity|plan:") || text(owed, "review") == "plan";
    let why = if core::plan_tree(root, trigger, owed).is_some() {
        ", the builder's tree that holds the task"
    } else {
        ", where it ran: no builder's tree holds the task"
    };
    plan.then(|| format!("Tree read: {}{why}\n", shown(root)))
}

// What the loop's record lacks for a ruling, each a line the refusal prints.
fn gaps_of(
    root: &Path,
    out: &Path,
    (trigger, check, subject, unit): (&str, &str, &str, &str),
    (rounds, missing, files, diff): (&[Value], &[String], &[String], &str),
    parts: &mut Vec<String>,
) -> Result<Vec<String>, Fail> {
    let mut gaps: Vec<String> = missing
        .iter()
        .map(|m| format!("no reply kept for {m}"))
        .collect();
    if trigger.starts_with("reversal:")
        && rounds.is_empty()
        && l7r_text::py_text::strip(diff).is_empty()
    {
        let what = if !subject.is_empty() {
            subject
        } else if !unit.is_empty() {
            unit
        } else {
            "?"
        };
        let history = if files.is_empty() {
            "?".to_owned()
        } else {
            files.join(", ")
        };
        gaps.push(format!(
            "a reversal with no check rounds on {what} and no history of {history}"
        ));
    }
    if trigger.starts_with("round:") && check != "spec-fidelity" && rounds.is_empty() {
        let earlier = review_verdicts(root, out, subject)?;
        if earlier.is_empty() {
            let (c, s) = (
                if check.is_empty() { "?" } else { check },
                if subject.is_empty() { "?" } else { subject },
            );
            gaps.push(format!("no dispatch of {c} on {s} in the check state - a round trigger with no rounds to rule on"));
        } else {
            parts.extend(earlier);
        }
    }
    Ok(gaps)
}

// The edits between rounds: the last 20 commits touching `files`, then the working tree, as `edits.diff`.
fn edits_part(
    root: &Path,
    out: &Path,
    files: &[String],
    parts: &mut Vec<String>,
) -> Result<String, Fail> {
    if files.is_empty() {
        return Ok(String::new());
    }
    let mut log = vec![
        "log",
        "-p",
        "--format=--- %h %ad %s",
        "--date=iso",
        "-20",
        "--",
    ];
    log.extend(files.iter().map(String::as_str));
    // against HEAD, not the index: a builder's staged edits are edits too
    let mut wt = vec!["diff", "HEAD", "--"];
    wt.extend(files.iter().map(String::as_str));
    let diff = g(root, &log) + &g(root, &wt);
    let text = if diff.is_empty() {
        "(no edits)\n"
    } else {
        &diff
    };
    write(&out.join("edits.diff"), text)?;
    parts.push(format!("## Edits between rounds\n\n`edits.diff` beside this file: the last 20 commits touching {}, then the working tree.\n", files.join(", ")));
    Ok(diff)
}

// A subject's rounds, the last round's EDITs against the files now, and what owes a capped round; `files` is the subject's where none was given.
fn subject_parts(
    root: &Path,
    out: &Path,
    (trigger, check, subject): (&str, &str, &str),
    files: &mut Vec<String>,
    parts: &mut Vec<String>,
) -> Result<Rounds, Fail> {
    let mut found = rounds_section(root, out, check, subject, trigger)?;
    parts.append(&mut found.lines);
    if files.is_empty() {
        *files = subject_files(root, subject);
    }
    if !found.last.is_empty() {
        let edits = last_edits(root, &found.last, files);
        let edits = if edits.is_empty() {
            "- (it proposed none)".to_owned()
        } else {
            edits.join("\n")
        };
        parts.push(format!(
            "## The last answered round's EDITs, against the files now\n\n{edits}\n"
        ));
    }
    if trigger.starts_with("round:") && !found.kept.is_empty() {
        let since = found
            .kept
            .last()
            .and_then(|v| v.get("t"))
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        parts.extend(capped_round_cause(
            root,
            out,
            (check, subject),
            files,
            since,
            &found.kept,
        )?);
    }
    Ok(found)
}

// What a plan round's record lacks, refused unless no builder's tree holds its task and `allow_missing` gives the reason.
fn short_of(
    root: &Rooted,
    trigger: &str,
    owed: &Value,
    d: Option<&Path>,
    allow_missing: &str,
) -> Result<Vec<String>, Stop> {
    let short = d.map_or_else(Vec::new, |d| plan_gaps(d, trigger));
    // a held task's record can still be written, so no reason given bundles it short; only a tree gone leaves nothing else to read
    let held = core::plan_tree(root, trigger, owed).is_some();
    if !short.is_empty() && (held || allow_missing.is_empty()) {
        let then = if held {
            "That tree holds the task: its builder writes it and asks its rounds there"
        } else {
            "Run it in the tree that asked for the round; where that tree is gone, MISSING_OK=\"<why it is gone>\" bundles it as it stands"
        };
        return Err(Stop::Value(format!(
            "{trigger} was read in {}, which lacks its record - {}. {then}",
            shown(root),
            short.join("; ")
        )));
    }
    Ok(short)
}

// The MANIFEST for `trigger`; `Missing` where a round kept no reply or a reversal has no record, unless `allow_missing` gives the
// reason.
pub fn bundle(
    root: &Rooted,
    trigger: &str,
    out: &Path,
    allow_missing: &str,
    evidence: &[String],
) -> Result<PathBuf, Stop> {
    let root = &super::home::judged(root, trigger);
    let owed = core::owed(root)
        .get(trigger)
        .cloned()
        .unwrap_or_else(|| Value::Object(Map::new()));
    // resolved as the ruling resolves it, so that the bundle reads the feature the ruling is filed in
    let d = super::home::resolve(root, trigger)
        .ok()
        .or_else(|| trigger_feature_dir(root, trigger));
    let short = short_of(root, trigger, &owed, d.as_deref(), allow_missing)?;
    if out.exists() {
        remove_tree(out)?;
    }
    std::fs::create_dir_all(out).map_err(fail)?;
    let kind = owed.get("kind").map_or_else(
        || trigger.split(':').next().unwrap_or("").to_owned(),
        py_str,
    );
    let fired = field(
        &owed,
        "detail",
        "(not in arbiter-owed.json) - the unit read from the trigger",
    );
    let mut parts = vec![
        format!("# Round arbiter bundle (feature 375, FR-011)\n\ntrigger: {trigger}\n"),
        format!("Kind: {kind}. Fired: {fired}.\n"),
        // the tree the ruling is recorded in, which need not be the one asked from
        format!(
            "Clone root (for `make arbiter-ruled`): {}\n",
            shown(&super::home::home_of(
                root,
                trigger,
                &field(&owed, "review", "")
            ))
        ),
    ];
    parts.extend(tree_line(root, trigger, &owed));
    let (check, subject, mut files, unit) = target(root, trigger, &owed);
    review_parts(
        root,
        out,
        (trigger, &owed, d.as_deref()),
        (&check, &subject),
        evidence,
        (&mut parts, &mut files),
    )?;
    let mut found = Rounds {
        lines: Vec::new(),
        kept: Vec::new(),
        missing: Vec::new(),
        last: String::new(),
    };
    if !subject.is_empty() && check != "spec-fidelity" {
        found = subject_parts(
            root,
            out,
            (trigger, &check, &subject),
            &mut files,
            &mut parts,
        )?;
    }
    if trigger.starts_with("round:") && !unit.is_empty() {
        let own = fidelity_counter(d.as_deref(), trigger);
        parts.extend(own.map_or_else(|| round_counter(root, &unit), |c| vec![c]));
    }
    if trigger.starts_with("red-gate@") {
        parts.extend(red_gate_runs(root));
    }
    let diff = edits_part(root, out, &files, &mut parts)?;
    let mut gaps = gaps_of(
        root,
        out,
        (trigger, &check, &subject, &unit),
        (&found.kept, &found.missing, &files, &diff),
        &mut parts,
    )?;
    gaps.extend(short);
    if !gaps.is_empty() && allow_missing.is_empty() {
        remove_tree(out)?;
        return Err(Stop::Missing(gaps));
    }
    if !gaps.is_empty() {
        let listed: Vec<String> = gaps.iter().map(|g| format!("- {g}")).collect();
        parts.push(format!(
            "## Missing from the record (bundled anyway: {allow_missing})\n\n{}\n",
            listed.join("\n")
        ));
    }
    let unit_files: &[String] = if subject.is_empty() { &[] } else { &files };
    parts.extend(flow_sections(root, out, d.as_deref(), unit_files)?);
    parts.push(feature_section(root, out, d.as_deref(), trigger)?);
    let manifest = out.join("MANIFEST.md");
    write(&manifest, &(parts.join("\n") + "\n"))?;
    Ok(manifest)
}

// A batch member's subdirectory: the tail of the trigger's slug, never starting with "-".
fn batch_dir(trigger: &str) -> String {
    let s = dashed(&trigger.to_lowercase());
    let tail = &s[s.len().saturating_sub(60)..];
    tail.trim_start_matches('-').to_owned()
}

// The rounds the dispatch counter holds for `unit`, whatever feature is active, since the count follows its unit; 0 where it holds
// none.
fn counted(root: &Rooted, unit: &str) -> u64 {
    let state =
        load(&state_path(&root.to_string_lossy()).unwrap_or_else(|| PathBuf::from("/nonexistent")));
    state
        .get("rounds")
        .and_then(|r| r.get(unit))
        .and_then(Value::as_u64)
        .unwrap_or(0)
}

// Each round trigger the session named by hand whose `@N` is not the unit's next round, with the one to ask about.
fn misnumbered(root: &Rooted, triggers: &[String]) -> Vec<String> {
    let fired = core::owed(root);
    let mut out = Vec::new();
    for t in triggers {
        let unit = core::unit_of(t);
        if unit.is_empty() || fired.contains_key(t) || t.starts_with("round:spec-fidelity|") {
            continue;
        }
        let n = counted(root, &unit);
        let want = format!("round:{unit}@{}", n + 1);
        if *t != want {
            out.push(format!(
                "{t} - the counter holds {n} round(s) of {unit}: ask about `{want}`"
            ));
        }
    }
    out
}

// Why a `red-gate@` trigger no guard owes is refused, or None. The tripwire (`tree`'s `second_red_gate`) keys it at its own clock,
// which neither the run log's `utc` nor the gate's Phase line shares, so an id taken from either can be seconds off: a ruling on it
// discharges nothing, and the next landing is refused for the real one. Owed means a key of `arbiter-owed.json`, under any feature;
// a ruled trigger is popped from it, so its second bundle is named as ruled. The ruling's own door, `make arbiter-ruled` (`ruling_at`,
// `batch_at`), asks this too.
pub(super) fn unowed_red_gate(root: &Rooted, trigger: &str) -> Option<String> {
    let owed = core::owed(root);
    if !trigger.starts_with("red-gate@") || owed.contains_key(trigger) {
        return None;
    }
    if core::rulings_in(root, trigger, root.reader()).contains_key(trigger) {
        return Some(format!("{trigger} is already ruled (make arbiter-ruled recorded it) - one ruling per trigger, and nothing is owed under it"));
    }
    let red: Vec<String> = owed
        .iter()
        .filter(|(_, v)| v.get("kind").and_then(Value::as_str) == Some("red-gate"))
        .map(|(t, _)| format!("make arbiter-bundle TRIGGER={t}"))
        .collect();
    let owed_now = if red.is_empty() {
        "no red-gate trigger is owed now - nothing to rule on".to_owned()
    } else {
        format!("the owed: {}", red.join("; "))
    };
    Some(format!("{trigger} is owed by no guard (arbiter-owed.json holds no such key: the tripwire keys a red gate at its own clock, never the run log's or a Phase line's, so take the id from the landing's refusal), and a ruling on it would discharge nothing - {owed_now}"))
}

// One bundle for the round triggers owed together, each trigger's own bundle beneath it: those of the named triggers' features and page
// queues, else of the active feature's. A spec or plan review's round is never among them, and one owed elsewhere is only said left out.
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.ruling_binds
fn batch(
    root: &Rooted,
    out: &Path,
    allow_missing: &str,
    extra: &[String],
) -> Result<PathBuf, Stop> {
    let wrong = misnumbered(root, extra);
    if !wrong.is_empty() {
        return Err(Stop::Value(format!(
            "a named round is not its unit's next: {}",
            wrong.join("; ")
        )));
    }
    let triggers = core::batch_triggers_in(root, extra, root.reader());
    if triggers.is_empty() {
        let left = core::rounds_left_in(root, &[], root.reader());
        let elsewhere = if left > 0 {
            format!(
                "; {left} owed by other features' pages or left to a running page queue - name one no queue is ruling: TRIGGERS=\"<trigger>\""
            )
        } else {
            String::new()
        };
        return Err(Stop::Value(format!(
            "no round trigger is owed a ruling in this feature and page queue - nothing to batch{elsewhere}"
        )));
    }
    if out.exists() {
        remove_tree(out)?;
    }
    std::fs::create_dir_all(out).map_err(fail)?;
    let (mut gaps, mut rows) = (Vec::new(), Vec::new());
    for t in &triggers {
        let sub = batch_dir(t);
        match bundle(root, t, &out.join(&sub), allow_missing, &[]) {
            Ok(_) => rows.push(format!("- `{t}` - its bundle: `{sub}/MANIFEST.md`")),
            Err(Stop::Missing(g)) => gaps.extend(g.iter().map(|g| format!("{t}: {g}"))),
            Err(other) => return Err(other),
        }
    }
    if !gaps.is_empty() {
        return Err(Stop::Missing(gaps));
    }
    let aside: Vec<String> = core::aside_in(root, root.reader())
        .into_iter()
        .filter(|a| !triggers.iter().any(|t| a.starts_with(&format!("{t} ("))))
        .collect();
    let left = core::rounds_left_in(root, &triggers, root.reader());
    let mut parts = vec![
        format!("# Round arbiter BATCH bundle (feature 375, FR-017)\n\n{} round triggers reached the cap together. Read each unit's own bundle below; they are likely related (one round of the same checks on related pop-ups or pages).\n", triggers.len()),
        // the coordinator's tree, where the ruling is recorded whatever tree asked: a batch holds no spec-fidelity round
        // (`batch_triggers_in`), so never a plan review's, which would be recorded elsewhere
        format!(
            "Clone root (for `make arbiter-ruled`): {}\n",
            shown(&super::home::home_root(root))
        ),
        "## The triggers\n".to_owned(),
    ];
    parts.extend(rows);
    if !aside.is_empty() {
        parts.push(
            "\nLeft out - owed in another feature, ruled or rulable there, not in this batch:\n"
                .to_owned(),
        );
        parts.extend(aside.iter().map(|a| format!("- {a}")));
    }
    if left > 0 {
        parts.push(format!(
            "\n{left} round trigger(s) of other features' or page queues' pages are left out, each its own queue's to rule."
        ));
    }
    parts.push("\n## Reply\n\nONE JSON object: the batch's ruling, and an exception for each unit you rule differently:\n\n    {\"ruling\": \"continue|accept|process-fault\", \"why\": \"...\", \"what\": \"...\", \"reviewer\": \"upheld|overturned (a round's accept)\", \"tooling_fix\": \"<or omit>\",\n     \"triggers\": [<every trigger above>], \"exceptions\": {\"<trigger>\": {\"ruling\": \"...\", \"why\": \"...\", \"what\": \"...\", \"reviewer\": \"upheld|overturned (a round's accept)\"}}}\n\nRecord it with `make arbiter-ruled BATCH=1 FILE=<that file> AS=round-arbiter`: each trigger is recorded under the batch's ruling or its exception, so each unit's hold, closure and GM-review row work as they do alone.\n".to_owned());
    let manifest = out.join("MANIFEST.md");
    write(&manifest, &(parts.join("\n") + "\n"))?;
    Ok(manifest)
}

fn specs() -> [Spec; 7] {
    [
        Spec::flag("--batch"),
        Spec::value("--triggers"),
        Spec::value("--root"),
        Spec::value("--out"),
        Spec::value("--missing-ok"),
        Spec::value("--evidence"),
        Spec::value("--check-ask"),
    ]
}

fn reply_of_run(out: String, err: String, code: i32) -> Reply {
    Reply {
        stdout: out,
        stderr: err,
        code,
    }
}

// The bundle's reply: its MANIFEST, or the refusal.
fn answer(mut run: Run, done: Result<PathBuf, Stop>) -> Reply {
    match done {
        Ok(manifest) => {
            run.say(&shown(&manifest));
            run.say("arbiter-bundle: dispatch `round-arbiter` on that MANIFEST; it records its own ruling (make arbiter-ruled)");
            run.reply(Ok(0))
        }
        Err(Stop::Value(why)) => {
            run.warn(&format!("arbiter-bundle: {why}"));
            run.reply(Ok(2))
        }
        Err(Stop::Missing(gaps)) => {
            run.warn(&format!("arbiter-bundle: the record lacks what the arbiter rules on - {} (neither the hook's kept reply nor the agent's transcript has it). Bundle anyway, so the arbiter weighs the gap: `make arbiter-bundle TRIGGER=... MISSING_OK=\"<why it is gone>\"`", gaps.join("; ")));
            run.reply(Ok(2))
        }
        Err(Stop::Fail(why)) => run.reply(Err(why)),
    }
}

// `arbiter bundle ...`.
#[must_use]
pub fn cli(args: &[String]) -> Reply {
    cli_in(args, &Rooted::process("."))
}

// [`cli`] with the environment its root is read with: `base`'s, a test's own and never a session's exports.
#[must_use]
pub fn cli_in(args: &[String], base: &Rooted) -> Reply {
    let p = match parse_with(args, &specs(), 1) {
        Ok(p) => p,
        Err(complaint) => {
            return reply_of_run(
                String::new(),
                format!("usage: l7r-gate arbiter bundle: {complaint}\n"),
                2,
            )
        }
    };
    let trigger = p.positional.first().cloned().unwrap_or_default();
    let evidence: Vec<String> = split(p.text("--evidence", ""))
        .into_iter()
        .map(str::to_owned)
        .collect();
    if hit(&MADE_UP, &trigger) {
        return reply_of_run(String::new(), format!("arbiter-bundle: {} is no trigger - a plan review's round is `round:spec-fidelity|plan:<NNN-slug>#<Tnn>@<n>` (the feature's directory name, never its path), and a guard's refusal names it. For a process question: make arbiter-ask SUBJECT=<slug> WHY=<what>\n", crate::record::bundle::py_repr(&trigger)), 2);
    }
    let check_ask = p.text("--check-ask", "");
    if !check_ask.is_empty() {
        let gaps = sections::pool_unstated(check_ask, &evidence);
        if gaps.is_empty() {
            return reply_of_run(String::new(), String::new(), 0);
        }
        return reply_of_run(String::new(), format!("arbiter-ask: {}. Roll the pool under every route the question offers (the sheets: `make rust-test CRATE=rust/building_maps`, the pool sweep; the hamlets: `make cohort`) and cite it - in WHY or a FILES= summary - before asking: `make arbiter-ask SUBJECT=... WHY=\"...\" FILES=\"<the summaries>\"`\n", gaps.join("; ")), 2);
    }
    let root = base.at(resolve(p.text("--root", ".")));
    let slug = {
        let s = dashed(&trigger.to_lowercase());
        s[s.len().saturating_sub(60)..].to_owned()
    };
    let missing_ok = l7r_text::py_text::strip(p.text("--missing-ok", "")).to_owned();
    if !missing_ok.is_empty() && !l7r_base::escape::enough(&missing_ok) {
        return reply_of_run(String::new(), "arbiter-bundle: MISSING_OK needs a reason of two words and eight characters - MISSING_OK=\"<why the reply is gone>\"\n".to_owned(), 2);
    }
    if !p.on("--batch") && trigger.is_empty() {
        return reply_of_run(String::new(), "arbiter-bundle: name the TRIGGER the refusal named, or BATCH=1 for every owed round trigger of this feature at once\n".to_owned(), 2);
    }
    let out_arg = p.text("--out", "");
    let extra: Vec<String> = split(p.text("--triggers", ""))
        .into_iter()
        .map(str::to_owned)
        .collect();
    // a trigger naming a feature or a task that does not resolve is refused here, naming the form, before it is bundled and ruled in
    // another feature's log
    let named: Vec<&String> = if p.on("--batch") {
        extra.iter().collect()
    } else {
        vec![&trigger]
    };
    for t in named {
        let review = core::owed(&root)
            .get(t.as_str())
            .and_then(|v| v.get("review"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        if let Err(why) = super::home::named(&super::home::judged(&root, t), t, &review) {
            return reply_of_run(
                String::new(),
                format!("arbiter-bundle: refused - {why}\n"),
                2,
            );
        }
    }
    let run = Run::new(&root);
    let done = if p.on("--batch") {
        let out = if out_arg.is_empty() {
            default_root().join("arbiter-batch")
        } else {
            py_path(out_arg)
        };
        batch(&root, &out, &missing_ok, &extra)
    } else if let Some(why) = unowed_red_gate(&root, &trigger) {
        Err(Stop::Value(why))
    } else {
        let wrong = misnumbered(&root, std::slice::from_ref(&trigger));
        if wrong.is_empty() {
            let out = if out_arg.is_empty() {
                default_root().join(format!("arbiter-{slug}"))
            } else {
                py_path(out_arg)
            };
            bundle(&root, &trigger, &out, &missing_ok, &evidence)
        } else {
            Err(Stop::Value(format!(
                "a named round is not its unit's next: {}",
                wrong.join("; ")
            )))
        }
    };
    answer(run, done)
}

#[cfg(test)]
mod tests;
