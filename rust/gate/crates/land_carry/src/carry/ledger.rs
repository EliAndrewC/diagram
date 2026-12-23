// The review ledger, and every other file `.gitattributes` gives git's `union` merge, carried (461 T149).
//
// WHY: `docs/records/review-ledger/*.md merge=union` (the one file `docs/records/review-ledger.md` before 484 T04) never conflicts, so no rule of the carry ever saw it - and union, where both sides changed
// one place, writes ours' lines and then theirs', a line both hold among them twice. Measured 2026-11-28 on the real pair: 461
// T101's done commit 8ebe07a70c (five rows added to its parent 3a02076f82's ledger - its own two plan review rows, and three its
// tree's push had written that main's landing wrote too) onto 2388e7c4ba: `git merge-file --union` of the three files gives 10,720
// lines where its re-application 2b28bbcc72 holds 10,715 - the three rows main held, and two BASE rows that stood between the
// commit's additions (the 9-block and 28-block plan reviews), all five a second time.
//
// So the pick runs with union's driver failing ([`NO_UNION`]; git asks a driver named in its config before its built-in of that
// name, probed 2026-11-28 on git 2.53: the file stops unmerged with its three stages), as it runs with the plan review record's
// (451 T495), and a union file both sides changed is merged here:
//
// - the LEDGER by its rows ([`merged`]): the clone's text whole, less the rows the commit removed, then the rows the commit added
//   that the clone did not gain since the base - a row being the pass it records, the ledger's writer's own identity
//   (`ledger_passes::line_key`: its check and its two cost cells; a line that is no whole row, itself);
// - the ledger where that rule does not apply (the commit changed a line that is no row, or the clone's text does not end in a
//   row), and every other union file: git's own union of the three stages ([`union`]), the text the pick gave before.
//
// Label: the easier route (the record is silent on a merge); who chose: 461 T149's builder, from the task's line "keep a row once".
//
// THE PULLS' DRIVER (461 T187): `scripts/sync-with-main.sh`'s two pulls of main (sync-in's, and take-tip's merge in its place; the
// push's locked pull) still merged by git's union - 2026-11-28's 65ebf1d46b, a pull of dfdb115a6d, wrote three block-review rows
// a second time - so they run with union's driver pointed here ([`driver`], `l7r-gate land --merge-union %O %A %B %P`): the ledger
// by [`merged`], ours the clone and theirs main; every other union file, and the ledger where the rule does not apply, by
// `git merge-file --union`, what git's own driver writes.

use std::collections::HashMap;
use std::path::Path;

use l7r_gate_reviews::reviews::ledger_passes::line_key;

use l7r_gate_core::Reply;

use super::super::unfinished::git;

// The pick's union driver, failing: a `merge=union` file both sides changed stops unmerged and is merged in process.
pub const NO_UNION: &str = "merge.union.driver=false";
// The rule's names, as the carry's last line gives them.
pub(super) const BY_ROW: &str = "each row kept once";
pub(super) const UNION: &str = "git's union";

// Does `.gitattributes` give `path` git's union merge?
pub(super) fn is_union(root: &Path, path: &str) -> Result<bool, String> {
    let said = git(root, &["check-attr", "merge", "--", path])?.1;
    Ok(said.trim_end().ends_with(": merge: union"))
}

// `git merge-file -p --union` of the three stages' files (base, ours, theirs): what the pick's own union driver writes.
pub(super) fn union(root: &Path, files: &[String]) -> Result<String, String> {
    let args = [
        "merge-file",
        "-p",
        "--union",
        &files[1],
        &files[0],
        &files[2],
    ];
    Ok(git(root, &args)?.1)
}

// A row of a table, by its look: the measured table's rows, and its head and rule, which no side adds or removes.
fn row(line: &str) -> bool {
    line.starts_with("| ")
}

fn counts<'t>(lines: &[&'t str]) -> HashMap<&'t str, usize> {
    let mut m = HashMap::new();
    for l in lines {
        *m.entry(*l).or_default() += 1;
    }
    m
}

// The lines of `side` beyond the `base`'s count of each, in `side`'s order: what it added, an added copy of a line the base holds
// counted as the later one.
fn gained<'t>(base: &HashMap<&str, usize>, side: &[&'t str]) -> Vec<&'t str> {
    let mut seen: HashMap<&str, usize> = HashMap::new();
    let mut out = Vec::new();
    for l in side {
        let n = seen.entry(*l).or_default();
        *n += 1;
        if *n > base.get(l).copied().unwrap_or(0) {
            out.push(*l);
        }
    }
    out
}

// The ledger's three sides merged by row - or why the rule does not apply.
//
// BY COUNTS AGAINST THE BASE, as the carry's end reads a change held (`holds_change`, 461 T73): the commit's change is the rows it
// made more frequent than its parent had them (added) and less (removed), wherever they stand, so a row main appended after the
// commit's context is no conflict. The result is the clone's text; of each row the commit removed, only as many of the clone's
// first copies as the commit kept (a doubled row the commit cut to one stays cut, though the clone appended since); then the
// commit's added rows at the table's end, in its order, each one the clone gained since the base left out - the same line first,
// else the same pass ([`line_key`]) - one of the clone's for one of the commit's.
//
// WHY AGAINST WHAT THE CLONE GAINED, not all it holds: two passes can share a check and both cost cells (2026-11-28, the tree's
// ledger: 16 rows whose key an earlier row of another subject holds, short units of one wave - `5 s | 14k in (10k cached) / 0.6k
// out`), so a row the commit adds is another's only where the clone added that pass beside it; 58 more rows are a pass written
// twice with another `acted on` cell (451 T105's), which this keeps once.
pub fn merged(base: &str, ours: &str, theirs: &str) -> Result<String, String> {
    let (b, o, t): (Vec<&str>, Vec<&str>, Vec<&str>) = (
        base.lines().collect(),
        ours.lines().collect(),
        theirs.lines().collect(),
    );
    let prose = |side: &[&str]| -> Vec<String> {
        side.iter()
            .filter(|l| !row(l))
            .map(|l| (*l).to_owned())
            .collect()
    };
    // a part both sides started (500 T97): what they share of its opening is the base, so a row both hold is kept once there too
    let opening = prose(&o);
    let b: Vec<&str> = if base.is_empty() && opening == prose(&t) {
        opening.iter().map(String::as_str).collect()
    } else {
        b
    };
    if prose(&b) != prose(&t) {
        return Err("the commit changed a line of the ledger that is no row".to_owned());
    }
    if !o.last().is_some_and(|l| row(l)) || !ours.ends_with('\n') {
        return Err("the clone's ledger does not end in a row".to_owned());
    }
    let (was, is) = (counts(&b), counts(&t));
    let mut kept: HashMap<&str, usize> = HashMap::new();
    let mut out = String::new();
    for l in &o {
        let n = kept.entry(*l).or_default();
        *n += 1;
        let (before, after) = (
            was.get(l).copied().unwrap_or(0),
            is.get(l).copied().unwrap_or(0),
        );
        if after < before && *n > after {
            continue;
        }
        out += l;
        out.push('\n');
    }
    let mut new: Vec<Option<&str>> = gained(&was, &o).into_iter().map(Some).collect();
    let mut added: Vec<Option<&str>> = gained(&was, &t).into_iter().map(Some).collect();
    // the same line first, so one of two passes sharing a key is paired with itself, never with the other
    for same_line in [true, false] {
        for row in &mut added {
            let Some(line) = *row else { continue };
            let held = new.iter_mut().find(|n| match (**n, same_line) {
                (None, _) => false,
                (Some(n), true) => n == line,
                (Some(n), false) => line_key(n).is_some_and(|k| Some(k) == line_key(line)),
            });
            if let Some(held) = held {
                (*held, *row) = (None, None);
            }
        }
    }
    for line in added.into_iter().flatten() {
        out += line;
        out.push('\n');
    }
    Ok(out)
}

// THE PART A MERGE LEFT PAST THE BAR ROLLED OVER BY THE MERGE ITSELF (500 T97): each month file of `paths` in `root` brought back within
// the bar ([`l7r_records::ledger::folder::roll`]) and staged; each part written, with why. Asked by the carry's rules once every
// conflict is resolved (a pick, a hand-in, a filing's replay, the taking of main), and by the filing's one writer
// (`file_staged/settled.rs`) for a merge a pull made: a driver ([`driver`]) may write its own path alone, so it rolls nothing.
pub fn rolled(root: &Path, paths: &[&str]) -> Result<Vec<String>, String> {
    use l7r_records::ledger::folder;
    let mut done = Vec::new();
    for path in paths.iter().filter(|p| folder::is_ledger(p)) {
        let name = path.rsplit('/').next().unwrap_or(path);
        for part in folder::roll(&root.join(folder::DIR), name).map_err(super::super::io)? {
            let at = format!("{}/{part}", folder::DIR);
            git(root, &["add", "--", &at])?;
            done.push(format!(
                "{at} (the rows of {name} past the bar rolled over)"
            ));
        }
    }
    Ok(done)
}

// The driver's usage, as `.git/config` names it (scripts/sync-with-main.sh).
pub const DRIVER_USAGE: &str = "usage: l7r-gate land --merge-union <base> <ours> <theirs> <path>   (git's union driver for the pulls of main: merge.union.driver, 461 T187)";

// `l7r-gate land --merge-union %O %A %B %P`: the merge written to `%A`, git's contract, exit 0; exit 1 leaves the path unmerged.
// The ledger by row where [`merged`] applies, else - and for every other union file - `git merge-file --union` in place.
#[must_use]
pub fn driver(args: &[String]) -> Reply {
    let reply = |stderr: String, code| Reply {
        stdout: String::new(),
        stderr,
        code,
    };
    let [base, ours, theirs, path] = args else {
        return reply(format!("{DRIVER_USAGE}\n"), 2);
    };
    let read = |p: &str| std::fs::read_to_string(p).ok();
    let by_row = || merged(&read(base)?, &read(ours)?, &read(theirs)?).ok();
    if let Some(text) = l7r_records::ledger::folder::is_ledger(path)
        .then(by_row)
        .flatten()
    {
        return match std::fs::write(ours, text) {
            Ok(()) => reply(String::new(), 0),
            Err(e) => reply(format!("land --merge-union: cannot write {ours}: {e}\n"), 1),
        };
    }
    match git(
        Path::new("."),
        &["merge-file", "--union", ours, base, theirs],
    ) {
        Ok((0, _)) => reply(String::new(), 0),
        Ok((_, why)) | Err(why) => reply(
            format!(
                "land --merge-union: git merge-file --union of {path} failed: {}\n",
                why.trim()
            ),
            1,
        ),
    }
}

#[cfg(test)]
pub mod tests;
