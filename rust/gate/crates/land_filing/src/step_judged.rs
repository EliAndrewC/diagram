// A READER'S VERDICT ON A BUILDER'S STEP, FILED BY THE COMMAND THAT RECORDS IT (`make builder-step-judged`, `karo-gate land --step-judged STEP
// VERDICT BY KEY`). The verdict is put on `staging`'s own row, from a scratch tree at its tip, in a commit of its own: no tree of the caller's is
// read or moved, and no answers of a fix by hand are asked, since nobody made one ([`SUBJECT`], a form `hand_fix/unanswered.rs` knows).
//
// A row whose answers `staging` does not hold is one still on its way in the caller's tree. With no `KEY` its verdict is written there, to
// go in with the row; with one, which is the lane's runner's way, it is refused, since the answers it was given on are gone.
// PROCESS: BUILDER_STEP_WEIGHED.verdict_files_itself
//
// A refusal, filed now or before, also puts the task that takes the step out next ([`removal`]).

use std::path::Path;

use karo_gate_checks::checks::builder_steps::readers::{judged, key_of, PATH};
use karo_gate_core::record::repo::{git_show, utc_now};
use karo_gate_core::Reply;
use karo_gate_land_base::scratch_tree;

use super::branches::STAGING;
use super::file_staged::file_rows;
use super::unfinished::git;

mod removal;

// What each such commit's subject opens with.
pub const SUBJECT: &str = "builder-steps: ";

fn reply(code: i32, words: &str) -> Reply {
    let line = format!("builder-step-judged: {words}\n");
    let (stdout, stderr) = if code == 0 {
        (line, String::new())
    } else {
        (String::new(), line)
    };
    Reply {
        stdout,
        stderr,
        code,
    }
}

// The verb: `words` are the step, `adopt` or `refuse`, the reader's id and the key, "" where the caller gives none.
#[must_use]
pub fn cli(tree: &Path, words: &[String]) -> Reply {
    let [step, verdict, by, key] = words else {
        return reply(2, "a step, a verdict, the reader's id and a key are wanted");
    };
    if verdict != "adopt" && verdict != "refuse" {
        return reply(2, "VERDICT is adopt or refuse");
    }
    let theirs = git_show(tree, STAGING, PATH).unwrap_or_default();
    let own = || std::fs::read_to_string(tree.join(PATH)).unwrap_or_default();
    let key = if key.is_empty() {
        // the reader read the row that stands in the caller's tree
        match key_of(&own(), step) {
            Some(key) if key_of(&theirs, step).as_ref() == Some(&key) => key,
            _ => return in_tree(tree, [step, verdict, by]),
        }
    } else {
        key.clone()
    };
    match filed(tree, (step, &key), (verdict, by)) {
        Ok(said) if verdict == "refuse" => {
            let now = git_show(tree, STAGING, PATH).unwrap_or_default();
            reply(0, &(said + &removal::placed(tree, &now, step, &utc_now())))
        }
        Ok(said) => reply(0, &said),
        Err(why) => reply(1, &why),
    }
}

// The verdict written in the caller's own tree, for a row `staging` does not hold.
fn in_tree(tree: &Path, [step, verdict, by]: [&str; 3]) -> Reply {
    let root = tree.to_string_lossy();
    let words = ["builder-steps", &*root, "--judge", step, verdict, by].map(str::to_owned);
    let mut said = karo_gate_checks::checks::cli(&words, tree);
    if said.code == 0 {
        said.stdout += "builder-step-judged: staging does not hold this row yet, so the verdict stands in this tree and goes in with it\n";
    }
    said
}

// The verdict on `staging`'s row of `step` with the answers `key`, committed at its tip and filed.
//
// # Errors
//
// No such row, or why the filing stopped.
fn filed(
    tree: &Path,
    (step, key): (&str, &str),
    (verdict, by): (&str, &str),
) -> Result<String, String> {
    let scratch = scratch_tree::standing(tree, STAGING)?;
    let at = scratch.at();
    let list = at.join(PATH);
    let text = std::fs::read_to_string(&list).unwrap_or_default();
    let now = utc_now();
    let Some(new) = judged(&text, (step, key), (verdict, by, &now[..10]))? else {
        return Ok(format!("staging holds {verdict} on {step:?} already"));
    };
    std::fs::write(&list, new).map_err(|e| format!("{PATH}: {e}"))?;
    let subject = format!("{SUBJECT}{step:?} - {verdict} by its reader ({by})");
    let (rc, out) = git(at, &["commit", "-q", "-m", &subject, "--", PATH])?;
    if rc != 0 {
        return Err(format!("its commit failed: {}", out.trim()));
    }
    let head = git(at, &["rev-parse", "HEAD"])?.1;
    match file_rows(at, head.trim())? {
        None => Ok(format!("{step:?} - {verdict}, by {by}, filed onto staging")),
        Some(stop) => Err(format!("not filed, staging unmoved: {stop}")),
    }
}

#[cfg(test)]
mod tests;
