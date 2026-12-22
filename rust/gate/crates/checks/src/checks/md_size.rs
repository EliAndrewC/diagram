// The size bar on every tracked .md (feature 484 T02; spec FR-009, US4 scenarios 1, 3 and 4; plan D5): no .md a change touches
// grows past what a session or the GM can read. Armed by 484 T08, which recorded the baseline (619 rows, every tracked .md over
// the bar at its base): `make quick` judges the .md a change touches, `make static` (`--all`) every tracked .md. A run is recorded by `usage_log` under `USAGE_LOG_TOOL`.
//
// THE FOUR RULES, on each .md the change adds or edits (a removed one is not judged): a file on neither list may not cross the bar;
// a file in [`BASELINE`] may not grow past its row's bytes and may shrink and regrow to them; a file [`ROLLING`] declares whose
// tool does not roll over yet (`rolls` false) follows those two, its message naming its roll-over `task`; each file of a series
// whose tool rolls over (`rolls` true) is held within the bar, but for a merge's overflow ([`MERGED`], 484 T40). A file moved by `git mv` keeps its row, the row's path changed in
// the same change. The baseline only shrinks against the change's base, as `docs/settings/process-citation-baseline.jsonl` does.
// `--report` lists every tracked .md over the bar, judging nothing.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use serde_json::Value;

use super::rust_tooling::fnmatches;
use super::{git_text, git_z, Outcome};

pub(super) const USAGE_LOG_TOOL: &str = "check-md-size";
// The GM's bar, 20,000 bytes (`l7r_gate_tree::checks::MD_SIZE_CAP`, moved there by 499 T91 so the decision quiz reads it too).
use super::MD_SIZE_CAP as CAP;
// One row `{"file","bytes"}` per .md over the bar when the check arms (484 T08 records it); beside its twin [`ROLLING`] in
// `docs/settings/`, where 484 T03 put `dev/`'s settings (484 T04).
pub(super) use l7r_records::features::archive::size_row::BASELINE;
// One row `{"file","rolls","task"}` per file or series a tool appends to, `file` a path or a glob (`*` crosses `/`).
pub(super) const ROLLING: &str = "docs/settings/md-rolling.jsonl";
// What a file of a rolling series whose tool rolls over may reach once, where its base copy was within the bar (484 T40): two
// sides each appending within the bar to one part merge by row (the carry's `ledger::merged`, the pulls' `--merge-union` driver,
// `scripts/take-tip.sh`) into a part over it - the series' last part, or one the other side already rolled past - and the next
// append rolls over. Each side's copy within the bar, their merge holds at most both: twice the bar. A part already over the bar
// at the base is grown no more, so a tool that stopped rolling is still refused on its second change. A part the base lacks is one
// both sides may have appended to since it was born, so it is read as within the bar there (500 T45: 2026-12-48.md, 20,561 bytes at
// merge 8bf8939a3d and absent on origin/main, was red in every tree judged against main until the next promotion). Since 500 T97 the
// carry's merges and the filing onto `staging` roll such a part over themselves (`carry/ledger.rs`, `rolled`), so what is let through
// is a pull's merge in a clone, whose driver writes one path alone, until its next filing.
// PROCESS: GUESS
const MERGED: usize = 2 * CAP;
const USAGE: &str = "usage: l7r-gate check md-size [--report | --all] [--base <rev>]\n";

fn with_commas(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (at, c) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

struct Rolling {
    file: String,
    rolls: bool,
    task: String,
}

// A list file's rows, each line parsed by `row`; a line that is not a row is named in `bad`.
fn rows<T>(text: &str, list: &str, bad: &mut String, row: impl Fn(&Value) -> Option<T>) -> Vec<T> {
    let mut out = Vec::new();
    for (at, line) in text
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
    {
        match serde_json::from_str::<Value>(line)
            .ok()
            .as_ref()
            .and_then(&row)
        {
            Some(r) => out.push(r),
            None => {
                let _ = writeln!(
                    bad,
                    "md-size: {list} line {} is not a row of its form - mend or remove it",
                    at + 1
                );
            }
        }
    }
    out
}

fn baseline_row(v: &Value) -> Option<(String, usize)> {
    Some((
        v["file"].as_str()?.to_owned(),
        usize::try_from(v["bytes"].as_u64()?).ok()?,
    ))
}

fn rolling_row(v: &Value) -> Option<Rolling> {
    Some(Rolling {
        file: v["file"].as_str()?.to_owned(),
        rolls: v["rolls"].as_bool()?,
        task: v["task"].as_str()?.to_owned(),
    })
}

fn baseline(text: &str, bad: &mut String) -> BTreeMap<String, usize> {
    rows(text, BASELINE, bad, baseline_row)
        .into_iter()
        .collect()
}

// Each .md the change adds or edits since `base`, with the path a rename moved it from.
fn touched(root: &Path, base: &str) -> Vec<(String, Option<String>)> {
    let diffed = git_z(
        root,
        &["diff", "--name-status", "-M", "-z", base, "--", "*.md"],
    )
    .unwrap_or_default();
    let mut out = Vec::new();
    let mut fields = diffed.into_iter();
    while let Some(status) = fields.next() {
        let first = fields.next().unwrap_or_default();
        if status.starts_with('R') || status.starts_with('C') {
            let to = fields.next().unwrap_or_default();
            out.push((to, status.starts_with('R').then_some(first)));
        } else {
            out.push((first, None));
        }
    }
    let new = git_z(
        root,
        &[
            "ls-files",
            "--others",
            "--exclude-standard",
            "-z",
            "--",
            "*.md",
        ],
    )
    .unwrap_or_default();
    out.extend(new.into_iter().map(|n| (n, None)));
    out.retain(|(n, _)| root.join(n).is_file());
    out
}

// `rel`'s size at `base`, none where the base holds no such file.
fn base_size(root: &Path, base: &str, rel: &str) -> Option<usize> {
    git_text(root, &["cat-file", "-s", &format!("{base}:{rel}")])
        .trim()
        .parse()
        .ok()
}

fn size(root: &Path, rel: &str) -> usize {
    std::fs::metadata(root.join(rel)).map_or(0, |m| usize::try_from(m.len()).unwrap_or(usize::MAX))
}

// How to split `file`: a feature's request.md by `make request-split` (477 T294), whole dated sections into parts, the GM's
// words never cut; a process ident's history.md rolled over into its `history/` parts (477 T695, `process_idents/history.rs`);
// any other by `other`.
fn split(file: &str, other: &str) -> String {
    if let Some(ident) = file
        .strip_prefix("docs/process/")
        .and_then(|r| r.strip_suffix("/history.md"))
        .filter(|i| !i.contains('/'))
    {
        return format!("roll it over: move its oldest entries whole, each `## ` heading with its bullets, into docs/process/{ident}/history/<nn>.md, the next number from 01 - every reader of the history reads those parts before history.md");
    }
    // a feature's request, in either layout (498 T04)
    let feature = l7r_records::features::lookup::read(file)
        .filter(|r| r.file == "request.md")
        .map(|r| r.unit.name());
    match feature {
        Some(feature) => format!("split it with `make request-split F={}`, its dated sections moved whole into request/ parts", feature.split('-').next().unwrap_or(feature)),
        None => other.to_owned(),
    }
}

// How a feature's plan part rolls over by hand (477 T238, T521): `make plan-split`, its newest sections moved whole into a part listed
// after it; "" for any other file. The open plan.md itself is its writer's to roll (477 T588, [`open_file`]), never judged here.
fn by_hand(file: &str) -> String {
    let short = |feature: &str| feature.split('-').next().unwrap_or(feature).to_owned();
    // a part a section was appended to (477 T521): the same roll-over moves its newest sections into a part listed after it
    let read = l7r_records::features::lookup::read(file);
    let part = read.filter(|r| {
        r.file
            .strip_prefix("plan/")
            .is_some_and(|p| !p.contains('/'))
    });
    match part.map(|r| r.unit.name()) {
        Some(feature) => format!("; a plan part rolls over by hand: `make plan-split F={}`, its newest sections moved whole into a new part listed after it", short(feature)),
        None => String::new(),
    }
}

// THE OPEN FILES THEIR ONE WRITER ROLLS (477 T588): whether `file` is a feature's own `specs/<feature>/plan.md` or `tasks.md`, which
// `make task-add`, `make tick` and a builder write into alone and only the writer onto `staging` (`make file-staged`, the hand-in's
// commit) rolls over, after its merge - so a clone's or a builder's copy past the bar is not judged; their parts are. WHY: each side
// rolled them over itself, into parts named on each side, and 12 of the 27 merge episodes of 2026-12-15 were those parts meeting
// (477 T577); held to the bar here, a side's own filing would be refused past it.
fn open_file(file: &str) -> bool {
    // in either layout (498 T04)
    l7r_records::features::lookup::read(file).is_some_and(|r| {
        matches!(r.unit, l7r_records::features::lookup::Unit::Feature(_))
            && (r.file == "plan.md" || r.file == "tasks.md")
    })
}

// The refusal for one touched file, if any.
fn judge(
    file: &str,
    n: usize,
    listed: &BTreeMap<String, usize>,
    rolling: &[Rolling],
    from: Option<&str>,
    was: Option<usize>,
) -> Option<String> {
    if open_file(file) {
        return None;
    }
    let bytes = with_commas(n);
    let row = listed.get(file).copied();
    if let Some(r) = rolling
        .iter()
        .find(|r| r.file == file || fnmatches(file, &r.file))
    {
        if r.rolls {
            // a merge's overflow, let through once ([`MERGED`], 484 T40), a part the base lacks too (500 T45)
            let merged = was.is_none_or(|w| w <= CAP) && n <= MERGED;
            // a part already over the bar when the check armed holds to its baseline row, as any baseline file does (484 T08)
            let held = row.is_some_and(|b| n <= b);
            return (n > CAP && !merged && !held).then(|| format!("md-size: {file} is {bytes} bytes, over the {}-byte bar, a file of the rolling series {} whose tool rolls over - start its next file at the bar, as its tool does, and write the rest there{}.\n", with_commas(CAP), r.file, by_hand(file)));
        }
        let limit = row.unwrap_or(CAP);
        return (n > limit).then(|| {
            let past = row.map_or_else(|| format!("past the {}-byte bar", with_commas(CAP)), |b| format!("past its recorded {}", with_commas(b)));
            format!("md-size: {file} is {bytes} bytes, {past}: its tool does not roll over yet ({ROLLING}) - append no more here until the roll-over task {} makes it roll over, or build that roll-over now{}.\n", r.task, by_hand(file))
        });
    }
    if let Some(b) = row {
        return (n > b).then(|| format!("md-size: {file} is {bytes} bytes, past the {} bytes {BASELINE} records for it - it may shrink but never grow past that: {}.\n", with_commas(b), split(file, "split it by topic or date, or put what you add in a file of its own")));
    }
    if n <= CAP {
        return None;
    }
    if let Some(old) = from.filter(|o| listed.contains_key(*o)) {
        return Some(format!("md-size: {file} was moved from {old}, whose {BASELINE} row still names {old} - change the row's path to {file} in this change.\n"));
    }
    Some(format!("md-size: {file} is {bytes} bytes, over the {}-byte bar - {}.\n", with_commas(CAP), split(file, &format!("split it into files each within the bar, by topic or by date; a file a tool appends to rolls over instead: declare it in {ROLLING} with its roll-over task"))))
}

// The baseline's rows the base's copy lacks or holds lower, a moved file's row matched to its old path's.
fn raised(
    root: &Path,
    base: &str,
    listed: &BTreeMap<String, usize>,
    moved: &BTreeMap<&str, &str>,
) -> String {
    let spec = format!("{base}:{BASELINE}");
    if base.is_empty() || git_text(root, &["cat-file", "-t", &spec]).trim() != "blob" {
        return String::new();
    }
    let was = baseline(&git_text(root, &["show", &spec]), &mut String::new());
    let mut out = String::new();
    for (file, n) in listed {
        let then = was
            .get(file)
            .or_else(|| moved.get(file.as_str()).and_then(|old| was.get(*old)));
        if then.is_none_or(|t| n > t) {
            let _ = writeln!(out, "md-size: {BASELINE} raises or adds {file} ({} bytes) against the base - the baseline only shrinks: put the row back and split the file instead.", with_commas(*n));
        }
    }
    out
}

fn report(root: &Path) -> Outcome {
    let tracked = git_z(root, &["ls-files", "-z", "--", "*.md"]).unwrap_or_default();
    let mut over: Vec<(usize, &String)> = tracked
        .iter()
        .map(|f| (size(root, f), f))
        .filter(|(n, _)| *n > CAP)
        .collect();
    over.sort_by(|a, b| b.cmp(a));
    let mut out = String::new();
    for (n, f) in &over {
        let _ = writeln!(out, "{:>11}  {f}", with_commas(*n));
    }
    let _ = writeln!(
        out,
        "{} of {} tracked .md file(s) over the {}-byte bar",
        over.len(),
        tracked.len(),
        with_commas(CAP)
    );
    Outcome::out(out)
}

// `l7r-gate check md-size [--report | --all] [--base <rev>]`: the .md a change touched since `--base` (the hand-in's base where
// one is named, else the merge base with `origin/main`), each held to its rule (`make quick`); or with `--all` every tracked .md,
// touched or not, held to it (`make static`, 484 T08).
pub(super) fn cli(args: &[String], root: &Path) -> Outcome {
    let mut base = None;
    let mut all = false;
    let mut at = 0;
    while let Some(a) = args.get(at) {
        match a.as_str() {
            "--report" => return report(root),
            "--all" => {
                all = true;
                at += 1;
                continue;
            }
            "--base" => match args.get(at + 1) {
                // `^{commit}` keeps a rev from reading as an option and asks a commit; one that fails is refused, not the
                // working tree's diff from HEAD with the ratchet skipped (484 T15).
                Some(b) => {
                    let rev = format!("{b}^{{commit}}");
                    let sha = git_text(root, &["rev-parse", "--verify", "--quiet", &rev]);
                    if sha.trim().is_empty() {
                        return Outcome::usage(&format!(
                            "md-size: --base {b} names no commit\n{USAGE}"
                        ));
                    }
                    base = Some(sha.trim().to_owned());
                }
                None => return Outcome::usage(USAGE),
            },
            _ => return Outcome::usage(USAGE),
        }
        at += 2;
    }
    let base = base.unwrap_or_else(|| {
        l7r_gate_core::delta_base::named(root).unwrap_or_else(|| {
            git_text(root, &["merge-base", "HEAD", "origin/main"])
                .trim()
                .to_owned()
        })
    });
    let mut err = String::new();
    let listed = baseline(
        &std::fs::read_to_string(root.join(BASELINE)).unwrap_or_default(),
        &mut err,
    );
    let rolling = rows(
        &std::fs::read_to_string(root.join(ROLLING)).unwrap_or_default(),
        ROLLING,
        &mut err,
        rolling_row,
    );
    for file in listed.keys().filter(|f| !root.join(f).is_file()) {
        let _ = writeln!(err, "md-size: {BASELINE} names {file}, no file - a moved file's row takes its new path, a removed file's row goes.");
    }
    if all {
        // no base to read: a rolling part is judged as one the base lacks, up to [`MERGED`]
        for file in git_z(root, &["ls-files", "-z", "--", "*.md"]).unwrap_or_default() {
            err.extend(judge(
                &file,
                size(root, &file),
                &listed,
                &rolling,
                None,
                None,
            ));
        }
        return if err.is_empty() {
            Outcome::out(String::new())
        } else {
            Outcome::refuse(err)
        };
    }
    let changed = touched(root, if base.is_empty() { "HEAD" } else { &base });
    for (file, from) in &changed {
        err.extend(judge(
            file,
            size(root, file),
            &listed,
            &rolling,
            from.as_deref(),
            // a moved file's by its old path, so one past the bar there is no part the base lacks
            base_size(
                root,
                if base.is_empty() { "HEAD" } else { &base },
                from.as_ref().unwrap_or(file),
            ),
        ));
    }
    let moved: BTreeMap<&str, &str> = changed
        .iter()
        .filter_map(|(f, o)| Some((f.as_str(), o.as_deref()?)))
        .collect();
    err += &raised(root, &base, &listed, &moved);
    if err.is_empty() {
        Outcome::out(String::new())
    } else {
        Outcome::refuse(err)
    }
}

#[cfg(test)]
mod tests;
