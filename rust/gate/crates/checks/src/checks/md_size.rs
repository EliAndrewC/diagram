// The size bar on every tracked .md: none grows past what a session or the GM can read. `make quick` judges the .md a change touches,
// `make static` (`--all`) every tracked .md. A run is recorded by `usage_log` under `USAGE_LOG_TOOL`.
//
// THE FOUR RULES, on each .md judged (a removed one is not): a file on neither list may not cross the bar; a file in [`BASELINE`], which
// holds those that were over the bar when the check began, may not grow past its row's bytes, and may shrink and regrow to them; a file
// [`ROLLING`] declares whose tool does not roll over yet (`rolls` false) follows those two, its message naming its roll-over `task`; each
// file of a series whose tool rolls over (`rolls` true) is held within the bar, but for its baseline row and a merge's overflow
// ([`MERGED`]). A feature's open `plan.md` is not judged ([`open_file`]), and a process
// decision's `history.md`, rolled over by the same writers, passes up to a merge's overflow.
//
// A file moved by `git mv` keeps its row, the row's path changed in the same change. The baseline only shrinks against the change's base,
// as `rust/gate/crates/process_checks/process-citation-baseline.jsonl` does. `--report` lists every tracked .md over the bar, judging nothing.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use serde_json::Value;

use super::rust_tooling::fnmatches;
use super::{git_text, git_z, Outcome};

pub(super) const USAGE_LOG_TOOL: &str = "check-md-size";
// The bar, shared with the decision quiz, whose parts are held to it. The tools that roll a file over read the same number as `MD_BOUND`
// (`rust/guard/shared/records/src/features/archive.rs`).
use super::MD_SIZE_CAP as CAP;
// One row `{"file","bytes"}` per .md that was over the bar when the check began.
use karo_records::features::archive::history_parts;
pub(super) use karo_records::features::archive::size_row::BASELINE;
use karo_records::features::lookup::{features, read, At, Feature, Which};
use karo_records::features::spec_dir::placed;
use karo_records::features::stood::Stood;
// One row `{"file","rolls","task"}` per file or series a tool appends to, `file` a path or a glob (`*` crosses `/`).
// PROCESS: MARKDOWN_SIZE_CAPPED.appender_rolls
pub(super) const ROLLING: &str = "rust/gate/crates/checks/md-rolling.jsonl";
// What a file of a rolling series whose tool rolls over may reach once, where its base copy was within the bar. Two sides that each append
// within the bar to one part are merged by row (the carry's `ledger::merged`, the `--merge-union` driver of `scripts/sync-with-main.sh`,
// `scripts/take-tip.sh`) into a part that may be over it, and the next append rolls over. With each side's copy within the bar, their
// merge holds at most both: twice the bar. A part already over the bar at the base gets no such allowance: a change that touches it must
// bring it within the bar or its baseline row, so a tool that stopped rolling is refused on its second change. A part the base lacks is one
// both sides may have appended to since it was born, so it is read as within the bar there. The carry's merges and the filing onto
// `staging` (whose own ask, `--filing`, judges no part of the ledger) roll a review-ledger part over themselves (`rust/gate/crates/land_carry/src/carry/ledger.rs`, `rolled`); a pull's merge in a
// clone does not, since its driver writes one path alone. The check cannot tell a merge from an append, so an append up to this size passes
// once too.
// PROCESS: MARKDOWN_SIZE_CAPPED.merge_passes_once
const MERGED: usize = 2 * CAP;
const USAGE: &str = "usage: karo-gate check md-size [--report | --all] [--base <rev>] [--filing]\n";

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

// The baseline's rows, each file at the path it stands at now: a row names a feature's by its number, as the rolling list's do.
fn baseline(homes: &[Feature], text: &str, bad: &mut String) -> BTreeMap<String, usize> {
    rows(text, BASELINE, bad, baseline_row)
        .into_iter()
        .map(|(file, bytes)| (placed(homes, &file), bytes))
        .collect()
}

// Each .md the change adds or edits since `base`, with the path a move took it from: a feature's file by where
// its feature stood ([`Stood`]), which a move too large for git to pair needs, any other as git pairs it.
fn touched(root: &Path, base: &str) -> Vec<(String, Option<String>)> {
    let since = karo_base::untracked::since(root, base);
    let mut args = vec!["diff", "--name-status", "-M", "-z"];
    args.extend(since.iter().map(String::as_str));
    args.extend(["--", "*.md"]);
    let diffed = git_z(root, &args).unwrap_or_default();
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
    let new = karo_base::untracked::under(root, &["*.md"]);
    // a diff against a tree read whole names a new file itself
    let told: BTreeSet<String> = out.iter().map(|(n, _)| n.clone()).collect();
    let untold = new.into_iter().filter(|n| !told.contains(n));
    out.extend(untold.map(|n| (n, None)));
    out.retain(|(n, _)| root.join(n).is_file());
    let stood = Stood::at(root, base);
    let moved: Vec<Option<String>> = out.iter().map(|(n, _)| stood.path(n)).collect();
    if moved.iter().any(Option::is_some) {
        let names = ["ls-tree", "-r", "-z", "--name-only", "--full-tree", base];
        let held: BTreeSet<String> = git_z(root, &names).into_iter().flatten().collect();
        for ((_, from), old) in out.iter_mut().zip(moved) {
            *from = old.filter(|o| held.contains(o)).or(from.take());
        }
    }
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

// How to split `file`: a feature's request.md by `make request-split`, whole dated sections into parts, the GM's words never cut; a
// process ident's history.md rolled over into its `history/` parts; any other by `other`.
fn split(file: &str, other: &str) -> String {
    if let Some(ident) = file
        .strip_prefix("docs/process/")
        .and_then(|r| r.strip_suffix("/history.md"))
        .filter(|i| !i.contains('/'))
    {
        return format!("roll it over: move its oldest entries whole, each `## ` heading with its bullets, into docs/process/{ident}/history/<nn>.md, the next number from 01 - every reader of the history reads those parts before history.md");
    }
    // a feature's request, wherever the feature's directory stands
    let feature = karo_records::features::lookup::read(file)
        .filter(|r| r.file == "request.md")
        .map(|r| r.unit.name());
    match feature {
        Some(feature) => format!("split it with `make request-split F={}`, its dated sections moved whole into request/ parts", feature.split('-').next().unwrap_or(feature)),
        None => other.to_owned(),
    }
}

// How a part of a feature's plan rolls over by hand: `make plan-split`, its newest sections moved whole into a part listed after it; ""
// for any other file. The open plan.md is its writer's to roll and is never judged ([`open_file`]).
fn by_hand(file: &str) -> String {
    let short = |feature: &str| feature.split('-').next().unwrap_or(feature).to_owned();
    // a section can be appended to a part as well as to plan.md, and then the part is what passes the bar
    let read = karo_records::features::lookup::read(file);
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

// THE OPEN FILE ITS ONE WRITER ROLLS: whether `file` is a feature's own `specs/open/features/<feature>/plan.md`. A builder writes into it,
// and only the writer onto `staging` (`make file-staged`, the hand-in's commit) rolls it over, after its merge. So a copy past the bar is
// not judged, though its parts are. WHY: if each side rolled it over itself, the numbered parts of the two sides would collide when they
// merge; and if it were held to the bar here, a side's own filing would be refused.
// PROCESS: MARKDOWN_SIZE_CAPPED.one_writer_rolls
fn open_file(file: &str) -> bool {
    // wherever the feature's directory stands
    karo_records::features::lookup::read(file).is_some_and(|r| {
        matches!(r.unit, karo_records::features::lookup::Unit::Feature(_)) && r.file == "plan.md"
    })
}

// The refusal for one touched file, if any.
// PROCESS: MARKDOWN_SIZE_CAPPED.bar_refused
fn judge(
    file: &str,
    n: usize,
    listed: &BTreeMap<String, usize>,
    rolling: &[Rolling],
    from: Option<&str>,
    was: Option<usize>,
) -> Option<String> {
    if open_file(file) || (history_parts::ident_dir(file).is_some() && n <= MERGED) {
        return None;
    }
    let bytes = with_commas(n);
    let row = listed.get(file).copied();
    if let Some(r) = rolling
        .iter()
        .find(|r| r.file == file || fnmatches(file, &r.file))
    {
        if r.rolls {
            // a merge's overflow, let through once ([`MERGED`]), for a part the base lacks too
            let merged = was.is_none_or(|w| w <= CAP) && n <= MERGED;
            // PROCESS: MARKDOWN_SIZE_CAPPED.moved_part_not_grown
            // a part already over the bar when the check began holds to its baseline row, as any baseline file does, and one whose
            // feature moved to the size it had there: a move adds nothing to it
            let held = row.is_some_and(|b| n <= b)
                || from.is_some_and(|o| feature_moved(o, file)) && was.is_some_and(|w| n <= w);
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

// Whether `new` is the file `old` of the same feature, in the folder of `specs/` the feature moved to.
fn feature_moved(old: &str, new: &str) -> bool {
    let named = |p| read(p).map(|r| (r.unit.name().to_owned(), r.file.to_owned()));
    old != new && named(new).is_some_and(|n| named(old) == Some(n))
}

// The baseline's rows the base's copy lacks or holds lower, a moved file's row matched to its old path's.
// PROCESS: MARKDOWN_SIZE_CAPPED.baseline_shrinks
fn raised(
    root: &Path,
    homes: &[Feature],
    base: &str,
    listed: &BTreeMap<String, usize>,
    moved: &BTreeMap<&str, &str>,
) -> String {
    let text = Some(base).filter(|b| !b.is_empty());
    let text = text.and_then(|b| karo_gate_core::record::repo::git_show(root, b, BASELINE));
    let Some(text) = text else {
        return String::new();
    };
    let was = baseline(homes, &text, &mut String::new());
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

// `karo-gate check md-size [--report | --all] [--base <rev>] [--filing]`: the .md a change touched since `--base` (by default the hand-in's base
// where one is named, else the merge base with `origin/main`), each held to its rule (`make quick`); or with `--all` every tracked .md,
// touched or not (`make static`).
// `--filing` leaves out the review ledger's parts: a filing asks before its one writer rolls them over, and a tree that merged `staging`
// in more than once holds several sides' rows in one part, past even [`MERGED`].
pub(super) fn cli(args: &[String], root: &Path) -> Outcome {
    let mut base = None;
    let mut all = false;
    let mut filing = false;
    let mut at = 0;
    while let Some(a) = args.get(at) {
        match a.as_str() {
            "--report" => return report(root),
            "--all" => {
                all = true;
                at += 1;
                continue;
            }
            // PROCESS: MARKDOWN_SIZE_CAPPED.ledger_rolled_at_merge
            "--filing" => {
                filing = true;
                at += 1;
                continue;
            }
            "--base" => match args.get(at + 1) {
                // `^{commit}` keeps a rev from being read as an option and asks for a commit. One that fails is refused: an empty base
                // would diff the working tree from HEAD and skip the check that the baseline only shrinks.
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
    let base = base.unwrap_or_else(|| karo_gate_core::delta_base::of(root));
    let mut err = String::new();
    let homes = features(At::Tree(root), Which::All).unwrap_or_default();
    let listed = baseline(
        &homes,
        &std::fs::read_to_string(karo_text::settings_dir::at(root, BASELINE)).unwrap_or_default(),
        &mut err,
    );
    let mut rolling = rows(
        &std::fs::read_to_string(karo_text::settings_dir::at(root, ROLLING)).unwrap_or_default(),
        ROLLING,
        &mut err,
        rolling_row,
    );
    for series in &mut rolling {
        series.file = placed(&homes, &series.file);
    }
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
    let since = if base.is_empty() { "HEAD" } else { &base };
    let changed = touched(root, since);
    let left = |file: &str| filing && karo_records::ledger::folder::is_ledger(file);
    for (file, from) in changed.iter().filter(|(file, _)| !left(file)) {
        let bytes = size(root, file);
        // asked for a file past the bar alone, the one kind it decides: a change can touch thousands
        let was = (bytes > CAP).then(|| base_size(root, since, from.as_ref().unwrap_or(file)));
        err.extend(judge(
            file,
            bytes,
            &listed,
            &rolling,
            from.as_deref(),
            // a moved file is asked of the base by its old path, so that one already past the bar is not taken for a part the base lacks
            was.flatten(),
        ));
    }
    let moved: BTreeMap<&str, &str> = changed
        .iter()
        .filter_map(|(f, o)| Some((f.as_str(), o.as_deref()?)))
        .collect();
    err += &raised(root, &homes, &base, &listed, &moved);
    let told = super::builder_steps::told(root, since, &changed);
    if err.is_empty() {
        Outcome::out(told)
    } else {
        Outcome::refuse(err + &told)
    }
}

#[cfg(test)]
mod tests;
