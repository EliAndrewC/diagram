// `make work-budget-review`: the check a landing and a push make that counted work has not grown past the work budget.
//
// Where the change carries engine code (the GATED routes), or run by hand with no route:
//
// - Every ACCEPTED hamlet stage is held at 40 and 80 households, or at its entry's own `sizes` where it has them (a polder's 10 and
//   20), to its accepted figure and to twice its budget.
// - Every pool-sheet stage of the building-map engine (`sheet_stages`) is held on each sheet to twice its budget, and an accepted one
//   (`make budget-accept COUNTS=`) to its accepted figure on each sheet too.
//
// A stage that no counting run reaches is never passed in silence. A hamlet stage named in `NOT_ON_REFERENCE` is printed with its
// reason, and a pool-sheet stage with no counter in `SHEET_COUNTERS` is printed as UNCOUNTED. Any other accepted hamlet stage missing
// from the counts is refused. No round-arbiter accept clears a refusal here: the stage does less work, or its figure is raised,
// which `make budget-change` does only on the GM's own words.
//
// Counting is slow, so a run's output is kept and used again while nothing it rests on has moved. Its key is the sources of its crate, the
// workspace manifests and the inputs it reads (`delta::worktree_key`), and what it is asked to count. The last output of each run is kept
// in the git directory that all worktrees share, so a review in a tree with other code replaces it.
//
// How a stage's work grows with size is judged when the stage is accepted, by the work-budget agent's MODE AUDIT, and not here; here
// the sizes a stage is held at bound its growth.
//
// Research: plumbing - NONE: holds counted work against the budgets the work-budget agent judged

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;
use std::process::Command;

use serde_json::Value;

use super::commas;
use super::work_budget::{budget_at, parse, HAMLET_READS};
use crate::codeid::common_git_dir;
use l7r_gate_pool::{walk, Walk, LIVE, TREES};
use l7r_gate_tree::delta::worktree_key;

// The sizes an accepted stage is held at, where its entry names none.
//
// Research: plumbing - NONE: the sizes the feature's rule names
// PROCESS: NONE (a figure of the maps' own measurements; no process decision lies behind it)
const HELD: [i64; 2] = [40, 80];

// How many times its budget a stage may cost. A budget is an estimate, so a stage somewhat over it is still acceptable, up to this
// many times and no further.
//
// Research: plumbing - NONE: the GM's band for an estimate's leeway
// PROCESS: NONE (a figure of the maps' own measurements; no process decision lies behind it)
const LEEWAY: f64 = 2.0;

// Accepted stages that the driver's `--budget` run on the default field form, the comb, never runs, each with why. The list excuses only a
// stage missing from the counts: one named here that the run does count is held like any other.
const NOT_ON_REFERENCE: [(&str, &str); 1] = [(
    "waterward",
    "the driver runs it on a polder alone (`driver::roll` hands a polder to `roll_polder` before any comb stage), so no comb counts it, whatever its sink (accepted at 0); its one form that runs, the polder's, is budgeted at the ten to twenty households a small polder holds, not the 40 and 80 this entry is held at, so it is counted by `hamlet --budget polder` and held as waterward.polder",
)];

// What a counting command is handed for each sheet a stage is budgeted on.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Source {
    // The sheet's file in the live pool: its program where it is generated, else its hand-drawn svg.
    Sheet,
    // The sheet's name is a pool tree's and is handed over unchanged: the pipeline is budgeted on the two trees, not on single sheets.
    Tree,
}

// One counted pool-sheet stage: its command, the crate and binary that run it, the group whose reads key its kept counts, and what the
// command is handed.
struct Counter {
    stage: &'static str,
    command: &'static str,
    krate: &'static str,
    bin: &'static str,
    group: &'static str,
    source: Source,
}

// The pool-sheet stages a counting command reaches, and the command. A counter in a crate outside its group's reads (`BUILDING_MAPS_READS`,
// `PIPELINE_READS`) extends those reads, or its counts are kept past a change to its code.
const SHEET_COUNTERS: &[Counter] = &[
    Counter {
        stage: "placer",
        command: "caption-counts",
        krate: "rust/building_maps",
        bin: "l7r-building-maps",
        group: "building-maps",
        source: Source::Sheet,
    },
    Counter {
        stage: "compound",
        command: "compound-counts",
        krate: "rust/building_maps",
        bin: "l7r-building-maps",
        group: "building-maps",
        source: Source::Sheet,
    },
    // The whole pipeline stage: the walk, the index, and the generation cache's run when every map is already in it, which
    // `l7r-pool counts <tree>` gets by running twice and counting the second.
    Counter {
        stage: "pipeline",
        command: "counts",
        krate: "rust/gate/crates/pool",
        bin: "l7r-pool",
        group: "pipeline",
        source: Source::Tree,
    },
];

// What the pipeline's counts read: the pool crate, the workspace's manifests, both pool trees and the building types' declaration. The
// counting run also holds the generation cache's table of what each map read, so what makes that table's rows is here too: the crates of
// the building-map engine, whose code decides what a sheet reads, and the files the sheets read (the page's assets and modals, the
// question fragments they link). The hamlet driver is not here, since it reads its spec alone and its code moves no row. The trees'
// renders are ignored files that no key of the tree sees, so `asked_sheets` adds the walk's listing to the key.
const PIPELINE_READS: &[&str] = &[
    "rust/gate/crates/pool/",
    "rust/Cargo.toml",
    "rust/Cargo.lock",
    "pool/",
    "pool/legacy/",
    "map-data/",
    "rust/building_maps/",
    "rust/gate/crates/core/",
    "rust/gate/crates/registry/",
    "rust/gate/crates/research/",
    "rust/guard/",
    "research/questions/",
];

// What `l7r-building-maps`'s counts read: its crate, the crates it builds on by path, the manifests, the pool sheets and the building types.
const BUILDING_MAPS_READS: &[&str] = &[
    "rust/building_maps/",
    "rust/gate/crates/core/",
    "rust/gate/crates/pool/",
    "rust/gate/crates/registry/",
    "rust/gate/crates/research/",
    "rust/guard/",
    "rust/Cargo.toml",
    "rust/Cargo.lock",
    "pool/",
    "map-data/buildings/",
];

fn group_reads(group: &str) -> &'static [&'static str] {
    if group == "pipeline" {
        PIPELINE_READS
    } else {
        BUILDING_MAPS_READS
    }
}

// Bumped when what a kept count holds changes, so an older one is never read as this one.
const KEPT_FORM: &str = "1";

// A counting run's kept output, or a fresh run's when its key moved: (the output, whether it was kept). The key covers what the run
// reads and also `asked`, what it is asked to count. Without `asked`, a sheet or a stage added to the table would be looked for in the old
// output, which lacks it.
fn kept_or_run(
    root: &Path,
    group: &str,
    reads: &[&str],
    asked: &str,
    count: impl FnOnce() -> Result<String, String>,
) -> Result<(String, bool), String> {
    // a `.py` under the reads is read by no counting run, so it stays out of the key; so does a frozen map in `pool/legacy/`, which
    // `pool/` reaches, where the reads do not name the frozen maps
    let frozen = reads.contains(&"pool/legacy/");
    let key = worktree_key(root, reads, &|p| {
        Path::new(p).extension().is_none_or(|e| e != "py")
            && (frozen || !p.starts_with("pool/legacy/"))
    })?;
    let dir = common_git_dir(root)
        .ok_or("work-budget-review: no git directory to keep the counts in")?
        .join("work-budget-review");
    let key = l7r_base::sha256::hex(format!("{KEPT_FORM}\0{key}\0{asked}").as_bytes());
    let file = dir.join(format!("{group}-{}.txt", &key[..16]));
    if let Ok(text) = std::fs::read_to_string(&file) {
        return Ok((text, true));
    }
    let text = count()?;
    let _ = std::fs::create_dir_all(&dir);
    // One output is kept for a group, so the older ones are removed.
    for old in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
        if old
            .file_name()
            .to_string_lossy()
            .starts_with(&format!("{group}-"))
        {
            let _ = std::fs::remove_file(old.path());
        }
    }
    // The result is ignored because a count that cannot be kept only has to be counted again next time.
    let _ = std::fs::write(&file, &text);
    Ok((text, false))
}

// One counting run through the wrapper: `l7r-gate.sh rust hamlet --crate <crate>` with the counters on.
fn wrapped(root: &Path, krate: &str, args: &str, envs: &[(&str, &str)]) -> Result<String, String> {
    let done = Command::new(root.join("scripts/gates/l7r-gate.sh"))
        .args(["rust", "hamlet", "--crate"])
        .arg(root.join(krate))
        .env("HAMLET_ARGS", args)
        .env("HAMLET_FEATURES", "counters")
        .envs(envs.iter().copied())
        .current_dir(root)
        .output()
        .map_err(|e| format!("work-budget-review: the counting run `{args}` did not start: {e}"))?;
    let stdout = String::from_utf8_lossy(&done.stdout).into_owned();
    if done.status.success() {
        Ok(stdout)
    } else {
        Err(format!(
            "work-budget-review: the counting run `{args}` on {krate} failed - fix what it names, then push again:\n{stdout}{}",
            String::from_utf8_lossy(&done.stderr)
        ))
    }
}

// The hamlet driver's two budget runs, one on the default field form, the comb, and one on the polder.
fn hamlet_counts(root: &Path) -> Result<String, String> {
    let comb = wrapped(root, "rust/phases", "--budget", &[])?;
    let polder = wrapped(root, "rust/phases", "--budget polder", &[])?;
    let both = comb + &polder;
    // Parsed before it is kept, so that output which does not read is never kept as this code's counts.
    parse(&both)?;
    Ok(both)
}

// The file a sheet is counted from: its program where it is generated, else its hand-drawn svg. None where the live pool holds neither.
fn sheet_source(pool: &Walk, sheet: &str) -> Option<String> {
    [".compound.json", ".svg"].iter().find_map(|end| {
        pool.in_tree(LIVE)
            .find(|m| m.name == sheet && m.has(end))
            .map(|m| format!("{}/{sheet}{end}", m.rel()))
    })
}

// What a group's sheet counts are asked for: each counted stage's command and sheets. The pipeline's hold the walk's listing too, since its
// count moves with the folders' entries, renders included, and the tree's key does not see a render.
fn asked_sheets(root: &Path, sheets: &Value, group: &str) -> String {
    let mut asked: Vec<String> = SHEET_COUNTERS
        .iter()
        .filter(|c| c.group == group)
        .map(|c| {
            let named: Vec<&str> = sheets
                .get(c.stage)
                .and_then(|s| s.get("sheets"))
                .and_then(Value::as_object)
                .map(|m| m.keys().map(String::as_str).collect())
                .unwrap_or_default();
            format!("{} {} {}", c.stage, c.command, named.join(" "))
        })
        .collect();
    if group == "pipeline" {
        asked.extend(
            walk(root)
                .maps
                .iter()
                .map(|m| format!("{}\0{}", m.rel(), m.files.join("\0"))),
        );
    }
    asked.join("\n")
}

// Each counted pool-sheet stage of `group`, its total on each of its sheets, one `stage sheet total` line each; a sheet with no source is
// `stage sheet -`.
fn sheet_counts(root: &Path, sheets: &Value, group: &str) -> Result<String, String> {
    let mut out = String::new();
    let pool = walk(root);
    for c in SHEET_COUNTERS.iter().filter(|c| c.group == group) {
        let Some(Value::Object(by_sheet)) = sheets.get(c.stage).and_then(|s| s.get("sheets"))
        else {
            continue;
        };
        for sheet in by_sheet.keys() {
            let source = match c.source {
                Source::Sheet => sheet_source(&pool, sheet),
                Source::Tree => TREES.contains(&sheet.as_str()).then(|| sheet.clone()),
            };
            let Some(source) = source else {
                let _ = writeln!(out, "{}\t{sheet}\t-", c.stage);
                continue;
            };
            let said = wrapped(
                root,
                c.krate,
                &format!("{} {source}", c.command),
                &[("HAMLET_BIN", c.bin), ("HAMLET_DEV", "1")],
            )?;
            // The report is the one JSON line; the wrapper prints a `rust-checks:` line of its own after it.
            let total = said
                .lines()
                .find_map(|l| {
                    serde_json::from_str::<Value>(l)
                        .ok()?
                        .get("total")?
                        .as_i64()
                })
                .ok_or_else(|| {
                    format!(
                        "work-budget-review: `{} {} {source}` printed no total:\n{}",
                        c.bin,
                        c.command,
                        said.chars().take(400).collect::<String>()
                    )
                })?;
            let _ = writeln!(out, "{}\t{sheet}\t{total}", c.stage);
        }
    }
    Ok(out)
}

// What the review found: the lines it prints, and the refusals.
#[derive(Default)]
struct Held {
    lines: Vec<String>,
    refused: Vec<String>,
}

// Each accepted hamlet stage against the counts.
#[expect(
    clippy::cast_precision_loss,
    reason = "counted operations, far inside f64's exact range"
)]
fn hold_hamlet(stages: &Value, counts: &Means, held: &mut Held) {
    for (name, st) in stages.as_object().into_iter().flatten() {
        if st.get("status").and_then(Value::as_str) != Some("accepted") {
            continue;
        }
        let Some(per) = counts.get(name) else {
            if let Some((_, why)) = NOT_ON_REFERENCE.iter().find(|(n, _)| n == name) {
                held.lines.push(format!("  {name}: not counted - {why}"));
            } else {
                held.refused.push(format!(
                    "{name}: accepted, but no counting run counts it - a stage of the cut must be counted by `hamlet --budget` (or named in NOT_ON_REFERENCE, work_budget_review.rs, with why)"
                ));
            }
            continue;
        };
        let sizes: Vec<i64> = st.get("sizes").and_then(Value::as_array).map_or_else(
            || HELD.to_vec(),
            |a| a.iter().filter_map(Value::as_i64).collect(),
        );
        let mut cells = Vec::new();
        for h in sizes {
            let Some(&(ops, rolled)) = per.get(&h) else {
                held.refused.push(format!(
                    "{name}: the counting run rolled no {name} at {h} households to hold it to - a refused roll? (`make work-budget` shows the run)"
                ));
                continue;
            };
            let accepted = st
                .get("accepted")
                .and_then(|a| a.get(h.to_string()))
                .and_then(Value::as_f64);
            let budget = budget_at(st, h);
            let mut figures = Vec::new();
            if let Some(b) = budget {
                figures.push(format!("{} its budget {}", ratio(ops, b), whole(b)));
            }
            if let Some(a) = accepted {
                figures.push(format!("accepted {}", whole(a)));
                if ops as f64 > a {
                    held.refused.push(format!(
                        "{name}: {} counted operations at {h} households, over its accepted {}",
                        commas(ops),
                        whole(a)
                    ));
                }
            }
            if let Some(t) = budget.map(|b| LEEWAY * b) {
                if ops as f64 > t {
                    held.refused.push(format!("{name}: {} counted operations at {h} households, past twice its budget ({})", commas(ops), whole(t)));
                }
            }
            if figures.is_empty() {
                held.refused.push(format!("{name}: accepted with no accepted figure and no budget at {h} households to hold it to"));
            }
            // A refused roll prints nothing, so a size whose costly seeds no longer roll looks cheaper than it is. The line says
            // how many rolled.
            if rolled < SEEDS {
                figures.push(format!("{rolled} of {SEEDS} seeds rolled"));
            }
            cells.push(format!("{} at {h} ({})", commas(ops), figures.join("; ")));
        }
        held.lines.push(format!("  {name}: {}", cells.join("; ")));
    }
}

// Each pool-sheet stage against its counts per sheet.
#[expect(
    clippy::cast_precision_loss,
    reason = "counted operations, far inside f64's exact range"
)]
fn hold_sheets(sheets: &Value, counted: &str, held: &mut Held) {
    let mut totals: BTreeMap<(&str, &str), Option<i64>> = BTreeMap::new();
    for line in counted.lines() {
        if let [stage, sheet, n] = line.split('\t').collect::<Vec<_>>()[..] {
            totals.insert((stage, sheet), n.parse().ok());
        }
    }
    for (stage, st) in sheets.as_object().into_iter().flatten() {
        let by_sheet = st.get("sheets").and_then(Value::as_object);
        let Some(by) = SHEET_COUNTERS.iter().find(|c| c.stage == stage.as_str()) else {
            held.lines.push(format!(
                "  UNCOUNTED {stage}: budgeted per sheet ({}), but nothing counts it - its code is not built or has no counter; the landing that builds it adds its counting command to SHEET_COUNTERS (work_budget_review.rs)",
                by_sheet.map_or(0, serde_json::Map::len)
            ));
            continue;
        };
        let mut cells = Vec::new();
        for (sheet, b) in by_sheet.into_iter().flatten() {
            let budget = b.get("budget").and_then(Value::as_f64).unwrap_or(0.0);
            let twice = LEEWAY * budget;
            match totals.get(&(stage.as_str(), sheet.as_str())) {
                Some(Some(ops)) => {
                    let accepted = st
                        .get("accepted")
                        .and_then(|a| a.get(sheet))
                        .and_then(Value::as_f64);
                    if let Some(a) = accepted.filter(|a| *ops as f64 > *a) {
                        held.refused.push(format!(
                            "{stage} on {sheet}: {} counted operations, over its accepted {}",
                            commas(*ops),
                            whole(a)
                        ));
                    }
                    if *ops as f64 > twice {
                        held.refused.push(format!(
                            "{stage} on {sheet}: {} counted operations, past twice its budget ({})",
                            commas(*ops),
                            whole(twice)
                        ));
                    }
                    cells.push(format!(
                        "{sheet} {} ({} its budget {})",
                        commas(*ops),
                        ratio(*ops, budget),
                        whole(budget)
                    ));
                }
                _ if by.source == Source::Tree => held.refused.push(format!(
                    "{stage} on {sheet}: no count - no pool tree is named {sheet} (the trees are {}; its budget in rust/gate/crates/trials/work-budget.json names it)",
                    TREES.join(" and ")
                )),
                _ => held.refused.push(format!(
                    "{stage} on {sheet}: no count - the pool holds no {sheet}.compound.json or {sheet}.svg to count it from (a sheet renamed? its budget in rust/gate/crates/trials/work-budget.json names it)"
                )),
            }
        }
        held.lines.push(format!("  {stage}: {}", cells.join("; ")));
    }
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "a budget's size, far inside i64"
)]
fn whole(x: f64) -> String {
    commas(x.round() as i64)
}

// Each stage's (mean counted operations, seeds rolled) by size.
type Means = BTreeMap<String, BTreeMap<i64, (i64, i64)>>;

// How many seeds the driver's budget run rolls at each size (`hamlet --budget`: 4, 25, 39, 47).
// PROCESS: NONE (a figure of the maps' own measurements; no process decision lies behind it)
const SEEDS: i64 = 4;

// Each stage's mean counted operations by size, from the driver's lines.
fn means(text: &str) -> Result<Means, String> {
    let (counts, _) = parse(text)?;
    Ok(counts
        .into_iter()
        .map(|(stage, per)| (stage, per.into_iter().collect()))
        .collect())
}

// `ops` as a multiple of `budget`, as `make work-budget`'s ratio column prints it.
#[expect(
    clippy::cast_precision_loss,
    reason = "counted operations, far inside f64's exact range"
)]
fn ratio(ops: i64, budget: f64) -> String {
    if budget > 0.0 {
        format!("{:.2}x", ops as f64 / budget)
    } else {
        "-".to_owned()
    }
}

fn review(route: &str, root: &Path) -> Result<(i32, String), String> {
    let file = l7r_text::settings_dir::at(root, "rust/gate/crates/trials/work-budget.json");
    let table: Value = std::fs::read_to_string(&file)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .ok_or_else(|| format!("work-budget-review: {} does not read", file.display()))?;
    let accepted = table["stages"]
        .as_object()
        .is_some_and(|s| s.values().any(|st| st["status"] == "accepted"));
    let sheets = table["sheet_stages"]
        .as_object()
        .is_some_and(|s| !s.is_empty());
    if !accepted && !sheets {
        return Ok((
            0,
            "work-budget-review: no stage is accepted or budgeted per sheet - nothing to hold\n"
                .to_owned(),
        ));
    }
    // A bare `make work-budget-review`, with no ROUTE, holds the stages as a GATED push does. A DIRECT push carries no engine code.
    if !route.is_empty() && route != "GATED" && route != "GATED-LOCAL" {
        return Ok((0, format!("work-budget-review: the push carries no engine code (route {route}) - nothing to hold\n")));
    }
    let mut held = Held::default();
    let mut how = Vec::new();
    if accepted {
        let (text, kept) = kept_or_run(
            root,
            "hamlet",
            &HAMLET_READS,
            "--budget, --budget polder",
            || hamlet_counts(root),
        )?;
        how.push(format!(
            "the hamlet stages {}",
            if kept {
                "kept (their code unmoved)"
            } else {
                "re-counted"
            }
        ));
        hold_hamlet(&table["stages"], &means(&text)?, &mut held);
    }
    if sheets {
        let mut text = String::new();
        let mut all_kept = true;
        for group in ["building-maps", "pipeline"] {
            let asked = asked_sheets(root, &table["sheet_stages"], group);
            let (counted, kept) = kept_or_run(root, group, group_reads(group), &asked, || {
                sheet_counts(root, &table["sheet_stages"], group)
            })?;
            text += &counted;
            all_kept &= kept;
        }
        how.push(format!(
            "the pool-sheet stages {}",
            if all_kept {
                "kept (their code and sheets unmoved)"
            } else {
                "re-counted"
            }
        ));
        hold_sheets(&table["sheet_stages"], &text, &mut held);
    }
    let body = held.lines.join("\n");
    if held.refused.is_empty() {
        return Ok((
            0,
            format!(
                "work-budget-review: every held stage within its figures ({}):\n{body}\n",
                how.join(", ")
            ),
        ));
    }
    let mut out = format!(
        "work-budget-review: REFUSED - a held stage is past its figure or cannot be held ({}):\n",
        how.join(", ")
    );
    for r in &held.refused {
        let _ = writeln!(out, "  {r}");
    }
    let _ = write!(
        out,
        "{body}\n  fix: make the stage do less work (`make work-budget` for a hamlet stage, `make budget-sheets PHASE=<stage> COUNTS=...` for a pool sheet show the counts), or raise its figure with the GM's own words: make budget-change PHASE=<stage> TO=<per thing> WORDS=\"<the GM's words>\" (a pool-sheet stage's change is not built yet - its counts above go to the GM); no round-arbiter accept clears this (feature 443 FR-006)\n"
    );
    Ok((1, out))
}

// `l7r-gate measure work-budget-review <ROUTE>`.
#[must_use]
pub fn cli(args: &[String], root: &Path) -> crate::Reply {
    let route = args.first().map_or("", String::as_str);
    match review(route, root) {
        Ok((code, out)) => crate::Reply {
            stdout: if code == 0 {
                out.clone()
            } else {
                String::new()
            },
            stderr: if code == 0 { String::new() } else { out },
            code,
        },
        Err(why) => crate::Reply {
            stdout: String::new(),
            stderr: why + "\n",
            code: 1,
        },
    }
}

#[cfg(test)]
mod tests;
