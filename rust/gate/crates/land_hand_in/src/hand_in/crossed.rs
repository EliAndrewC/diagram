// A hand-in whose code crossed another's on `staging` is compiled before it goes there. The hand-in lays its work onto `staging`'s
// tip as text, and two changes can lie side by side as text and not build together: one imports a function from the crate it always
// stood in, the other has moved it. Every tree started from `staging` would then fail to build.
//
// What is compared is what changed on each side since the base the work was last built on ([`meet`]): a declaration one side took
// out or altered, met by code the other side added that names it. Only the crates holding such code are compiled, on the tip with
// the work applied, by the tree's own `scripts/gates/rust-compiles.sh` (`cargo check --all-targets`, tests too). A red refuses the
// hand-in with the errors, the work left applied on that tip for its builder to mend and run again.
//
// Why not every hand-in that is behind on a crate it depends on: that is nearly all of them, and a crate's check takes about a
// minute cold, so every builder would wait minutes for a rare break. The declarations met pick about one hand-in in eight.
//
// The base last built on is the first scratch commit's parent, where the tree's builder ran its checks, through every stop, resume
// and moved base, until a hand-in's own check passes; a lost swap's carry is then asked only over what the new tip brought.
//
// It is asked where the commit moves `staging`: of a builder's hand-in ([`asked`]) and of an integrate repair carried off the base
// it was built on ([`owe`], [`owed`]). A build half stays off `staging`, and a batch's fix-up stands on its batch.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use l7r_gate_core::Reply;
use l7r_gate_task_brief::builder_done::Found;
use l7r_lane::lane_log::ref_name;

use super::super::branches::short;
use super::super::unfinished::git_dir;
use super::{io, must, own_check, rerun, said, staged, stepped, Hand, FILES};

mod code;
mod meet;

// The compile check, in the tree it judges.
const CHECK: &str = "scripts/gates/rust-compiles.sh";

// The errors shown of a red check, the rest counted.
// PROCESS: GUESS
const SHOWN: usize = 5;

// Why the work applied on `tip` in `f`'s tree, last built on `from`, may not go there; none where nothing crossed or it builds.
fn refusal(f: &Found, from: &str, tip: &str) -> Result<Option<String>, String> {
    let tree = f.tree();
    let met = if from == tip {
        Vec::new()
    } else {
        meet::met(tree, from, tip)?
    };
    if met.is_empty() {
        return Ok(None);
    }
    let began = SystemTime::now();
    let names: Vec<&str> = met.iter().map(|m| m.dir.as_str()).collect();
    let why: Vec<String> = met
        .iter()
        .map(|m| format!("{} ({})", m.dir, m.why))
        .collect();
    let why = why.join("; ");
    let own = own_check::own(tree);
    own.warn(&format!("hand-in: staging's change since {} and this work's meet, so what they meet in is compiled on its tip first (501 T42): {why}", short(from)));
    let script = tree.join(CHECK).to_string_lossy().into_owned();
    let cmd = [&[script.as_str()][..], &names].concat();
    let (rc, out) = own.run(&cmd, &[]).unwrap_or_else(|why| (2, why));
    stepped(f, "compile", began, rc);
    Ok((rc != 0).then(|| {
        format!(
            "the work does not compile on staging's tip {}, though it did on {}: {why}\n{}",
            short(tip),
            short(from),
            errors(&out)
        )
    }))
}

// The errors of a check's output, its warnings left out: the first [`SHOWN`], the rest counted; the whole output where it holds none.
fn errors(out: &str) -> String {
    let all: Vec<&str> = out
        .split("\n\n")
        .filter(|block| block.starts_with("error"))
        .collect();
    if all.is_empty() {
        return out.trim().to_owned();
    }
    let shown = all.iter().take(SHOWN).copied().collect::<Vec<_>>();
    match all.len() - shown.len() {
        0 => shown.join("\n\n"),
        more => format!("{}\n\n(+{more} more)", shown.join("\n\n")),
    }
}

// A hand-in's work asked before its commit: the reply where it does not build on the base it stands on.
pub(super) fn asked(hand: &mut Hand) -> Result<Option<Reply>, String> {
    if !staged::onto(hand.f, hand.knob) {
        return Ok(None);
    }
    if hand.built.is_empty() {
        hand.built = must(&hand.tree, &["rev-parse", &format!("{}^", hand.held)])?;
    }
    if let Some(why) = refusal(hand.f, &hand.built, &hand.base)? {
        return Ok(Some(refused(hand.f, &why, &rerun(hand))));
    }
    hand.built.clone_from(&hand.base);
    Ok(None)
}

fn refused(f: &Found, why: &str, again: &str) -> Reply {
    said(format!("hand-in: refused - nothing committed: {why}\nthe work stands applied on that tip in {}, uncommitted: mend it there, then run it again: {again}\n", f.tree().display()), 2)
}

// Where an integrate repair keeps the base its work was last built on, from its first carry until its check passes.
fn mark(f: &Found) -> Result<PathBuf, String> {
    let key = ref_name(f.feature(), &f.tasks()[0]);
    Ok(git_dir(f.tree())?.join(FILES).join(format!("{key}.from")))
}

// An integrate repair's work about to be carried off `from`: that base kept, unless an earlier carry's stands.
pub(super) fn owe(f: &Found, from: &str) -> Result<(), String> {
    keep_first(&mark(f)?, from)
}

// `from` written at `mark` where nothing stands there.
fn keep_first(mark: &Path, from: &str) -> Result<(), String> {
    if !mark.exists() {
        io(std::fs::create_dir_all(mark.with_file_name("")))?;
        io(std::fs::write(mark, from))?;
    }
    Ok(())
}

// A carried integrate repair's work asked before its commit on `tip`, its lock as the check left it staged; none where no carry stands.
pub(super) fn owed(f: &Found, tip: &str) -> Result<Option<Reply>, String> {
    let mark = mark(f)?;
    let Ok(from) = std::fs::read_to_string(&mark) else {
        return Ok(None);
    };
    if let Some(why) = refusal(f, &from, tip)? {
        must(f.tree(), &["reset", "-q"])?;
        return Ok(Some(refused(f, &why, &f.command())));
    }
    must(f.tree(), &["add", "-A"])?;
    io(std::fs::remove_file(mark))?;
    Ok(None)
}

#[cfg(test)]
mod tests;
