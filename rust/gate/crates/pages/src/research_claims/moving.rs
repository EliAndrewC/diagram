// The claims sheet MOVED, the one way that keeps every live claim: `l7r-gate research-claims move --to <dir> [--then <switch>]`, `make
// research-claims-move TO=<dir> [THEN="<switch>"]`. WHY: `rust/guard/tree_rules/src/guards/claims_file_hooks.rs` refuses any copy or move
// of the sheet in a session's Bash, with no escape, and a plain move would lose a claim written while it ran.
//
// The order: (1) the old sheet's lock taken, waiting at most [`HOLD_WAIT_S`] - still held, a claim is being written, and the move refuses
// rather than queue behind it; a last line with no newline (an append not under the lock, cut off) refuses too; (2) the sheet copied to
// `<dir>/<name>.moving`, synced, renamed onto `<dir>/<name>` (one rename, so no reader sees a part-written sheet), the copy read back and
// compared byte for byte, and an empty `<name>.lock` made beside it; (3) the switch (`--then`, the command that points every reader at
// the new path) run by `sh -c` inside the hold - a failed switch leaves the old sheet live and unsealed and the equal copy in place, so a
// rerun reuses it; (4) the old sheet sealed read-only (`a-w`) and the lock released, so a writer that waited on it fails loudly on the
// sealed sheet instead of landing a line no tree reads. A copy already there that differs is refused (it may hold claims made at the new
// place); a sealed sheet with an equal copy is already moved.
//
// THE OWNER AT THE MOVE: a claim's owner is its tree's directory name, so where the claiming tree changes its name with the move, its own
// live claims would refuse it as another session's. `--reown FROM=TO` writes, under the same hold and before the copy, one release line
// and one reclaim line for each (feature, status) of FROM's live claims: `FROM | <f> | Q=<qs> | released by FROM: reowned to TO at the
// claims sheet's move | <date>`, then `TO | <f> | Q=<qs> | <status> | <date>`. Lines rather than an owner alias read in [`super::claim`]:
// the sheet then records the change itself, and no later reader needs a rule. A rerun after a successful move writes nothing: it stops at
// the seal (`already moved`), or, already reading the new path, is refused as naming the sheet's own directory. A rerun after a failed
// switch reowns again and replaces the equal copy it left.
//
// A switch that fails after a reown gives the claims back under the same hold - the inverse pair, released by TO and reclaimed by FROM,
// on the sheet and the copy alike - since the sheet left live is still read by the tree named FROM. So does an error of any step from the
// copy's placement to the switch's start ([`settle`]). Between the reown's lines and those steps nothing can fail: the lines are written
// whole or not at all, and the sheet is not read again.

use std::io::Write as _;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use l7r_records::features::{py_name, py_parent};

// How long the move waits for the old sheet's lock before it refuses: a claim's append holds it for milliseconds, and a test process's
// other threads, forking, hold an inherited copy of a lock's descriptor for as long (a lock taken with no wait at all read as held in 2
// of 52 parallel test runs). GUESS, a knob.
pub const HOLD_WAIT_S: f64 = 2.0;

// What a move ended in: (0 moved or already moved, 1 refused; what is printed).
pub type Moved = (i32, String);

fn refused(why: &str) -> Moved {
    (1, format!("research-claims move: REFUSED - {why}"))
}

fn io(path: &Path) -> impl Fn(std::io::Error) -> String + '_ {
    move |e| format!("{}: {e}", path.display())
}

// The copy at `dest` reads back as `bytes`.
//
// # Errors
//
// It differs, or cannot be read.
pub fn verify(bytes: &[u8], dest: &Path) -> Result<(), String> {
    let back = std::fs::read(dest).map_err(io(dest))?;
    if back == bytes {
        Ok(())
    } else {
        Err(format!(
            "{}: the copy differs from the sheet after its rename ({} bytes against {})",
            dest.display(),
            back.len(),
            bytes.len()
        ))
    }
}

// `bytes` written to `<dest>.moving`, synced, renamed onto `dest` and the directory synced.
fn place(bytes: &[u8], dest: &Path) -> Result<(), String> {
    let temp = PathBuf::from(format!("{}.moving", dest.display()));
    let mut fh = std::fs::File::create(&temp).map_err(io(&temp))?;
    fh.write_all(bytes)
        .and_then(|()| fh.sync_all())
        .map_err(io(&temp))?;
    std::fs::rename(&temp, dest).map_err(io(dest))?;
    let dir = py_parent(dest);
    std::fs::File::open(&dir)
        .and_then(|d| d.sync_all())
        .map_err(io(&dir))
}

// The owner the live claims change to at the move, with what reading them needs: the tree's top (which holds the map of the old page
// names) and the date its lines carry.
pub struct Reown<'a> {
    pub from: &'a str,
    pub to: &'a str,
    pub top: &'a Path,
    pub today: &'a str,
}

// `FROM=TO` read as two distinct owner names a sheet line can carry (no blank, no `|`, no whitespace).
//
// # Errors
//
// Anything else, with the form it wants.
pub fn owners(spec: &str) -> Result<(&str, &str), String> {
    let ok = |n: &str| !n.is_empty() && !n.contains('|') && !n.contains(char::is_whitespace);
    match spec.split_once('=') {
        Some((from, to)) if ok(from) && ok(to) && from != to => Ok((from, to)),
        _ => Err(format!(
            "--reown FROM=TO wants two distinct owner names, e.g. diagram-backlog=coordinator (got {spec:?})"
        )),
    }
}

// `reown.from`'s live claims in `text`, their questions grouped by (feature, status).
type Held = std::collections::BTreeMap<(String, String), Vec<String>>;

fn held_by(text: &str, reown: &Reown) -> Held {
    let held = super::live(&l7r_records::features::splitlines(text), reown.top);
    let mut groups = Held::new();
    for (q, rows) in &held {
        for r in rows.iter().filter(|r| r.owner == reown.from) {
            groups
                .entry((r.feature.clone(), r.status.clone()))
                .or_default()
                .push(q.clone());
        }
    }
    groups
}

// One release line by `from` (`released by <from>: <why>`) and one reclaim line by `to` for each group of `groups`.
fn handed(groups: &Held, from: &str, to: &str, why: &str, today: &str) -> Vec<String> {
    let released = groups.iter().map(|((f, _), qs)| {
        format!(
            "{from} | {f} | Q={} | released by {from}: {why} | {today}",
            qs.join(",")
        )
    });
    let reclaimed = groups
        .iter()
        .map(|((f, status), qs)| format!("{to} | {f} | Q={} | {status} | {today}", qs.join(",")));
    released.chain(reclaimed).collect()
}

// The reown's lines written to `sheet` and added to `bytes`, its content (not read again: a read that failed there would leave the
// claims with TO), and the lines that give them back should the move fail after them: a
// failure leaves the old sheet live, so its claims must stay those of FROM, the tree that still reads it.
// PROCESS: LARGE_FILE_EDITED_BY_TOOL.owner_moved
fn reown_at(
    sheet: &Path,
    bytes: &mut Vec<u8>,
    reown: &Reown,
) -> Result<(usize, Vec<String>), String> {
    let groups = held_by(&String::from_utf8_lossy(bytes), reown);
    let (from, to, today) = (reown.from, reown.to, reown.today);
    let lines = handed(
        &groups,
        from,
        to,
        &format!("reowned to {to} at the claims sheet's move"),
        today,
    );
    if lines.is_empty() {
        return Ok((0, Vec::new()));
    }
    super::append(sheet, &lines)?;
    for line in &lines {
        bytes.extend_from_slice(line.as_bytes());
        bytes.push(b'\n');
    }
    let undo = handed(
        &groups,
        to,
        from,
        &format!("reowned back to {from} - the claims sheet's move failed"),
        today,
    );
    Ok((lines.len() / 2, undo))
}

// The switch `then` run inside the hold: `None` none was given, else its exit status.
fn switch(then: Option<&str>) -> Result<Option<std::process::ExitStatus>, String> {
    let Some(cmd) = then else {
        return Ok(None);
    };
    std::process::Command::new("sh")
        .args(["-c", cmd])
        .status()
        .map(Some)
        .map_err(io(Path::new("sh")))
}

// `undo` (a reown's give-back) appended to the still-live `sheet`, and a copy at `dest` placed again equal to it; what to say of it.
// PROCESS: LARGE_FILE_EDITED_BY_TOOL.owner_moved
fn give_back(sheet: &Path, dest: &Path, undo: &[String]) -> Result<String, String> {
    if undo.is_empty() {
        return Ok(String::new());
    }
    super::append(sheet, undo)?;
    let said = format!("; its {} reowned claim line(s) given back", undo.len() / 2);
    if dest.is_file() {
        let bytes = std::fs::read(sheet).map_err(io(sheet))?;
        if let Err(e) = place(&bytes, dest).and_then(|()| verify(&bytes, dest)) {
            return Err(format!(
                "{e}{said} on the sheet, the copy not placed again to match"
            ));
        }
    }
    Ok(said)
}

// The error `e` raised after the reown, with what giving the claims back ([`give_back`]) said or raised.
fn given_back(e: &str, sheet: &Path, dest: &Path, undo: &[String]) -> String {
    match give_back(sheet, dest, undo) {
        Ok(back) => format!("{e}{back}"),
        Err(also) => format!("{e}; then {also}"),
    }
}

// The steps after the reown, any of which may fail: the copy placed and read back (neither where `equal` says the same bytes already
// stand there), the new lock made and the switch run.
fn settle(
    bytes: &[u8],
    dest: &Path,
    equal: bool,
    then: Option<&str>,
) -> Result<Option<std::process::ExitStatus>, String> {
    if !equal {
        place(bytes, dest)?;
        verify(bytes, dest)?;
    }
    let new_lock = PathBuf::from(format!("{}.lock", dest.display()));
    std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(&new_lock)
        .map_err(io(&new_lock))?;
    switch(then)
}

// A sheet already sealed: moved where `dest` holds its bytes (`equal`), else refused.
fn already_sealed(sheet: &Path, dest: &Path, equal: bool) -> Moved {
    if equal {
        (
            0,
            format!(
                "research-claims move: already moved - {} is sealed and {} holds its bytes",
                sheet.display(),
                dest.display()
            ),
        )
    } else {
        refused(&format!(
            "{} is already sealed and {} does not hold its bytes - compare the two by hand",
            sheet.display(),
            dest.display()
        ))
    }
}

// The sheet at `sheet` moved into `to` as this module's header says, `then` the switch run inside the hold, `reown` the live claims'
// owner changed under it first.
//
// # Errors
//
// What a directory, the lock, a write, the read-back or the seal raised.
// PROCESS: LARGE_FILE_EDITED_BY_TOOL.moved_under_lock
pub fn relocate(
    sheet: &Path,
    to: &Path,
    then: Option<&str>,
    reown: Option<&Reown>,
    hold_wait: f64,
) -> Result<Moved, String> {
    if !sheet.is_file() {
        return Ok(refused(&format!("no sheet at {}", sheet.display())));
    }
    let lock_path = PathBuf::from(format!("{}.lock", sheet.display()));
    let Some(lock) = l7r_os::tool::flock_within(&lock_path, hold_wait).map_err(io(&lock_path))?
    else {
        return Ok(refused(&format!(
            "{} is held past {hold_wait} s: a claim is mid-write - rerun once it is free",
            lock_path.display()
        )));
    };
    let mut bytes = std::fs::read(sheet).map_err(io(sheet))?;
    if !bytes.is_empty() && !bytes.ends_with(b"\n") {
        return Ok(refused(&format!(
            "{}'s last line has no newline: a line is half-written - finish or release it through make research-claim, then rerun",
            sheet.display()
        )));
    }
    std::fs::create_dir_all(to).map_err(io(to))?;
    let dest = to.join(py_name(sheet));
    let here = std::fs::canonicalize(py_parent(sheet)).map_err(io(sheet))?;
    if std::fs::canonicalize(to).map_err(io(to))? == here {
        return Ok(refused(&format!(
            "{} is the sheet's own directory",
            to.display()
        )));
    }
    let sealed = std::fs::metadata(sheet).map_err(io(sheet))?.permissions();
    let there = dest.is_file();
    let mut equal = there && verify(&bytes, &dest).is_ok();
    if sealed.mode() & 0o222 == 0 {
        return Ok(already_sealed(sheet, &dest, equal));
    }
    if there && !equal {
        return Ok(refused(&format!(
            "{} is there and differs from the sheet (it may hold claims made at the new place) - compare the two by hand",
            dest.display()
        )));
    }
    let mut reowned_said = String::new();
    let mut undo = Vec::new();
    if let Some(reown) = reown {
        let (pairs, back) = reown_at(sheet, &mut bytes, reown)?;
        equal &= pairs == 0;
        undo = back;
        reowned_said = format!(
            "; {pairs} claim line(s) reowned from {} to {}",
            reown.from, reown.to
        );
    }
    // every error from here to the switch gives the reown's claims back first, as a failed switch does
    let switched = match settle(&bytes, &dest, equal, then) {
        Ok(None) => "no switch given",
        Ok(Some(ran)) if ran.success() => "the switch run inside the hold",
        Ok(Some(ran)) => {
            let back = give_back(sheet, &dest, &undo)?;
            return Ok(refused(&format!(
                "the switch failed ({ran}): {} is still live and unsealed, the equal copy stays at {}{back} - fix the switch and rerun",
                sheet.display(),
                dest.display()
            )));
        }
        Err(e) => return Err(given_back(&e, sheet, &dest, &undo)),
    };
    let mut seal = sealed;
    seal.set_mode(seal.mode() & !0o222);
    std::fs::set_permissions(sheet, seal).map_err(io(sheet))?;
    drop(lock);
    #[expect(
        clippy::naive_bytecount,
        reason = "one count of one sheet's lines, not worth the bytecount dependency"
    )]
    let lines = bytes.iter().filter(|b| **b == b'\n').count();
    Ok((
        0,
        format!(
            "research-claims move: {lines} line(s), {} bytes, to {} (compared equal), {switched}; the old sheet {} sealed read-only{reowned_said}",
            bytes.len(),
            dest.display(),
            sheet.display()
        ),
    ))
}

#[cfg(test)]
mod tests;
