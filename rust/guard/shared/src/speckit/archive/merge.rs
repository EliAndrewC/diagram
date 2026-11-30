//! THE ARCHIVE'S MERGE RULE (464 T133): two ticks on two branches each number their new parts after the parts they see
//! ([`super::place`]: `parts.len() + 1`), so both make the same sequence number - their files apart (`093-T240-T240.md`,
//! `093-T92-T92.md`), the index and the note conflicting. Resolved here, for a merge or a pick stopped on a feature's
//! `archive/index.json` or `archive/INDEX.md`: the INCOMING side's parts (stage 3 - `origin/main` in every merge of main: the handout's
//! base, the take into `staging`, the lane's prefix, the pulls) keep their names, since main has published them; each part the
//! stopped side (stage 2) added, in a record where the incoming side added parts too, is renamed (`git mv`) to the next sequence
//! after every part either side holds, its header line's `part <n>` with it; the index is the incoming side's with the stopped
//! side's parts and tasks added under their new names, and the note is written again from it.
//!
//! WHY: on 2026-11-30 the lane's tick on main (5d4de080dd: 461 T240, T193 as tasks-done 093 and 094) and the coordinator's tick of
//! 461 T92 on staging (093) collided, so `origin/main` would not merge onto `develop` and no builder tree was handed out until the
//! session renumbered T92's part 095 by hand (2901fef6cb), which this rule reproduces. A part's name is for a reader's eye; a tool
//! finds a task by the index alone ([`super`]'s doc), so the rename moves nothing a tool reads but the index it rewrites.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{json, Value};

use super::{git, io, note_text, strings, DIR, INDEX, NOTE, RECORDS, REVIEW};

/// The rule's name, as a resolver reports it.
pub const RULE: &str =
    "the archive's merge: the incoming side's parts kept, the other's renumbered after them, both indexes";

/// The feature directory (`specs/<feature>`) of an archive index or note path, none for any other path.
fn feature_of(path: &str) -> Option<&str> {
    [INDEX, NOTE]
        .iter()
        .find_map(|tail| path.strip_suffix(&format!("/{tail}")))
        .filter(|d| d.strip_prefix("specs/").is_some_and(|f| !f.contains('/')))
}

/// A part's sequence number (`tasks-done/093-T92-T92.md` -> 93), 0 for a name with none.
fn seq(part: &str) -> usize {
    part.rsplit('/')
        .next()
        .and_then(|f| f.split('-').next())
        .and_then(|n| n.parse().ok())
        .unwrap_or(0)
}

/// Why git did not start: its error alone.
#[expect(
    clippy::needless_pass_by_value,
    reason = "map_err hands the error over by value"
)]
fn spawn_failed(e: std::io::Error) -> String {
    e.to_string()
}

/// Run git in `root`: its stdout where it succeeds, none where it fails and `may_fail`, else an error naming the call.
fn run(root: &Path, args: &[&str], may_fail: bool) -> Result<Option<String>, String> {
    let said = git(root, args).map_err(spawn_failed)?;
    if said.status.success() {
        return Ok(Some(String::from_utf8_lossy(&said.stdout).into_owned()));
    }
    if may_fail {
        return Ok(None);
    }
    Err(format!(
        "git {} failed: {}",
        args.join(" "),
        String::from_utf8_lossy(&said.stderr).trim()
    ))
}

/// The merged index of one feature, and the stopped side's parts renamed (old name -> new name), from the three sides' indexes.
fn merged(base: &Value, ours: &Value, theirs: &Value) -> (Value, BTreeMap<String, String>) {
    let mut out = theirs.clone();
    let mut renamed = BTreeMap::new();
    for record in RECORDS.into_iter().chain([REVIEW]) {
        let had = strings(&base["parts"][record]);
        let mut parts = strings(&theirs["parts"][record]);
        let mine = strings(&ours["parts"][record]);
        let collide = parts.iter().any(|p| !had.contains(p));
        let mut next = parts.iter().chain(&mine).map(|p| seq(p)).max().unwrap_or(0);
        let added: Vec<&String> = mine
            .iter()
            .filter(|p| !had.contains(p) && !parts.contains(p))
            .collect();
        for part in added {
            let mut name = part.clone();
            if collide {
                next += 1;
                let (dir, file) = part.rsplit_once('/').unwrap_or(("", part));
                let rest = file.split_once('-').map_or(file, |(_, r)| r);
                name = format!("{dir}/{next:03}-{rest}");
                renamed.insert(part.clone(), name.clone());
            }
            parts.push(name);
        }
        if !parts.is_empty() {
            out["parts"][record] = json!(parts);
        }
        for (task, named) in ours["tasks"][record].as_object().into_iter().flatten() {
            let slot = &mut out["tasks"][record][task];
            let mut list = strings(slot);
            for p in strings(named) {
                let p = renamed.get(&p).cloned().unwrap_or(p);
                if !list.contains(&p) {
                    list.push(p);
                }
            }
            *slot = json!(list);
        }
    }
    if let (Some(o), Some(m)) = (out.as_object_mut(), ours.as_object()) {
        for (k, v) in m {
            o.entry(k.clone()).or_insert_with(|| v.clone());
        }
    }
    (out, renamed)
}

/// A part renamed in feature directory `d`'s archive (`git mv`), its header line's `part <old>` made `part <new>`, and staged.
fn rename(root: &Path, d: &str, from: &str, to: &str) -> Result<(), String> {
    let (a, b) = (format!("{d}/{DIR}/{from}"), format!("{d}/{DIR}/{to}"));
    run(root, &["mv", "--", &a, &b], false)?;
    let path = root.join(&b);
    let text = io(Path::new(&b), std::fs::read_to_string(&path))?;
    let was = format!(", part {} (", seq(from));
    let (head, body) = text.split_once('\n').unwrap_or((&text, ""));
    if head.starts_with("# ") && head.contains(&was) {
        let head = head.replacen(&was, &format!(", part {} (", seq(to)), 1);
        io(
            Path::new(&b),
            std::fs::write(&path, format!("{head}\n{body}")),
        )?;
        run(root, &["add", "--", &b], false)?;
    }
    Ok(())
}

/// Every feature's archive index and note among `unmerged` (repository-relative paths of the stopped merge or pick in `root`)
/// resolved by the rule (the module's doc), written and staged: each path resolved, with what was done. A path of no archive is
/// left to its caller.
///
/// # Errors
/// A side's index that is not JSON, or a git call or file write that fails.
pub fn resolve(root: &Path, unmerged: &[String]) -> Result<Vec<(String, String)>, String> {
    let mut features: Vec<&str> = unmerged.iter().filter_map(|p| feature_of(p)).collect();
    features.dedup();
    let mut done = Vec::new();
    for d in features {
        let at = format!("{d}/{INDEX}");
        let side = |n: u8| -> Result<Value, String> {
            run(root, &["show", &format!(":{n}:{at}")], true)?.map_or(Ok(json!({})), |t| {
                serde_json::from_str(&t).map_err(|e| format!("{at} (stage {n} is not JSON: {e})"))
            })
        };
        let (index, renamed) = if unmerged.contains(&at) {
            merged(&side(1)?, &side(2)?, &side(3)?)
        } else {
            (side(0)?, BTreeMap::new())
        };
        for (from, to) in &renamed {
            rename(root, d, from, to)?;
        }
        let dir = root.join(d);
        let pretty = serde_json::to_string_pretty(&index).unwrap_or_default() + "\n";
        io(Path::new(&at), std::fs::write(dir.join(INDEX), pretty))?;
        let feature = d.rsplit('/').next().unwrap_or(d);
        let note = format!("{d}/{NOTE}");
        let text = note_text(&dir, feature, &index);
        io(Path::new(&note), std::fs::write(dir.join(NOTE), text))?;
        run(root, &["add", "--", &at, &note], false)?;
        let moved: Vec<String> = renamed.iter().map(|(f, t)| format!("{f} -> {t}")).collect();
        let what = if moved.is_empty() {
            RULE.to_owned()
        } else {
            format!("{RULE}; renumbered {}", moved.join(", "))
        };
        for p in [at, note] {
            if unmerged.contains(&p) {
                done.push((p, what.clone()));
            }
        }
    }
    Ok(done)
}

#[cfg(test)]
mod tests;
