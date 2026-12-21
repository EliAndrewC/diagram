// THE CARRIED BATCH'S RUN BEHIND THE SEAM (feature 491 T08, out of `run.rs`; the module's doc there, steps 1-4): [`step`]'s decider
// over the batch's lines, each of its calls made here - the tree brought, the set carried and landed, an attempt's end read into
// what the decider asks of it - and the batch's end written.

use std::path::PathBuf;

use serde_json::json;

use super::carry::carry;
use super::eject::unnamed;
use super::seam::drive;
use super::{
    bring, eject, ended_batch, file_groups, fixup, held, integrate, land, log, red, Attempt, Group,
    HandIn, Lane, Redden, REFUSAL,
};

mod step;
use step::{Came, Desc, Do, Fin, Outcome};

// The batch `id` of `changes` (of any features, 461 T101) run on the lane's tree until every change is landed, ejected or left
// waiting, or the batch waits open for its fix-up.
//
// # Errors
//
// A call's own: the tree not brought, a carry refused on the lane's own tree, the runner stopped, a line that could not be written.
pub(super) fn run_batch(l: &Lane, id: &str, changes: &[HandIn]) -> Result<(), String> {
    let mut s = Sets::of(l, id, changes);
    let desc = s.desc();
    let fin = drive(&desc, step::next, |a| s.act(a))?;
    s.ended(fin)
}

// A batch's run in progress: what its calls share.
struct Sets<'a> {
    l: &'a Lane<'a>,
    id: &'a str,
    changes: &'a [HandIn],
    // the lane's tree as the last reset left it, where a halving's ejection asks the round arbiter (461 T18)
    tree: PathBuf,
    // the batch's fix-up (461 T120, [`fixup`])
    fix: fixup::Fix,
    // each red attempt read, by its number: a halving's ejection names the one its red rests on
    reds: Vec<Redden>,
    // the last failed push: the landing's line and the attempt file
    push: (String, String),
    // the last hold's words, said at the batch's end ([`held`])
    hold: held::Words,
    // the batch's one `owed` line where an `integrate` repair ended it, in place of the landed line's
    said: Option<String>,
}

impl<'a> Sets<'a> {
    fn of(l: &'a Lane<'a>, id: &'a str, changes: &'a [HandIn]) -> Self {
        Self {
            l,
            id,
            changes,
            tree: PathBuf::new(),
            fix: fixup::Fix::read(l, id),
            reds: Vec::new(),
            push: (String::new(), String::new()),
            hold: held::Words::default(),
            said: None,
        }
    }

    // THE READER: the batch's lines so far, an earlier runner's with them.
    fn desc(&self) -> Desc {
        let batches = log::batches(&log::read(self.l.common));
        let mine = batches.into_iter().rev().find(|x| x.id == self.id);
        let lines = mine.map_or(Vec::new(), |x| x.lines);
        let runs = lines.iter().filter(|x| x["event"] == "run").count();
        let failed = |x: &&serde_json::Value| x["event"] == "push" && x["failed"] == true;
        Desc {
            changes: self.changes.len(),
            waiting: self.fix.waiting,
            runs,
            push_failures: lines.iter().filter(failed).count(),
        }
    }

    fn set(&self, at: &[usize]) -> Vec<&'a HandIn> {
        at.iter().map(|&i| &self.changes[i]).collect()
    }

    // The indices of the changes whose commits `commits` holds.
    fn at(&self, commits: &[String]) -> Vec<usize> {
        let of = |(i, h): (usize, &HandIn)| commits.contains(&h.commit).then_some(i);
        self.changes.iter().enumerate().filter_map(of).collect()
    }

    // THE ACTOR.
    fn act(&mut self, a: Do) -> Result<Outcome, String> {
        let (l, id) = (self.l, self.id);
        Ok(match a {
            Do::Eject { change, why, at } => {
                let red = self.reds.iter().find(|r| r.n == at);
                let red = red.unwrap_or(&self.reds[0]);
                let group: Group = (self.set(&[change]), red.units.clone(), why.as_str());
                let out = file_groups(l, id, &self.tree, red, &[group])?;
                Outcome::Ejected(self.at(&out))
            }
            Do::Bring(set) => {
                self.tree = bring(l, id)?;
                let set: Vec<HandIn> = self.set(&set).into_iter().cloned().collect();
                let on = log::landed_on(&self.tree, "HEAD", &set, &log::read(l.common));
                Outcome::OnMain(self.at(&on.into_iter().collect::<Vec<_>>()))
            }
            Do::Carry(set) => {
                let on = carry(l, id, &self.tree, &self.set(&set))?;
                let on: Vec<String> = on.iter().map(|h| h.commit.clone()).collect();
                Outcome::Carried(self.at(&on))
            }
            Do::Land { set, n, halving } => {
                self.fix.top(l, id, &self.tree)?;
                let todo = self.set(&set);
                let came = land(l, id, &self.tree, &todo, (n, halving), None)?;
                Outcome::Landed(self.landed(&set, halving, came)?)
            }
            Do::Integrate(set) => {
                let (push, at) = &self.push;
                let said = integrate(l, id, &self.tree, &self.set(&set), push, at)?;
                self.said = Some(said);
                Outcome::Integrated
            }
        })
    }

    // The attempt `came` over `set`, read into what the decider asks: its words kept, the changes a row named or a red was placed on
    // ejected.
    fn landed(&mut self, set: &[usize], halving: bool, came: Attempt) -> Result<Came, String> {
        Ok(match came {
            Attempt::Pushed => Came::Pushed,
            // THE LEDGER ROW'S REFUSAL BEFORE THE PUSH (461 T117): the set runs again, as a failed push's first time does; A GATE
            // THE TREE'S LOCK REFUSED (464 T88, `gate_lock`): its holder waited out, the same set runs again
            Attempt::Again | Attempt::Waited => Came::Again,
            Attempt::PushFailed { line, attempt } => {
                self.push = (line, attempt);
                Came::PushFailed
            }
            Attempt::Held {
                waiting,
                rows,
                commands,
                attempt,
            } => {
                self.hold = held::Words {
                    rows,
                    commands,
                    attempt,
                };
                Came::Held(waiting.iter().map(|&i| set[i]).collect())
            }
            // a set first-pass rows refused, naming changes of it (461 T109): each change named routed as a repair entry of its own,
            // `why` `refusal`, its rows whole - no pin
            Attempt::Refused(out, named) => {
                let group = |(i, rows): &(usize, Vec<String>)| -> Group<'a> {
                    (self.set(&[set[*i]]), rows.clone(), REFUSAL)
                };
                let groups: Vec<Group> = named.iter().map(group).collect();
                let gone = file_groups(self.l, self.id, &self.tree, &out, &groups)?;
                Came::Refused(self.at(&gone))
            }
            Attempt::Red(out) => self.red(set, halving, out)?,
            // a snapshot batch's alone (`unowned::read`), so never met here: the batch ends
            Attempt::Unowned(line) => {
                self.said = line;
                Came::Over
            }
        })
    }

    // A red attempt's end carried out, as [`red::next`] decides it.
    fn red(&mut self, set: &[usize], halving: bool, mut out: Redden) -> Result<Came, String> {
        let (l, id, todo) = (self.l, self.id, self.set(set));
        let fix = (halving, &mut self.fix);
        let end = red::red(l, id, &self.tree, &todo, &mut out, fix)?;
        let came = match end {
            red::Fin::Done if self.fix.waiting => Came::Waits,
            red::Fin::Done => Came::Again,
            red::Fin::Record(green) => Came::Record(green),
            red::Fin::Eject(placed) => {
                Came::Out(self.at(&eject(l, id, &self.tree, &todo, &out, &placed)?))
            }
            // 499 T48: a red that names no unit, never halved - the set ONE repair a feature, the batch over
            red::Fin::Whole => {
                self.said = Some(unnamed(l, id, &self.tree, &todo, &out)?);
                Came::Over
            }
            red::Fin::Halve { named, riders, how } => {
                let on: Vec<&str> = named.iter().map(|&i| todo[i].commit.as_str()).collect();
                let line = json!({"batch": id, "candidates": on, "how": how});
                l.append("attribute", &line)?;
                let of = |ix: &[usize]| ix.iter().map(|&i| set[i]).collect();
                Came::Halve {
                    named: of(&named),
                    riders: of(&riders),
                }
            }
        };
        self.reds.push(out);
        Ok(came)
    }

    // The batch's end written; nothing for one that waits, open, for its fix-up.
    fn ended(self, fin: Fin) -> Result<(), String> {
        let Fin::Ended {
            landed,
            waited,
            runs,
        } = fin
        else {
            return Ok(());
        };
        let (l, id) = (self.l, self.id);
        fixup::ended(l, id);
        let waited = self.set(&waited);
        let hold = held::record(l, &log::read(l.common), (&waited, &self.hold));
        let landed = self.set(&landed);
        let landed: Vec<String> = landed.iter().map(|h| h.commit.clone()).collect();
        ended_batch(l, id, self.changes, &landed, self.said, runs, hold.as_ref())?;
        hold.map_or(Ok(()), |h| held::say(l, id, (&waited, &self.hold), &h))
    }
}

#[cfg(test)]
mod tests;
