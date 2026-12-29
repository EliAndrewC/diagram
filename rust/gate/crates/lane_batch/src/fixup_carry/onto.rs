// The carry onto `staging`. Its decisions stand apart from git, so that they can be tested on outcomes given as values: [`put`]
// reads the fix-up's subject once, then runs the decider [`next`], which says what to do on the outcomes so far, and the actor
// [`act`], which makes that one call and returns its [`Outcome`], until a [`Step::End`].
//
// The carry's rules are the decider's: a hunk that `staging` holds already is left out and named, a conflict is resolved where its
// rules reach, a tree taken hunk by hunk is compiled before it is committed, and a lost swap is tried again on the new tip, at most
// [`TRIES`] times.

use std::path::Path;

use karo_gate_land_base::branches::{self, Swap, STAGING};
use karo_gate_land_carry::carry::relaid;

use super::{conflicts, git, scratch, stands, Ended, TRIES};

// One conflicted path as merge-tree names it: its mode, blob, stage and path.
pub(super) type Stop = (String, String, String, String);

// What the carry knows before its first call: the `delta` carried (the fix-up's commit, or one on its parent holding part of it),
// whether a conflict is taken `hunks` by hunk, and the commit's `message` before any hunk is left out.
pub(super) struct Carry<'a> {
    pub delta: &'a str,
    pub hunks: bool,
    pub message: String,
}

// One call of the carry's actor.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Call {
    // `staging`'s tip read
    Tip,
    // the delta narrowed against the tip: the hunks it holds already left out
    Narrow {
        tip: String,
    },
    // the narrowed delta merged onto the tip in git's object store
    Merge {
        tip: String,
        delta: String,
    },
    // the merge's conflicts resolved by their rules
    Resolve {
        tree: String,
        stops: Vec<Stop>,
    },
    // the tree taken hunk by hunk compiled
    Build {
        tree: String,
        delta: String,
    },
    // the tree committed on the tip
    Commit {
        tree: String,
        tip: String,
        message: String,
    },
    // `staging` moved from the tip to the commit
    Swap {
        new: String,
        tip: String,
    },
}

// What the decider asks next: a call, or the carry's end - the new tip, or why not.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Step {
    Do(Call),
    End(Result<String, String>),
}

// What a call came to.
#[derive(Debug, Clone)]
pub(super) enum Outcome {
    Tip(Result<Option<String>, String>),
    // the narrowed delta and the paths of the hunks left out
    Narrowed(String, Vec<String>),
    // merge-tree's exit code and stdout
    Merged(Option<i32>, String),
    Resolved(Result<(String, bool), String>),
    Built(Result<(), String>),
    // commit-tree's exit code and stdout
    Committed(Option<i32>, String),
    Swapped(Result<Swap, String>),
}

// The fix-up's `delta` committed on `staging`'s tip and `staging` moved there, batch `id` having ended `how`: the new tip, or why
// not. With `hunks`, a path in conflict is taken hunk by hunk (`hunks::take`), a tasks.md by its union first, and the tree so made
// is committed only where it compiles ([`scratch::builds`]). `between` runs after each commit and before its swap: a test's other
// hand-in, and a no-op in use.
pub(super) fn put(
    clone: &Path,
    fix: &Ended,
    delta: &str,
    hunks: bool,
    id: &str,
    how: &str,
    between: &dyn Fn(),
) -> Result<String, String> {
    let subject = git(clone, &["log", "-1", "--format=%s", &fix.commit]).1;
    let carry = Carry {
        delta,
        hunks,
        message: heading(fix, id, how, &subject),
    };
    let mut done = Vec::new();
    loop {
        match next(&carry, &done) {
            Step::End(end) => return end,
            Step::Do(call) => done.push(act(clone, &carry, call, between)),
        }
    }
}

// The carry's commit message before any hunk is left out.
pub(super) fn heading(fix: &Ended, id: &str, how: &str, subject: &str) -> String {
    format!(
        "lane-end: batch {id}'s fix-up {} {} - {}\n\nThe batch ended {how}; its fix-up's delta alone, against the batch as carried (464 T69).\n",
        fix.repair,
        // the mark by which a hand-in's listing and the routine moot know the carry
        karo_gate_task_base::carried::mark(&fix.commit),
        subject.trim()
    )
}

// The decider: the step after the outcomes `done`, one for each call, in order.
pub(super) fn next(carry: &Carry, done: &[Outcome]) -> Step {
    let mut walk = Walk::default();
    done.iter()
        .fold(Step::Do(Call::Tip), |_, o| walk.after(carry, o))
}

// What the outcomes so far have read: the tip, the narrowed delta and its left-out paths, the tree, the commit and the swaps lost.
#[derive(Default)]
struct Walk {
    tip: String,
    delta: String,
    left: Vec<String>,
    tree: String,
    new: String,
    lost: usize,
}

impl Walk {
    // The step after outcome `o`.
    fn after(&mut self, carry: &Carry, o: &Outcome) -> Step {
        match o {
            Outcome::Tip(Err(why)) | Outcome::Built(Err(why)) | Outcome::Swapped(Err(why)) => {
                Step::End(Err(why.clone()))
            }
            Outcome::Tip(Ok(None)) => Step::End(Err(format!("{STAGING} does not exist"))),
            Outcome::Tip(Ok(Some(tip))) => {
                self.tip.clone_from(tip);
                Step::Do(Call::Narrow { tip: tip.clone() })
            }
            Outcome::Narrowed(delta, left) => {
                self.delta.clone_from(delta);
                self.left.clone_from(left);
                let tip = self.tip.clone();
                Step::Do(Call::Merge {
                    tip,
                    delta: delta.clone(),
                })
            }
            Outcome::Merged(rc, out) => self.merged(carry, *rc, out),
            Outcome::Resolved(Err(left)) => Step::End(Err(format!(
                "its carry onto staging stops in conflict on {left}"
            ))),
            Outcome::Resolved(Ok((tree, took))) => {
                self.tree.clone_from(tree);
                let delta = self.delta.clone();
                let build = Call::Build {
                    tree: tree.clone(),
                    delta,
                };
                if *took {
                    Step::Do(build)
                } else {
                    self.commit(carry)
                }
            }
            Outcome::Built(Ok(())) => self.commit(carry),
            Outcome::Committed(rc, new) => self.committed(*rc, new),
            Outcome::Swapped(Ok(Swap::Moved)) => Step::End(Ok(self.new.clone())),
            Outcome::Swapped(Ok(Swap::Lost(_))) => {
                self.lost += 1;
                let gave_up = format!("{STAGING} moved under each of {TRIES} swaps");
                if self.lost < TRIES {
                    Step::Do(Call::Tip)
                } else {
                    Step::End(Err(gave_up))
                }
            }
        }
    }

    // After the merge: committed where it is clean, resolved where it stops in conflict (code 1), git's own failure else.
    fn merged(&mut self, carry: &Carry, rc: Option<i32>, out: &str) -> Step {
        let (tree, stops) = merged(out);
        self.tree.clone_from(&tree);
        match rc {
            Some(0) => self.commit(carry),
            Some(1) => Step::Do(Call::Resolve { tree, stops }),
            _ => Step::End(Err(format!("git merge-tree failed ({rc:?})"))),
        }
    }

    // The tree committed on the tip, the message naming the paths of the hunks left out.
    fn commit(&self, carry: &Carry) -> Step {
        let message = if self.left.is_empty() {
            carry.message.clone()
        } else {
            format!(
                "{}Left out, staging already holding them at their place or as whole items (468 T265, T270): hunks of {}.\n",
                carry.message,
                self.left.join(", ")
            )
        };
        Step::Do(Call::Commit {
            tree: self.tree.clone(),
            tip: self.tip.clone(),
            message,
        })
    }

    // After the commit: swapped onto the tip, or commit-tree's failure.
    fn committed(&mut self, rc: Option<i32>, new: &str) -> Step {
        let new = new.trim();
        if rc != Some(0) || new.is_empty() {
            return Step::End(Err("git commit-tree failed".to_owned()));
        }
        new.clone_into(&mut self.new);
        let tip = self.tip.clone();
        Step::Do(Call::Swap {
            new: self.new.clone(),
            tip,
        })
    }
}

// Merge-tree's stdout read: its tree, and the conflicted file info - `<mode> <blob> <stage>\t<path>`, up to the blank line.
pub(super) fn merged(out: &str) -> (String, Vec<Stop>) {
    let mut said = out.lines();
    let tree = said.next().unwrap_or_default().trim().to_owned();
    let stops = said
        .take_while(|l| !l.is_empty())
        .filter_map(|l| {
            let (m, p) = l.split_once('\t')?;
            let m: Vec<&str> = m.split_whitespace().collect();
            Some((
                (*m.first()?).to_owned(),
                (*m.get(1)?).to_owned(),
                (*m.get(2)?).to_owned(),
                p.to_owned(),
            ))
        })
        .collect();
    (tree, stops)
}

// The actor: makes `call` in `clone` and returns its outcome. It decides nothing.
fn act(clone: &Path, carry: &Carry, call: Call, between: &dyn Fn()) -> Outcome {
    match call {
        Call::Tip => Outcome::Tip(branches::tip(clone, STAGING)),
        Call::Narrow { tip } => {
            // a delta cut before the features moved is laid as the tip has them
            match relaid::onto(clone, carry.delta, &tip) {
                Ok(laid) => {
                    let (delta, left) = stands::narrowed(clone, &tip, &laid);
                    Outcome::Narrowed(delta, left)
                }
                Err(why) => Outcome::Tip(Err(why)),
            }
        }
        Call::Merge { tip, delta } => {
            // a narrowed or a relaid delta stands on the parent it was made on
            let base = format!("--merge-base={delta}^");
            let (rc, out) = git(clone, &["merge-tree", "--write-tree", &base, &tip, &delta]);
            Outcome::Merged(rc, out)
        }
        Call::Resolve { tree, stops } => {
            Outcome::Resolved(conflicts::resolve(clone, &tree, &stops, carry.hunks))
        }
        Call::Build { tree, delta } => Outcome::Built(scratch::builds(clone, &tree, &delta)),
        Call::Commit { tree, tip, message } => {
            let (rc, new) = git(clone, &["commit-tree", &tree, "-p", &tip, "-m", &message]);
            Outcome::Committed(rc, new)
        }
        Call::Swap { new, tip } => {
            between();
            Outcome::Swapped(branches::advance(clone, STAGING, &new, &tip))
        }
    }
}
