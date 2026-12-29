// The review ledger, and every other file `.gitattributes` gives git's `union` merge, carried.
//
// Such a file never conflicts, so no rule of the carry would see it; and where both sides changed one place, union writes ours' lines and
// then theirs', a line both hold among them twice. In the ledger that repeats rows both sides hold, and base rows that stood between
// the commit's additions. So the pick runs with union's driver failing ([`NO_UNION`]; git asks a driver named in its config before its
// built-in one of that name, and the file then stops unmerged with its three stages), and a
// union file both sides changed is merged here:
//
// - the ledger by its rows ([`merged`]): the clone's text whole, less the rows the commit removed, then the rows the commit added that
//   the clone did not gain since the base. A row is the pass it records, by the identity the ledger's own writer uses
//   (`ledger_passes::line_key`: its check and its two cost cells); a line that is no whole row is only itself;
// - the ledger where that rule does not apply (the commit changed a line that is no row, or the clone's text does not end in a row),
//   and every other union file: git's own union of the three stages ([`union`]).
//
// The pulls of main that `scripts/sync-with-main.sh` makes would repeat rows the same way, so they run with union's driver pointed here
// ([`driver`], `karo-gate land --merge-union %O %A %B %P`): the ledger by [`merged`], ours the clone and theirs main; every other union
// file, and the ledger where the rule does not apply, by `git merge-file --union`, which is what git's own driver writes.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use karo_gate_review_ledger::reviews::ledger_passes::line_key;

use karo_gate_core::Reply;

use super::super::unfinished::git;

// The setting that makes git's union driver fail in a pick: a `merge=union` file both sides changed stops unmerged and is merged in
// process.
pub const NO_UNION: &str = "merge.union.driver=false";
// The rule's names, as the carry's last line gives them.
pub(super) const BY_ROW: &str = "each row kept once";
pub(super) const UNION: &str = "git's union";

// Those of `paths` that `.gitattributes` gives git's union merge.
// PROCESS: LOG_ENTRY_IN_ITS_OWN_FILE.committed_log_merges_by_union
pub fn unions(root: &Path, paths: &[&String]) -> Result<HashSet<String>, String> {
    if paths.is_empty() {
        return Ok(HashSet::new());
    }
    let mut args = vec!["-c", "core.quotePath=false", "check-attr", "merge", "--"];
    args.extend(paths.iter().map(|p| p.as_str()));
    let said = git(root, &args)?.1;
    let union = |l: &str| l.strip_suffix(": merge: union").map(str::to_owned);
    Ok(said.lines().filter_map(union).collect())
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

// Whether a line looks like a table's row: the measured table's rows, and its head, which no side adds or removes.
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

// The ledger's three sides merged by row, or why the rule does not apply.
//
// It counts rows against the base, as the carry's end tells a change that is held (`holds_change`): the commit's change is the rows it
// made more frequent than its parent had them (added) and less (removed), wherever they stand, so a row main appended after the
// commit's context is no conflict. The result is the clone's text; of each row the commit removed, only as many of the clone's first
// copies as the commit kept (a doubled row the commit cut to one stays cut, though the clone appended since); then the commit's added
// rows at the table's end, in its order. One the clone gained since the base is left out - matched by the same line first, else by the
// same pass ([`line_key`]) - one of the clone's for one of the commit's.
//
// An added row is matched against what the clone gained, not all it holds, because two passes can share a check and both cost cells, as
// the short units of one wave do. So a row the commit adds is another's only where the clone added that pass beside it. A pass the two
// sides wrote with different `acted on` cells is kept once.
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
    // a part both sides started: the opening they share is taken as the base, so a row both hold is kept once there too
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

// The commit's rows of a month file it wrote at the path the logs left, where the clone holds that file at its new path alone: the new path
// and the clone's text with those rows ([`merged`]). None for any other path, and where the row rule does not apply, which is a hand's. Git
// follows the move by itself while the two texts are half alike, but the month's open part soon grows past twice what it was at the move,
// and then stops as a file changed on one side and deleted on the other.
pub(super) fn follows(root: &Path, path: &str) -> Option<(String, String)> {
    let to = karo_text::logs_dir::moved(path)
        .filter(|to| karo_records::ledger::folder::is_ledger(to))?;
    let names = [
        format!(":1:{path}"),
        format!(":0:{to}"),
        format!(":3:{path}"),
        format!(":2:{path}"),
    ];
    let texts = karo_gate_plan::plan::blobs(root, &names);
    let [Some(base), Some(ours), Some(theirs), None] = &texts[..] else {
        return None;
    };
    Some((to, merged(base, ours, theirs).ok()?))
}

// Each of `unmerged` that [`follows`] the ledger's move, its rows written into the file at the new path and the old path taken away: each
// path settled, with how, and each part the new file rolled over into.
pub(super) fn followed(root: &Path, unmerged: &[String]) -> Result<Vec<(String, String)>, String> {
    let mut done = Vec::new();
    for path in unmerged {
        let Some((to, text)) = follows(root, path) else {
            continue;
        };
        std::fs::write(root.join(&to), text).map_err(super::super::io)?;
        git(root, &["add", "--", &to])?;
        git(root, &["rm", "-q", "-f", "--", path])?;
        done.push((path.clone(), format!("its rows laid into {to}, {BY_ROW}")));
        for part in rolled(root, &[&to], None)? {
            let (at, why) = part.split_once(" (").unwrap_or((&part, ""));
            done.push((at.to_owned(), why.trim_end_matches(')').to_owned()));
        }
    }
    Ok(done)
}

// Each month file of the ledger among `paths` that a merge left past the size bar, rolled over ([`karo_records::ledger::folder::roll`]) and
// staged; each part written, with why. The carry's rules ask it once every conflict is resolved, and the filing's one writer
// (`rust/gate/crates/land_filing/src/file_staged/settled.rs`) asks it for a merge a pull made: a driver ([`driver`]) may write its own path
// alone, so it rolls nothing.
//
// `held` is the commit whose rows stay where they stand while others can move: `staging`'s tip for the filing, whose merged part may hold
// the tree's rows above `staging`'s own. None for the carry, which lays the commit's rows last.
// PROCESS: MARKDOWN_SIZE_CAPPED.ledger_rolled_at_merge
pub fn rolled(root: &Path, paths: &[&str], held: Option<&str>) -> Result<Vec<String>, String> {
    use karo_records::ledger::folder;
    let mut done = Vec::new();
    for path in paths.iter().filter(|p| folder::is_ledger(p)) {
        let name = path.rsplit('/').next().unwrap_or(path);
        // a part `held` lacks holds no row of its own
        let stays = match held {
            Some(rev) => git(root, &["show", &format!("{rev}:{path}")])?,
            None => (1, String::new()),
        };
        let stays = if stays.0 == 0 { &*stays.1 } else { "" };
        let dir = root.join(folder::DIR);
        for part in folder::roll(&dir, name, stays).map_err(super::super::io)? {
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
pub const DRIVER_USAGE: &str = "usage: karo-gate land --merge-union <base> <ours> <theirs> <path>   (git's union driver for the pulls of main: merge.union.driver, 461 T187)";

// `karo-gate land --merge-union %O %A %B %P`: the merge written to `%A`, git's contract, exit 0; exit 1 leaves the path unmerged.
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
    if let Some(text) = karo_records::ledger::folder::is_ledger(path)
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
