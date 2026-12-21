// THE CARRY ONTO `staging`, ITS DECISIONS APART FROM GIT (491 T17, plan D1): [`put`] reads the fix-up's subject once, then runs the
// decider [`next`] - what to do on the outcomes so far - and the actor [`act`] - one call: `staging`'s tip, the narrowing, the merge,
// the resolution of its conflicts, the compile check, the commit or the swap - its result pushed as an [`Outcome`], until a
// [`Step::End`]. Every rule the carry had stands in the decider, tested on outcomes as given: a hunk `staging` holds left out and
// named (468 T265, T270), a conflict resolved where its rules reach (468 T174, T119), a tree taken hunk by hunk compiled first (468
// T126), a lost swap tried again on the tip that stands at most [`TRIES`] times.

use std::path::Path;

use l7r_gate_land_base::branches::{self, Swap, STAGING};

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

// The fix-up's `delta` committed on `staging`'s tip and `staging` moved there, the batch `id` ended `how`: the new tip, or why not;
// with `hunks`, a path in conflict (a tasks.md by its union first, 468 T174) taken hunk by hunk (468 T119's `hunks::take`), the tree
// so resolved committed only where it compiles ([`scratch::builds`], 468 T126). `between` runs after each commit and before its swap
// (a test's other hand-in; a no-op in use).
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
        // 477 T40: the mark a hand-in's listing and the routine moot read the carry by
        l7r_gate_task_base::carried::mark(&fix.commit),
        subject.trim()
    )
}

// THE DECIDER: the step after the outcomes `done`, each its call's in order.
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
            Outcome::Tip(Err(why)) => Step::End(Err(why.clone())),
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
            Outcome::Built(Err(why)) => Step::End(Err(why.clone())),
            Outcome::Built(Ok(())) => self.commit(carry),
            Outcome::Committed(rc, new) => self.committed(*rc, new),
            Outcome::Swapped(Err(why)) => Step::End(Err(why.clone())),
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
        self.new = new.to_owned();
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

// THE ACTOR: `call` made in `clone`, its outcome; no decision but its own call's.
fn act(clone: &Path, carry: &Carry, call: Call, between: &dyn Fn()) -> Outcome {
    match call {
        Call::Tip => Outcome::Tip(branches::tip(clone, STAGING)),
        Call::Narrow { tip } => {
            let (delta, left) = stands::narrowed(clone, &tip, carry.delta);
            Outcome::Narrowed(delta, left)
        }
        Call::Merge { tip, delta } => {
            let base = format!("--merge-base={}^", carry.delta);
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
