// A moot repair's tasks ticked, after `make builder-done ALREADY_BUILT=` answers a lane repair moot.

use std::cell::RefCell;
use std::path::Path;

use l7r_gate_task_add::task_withdraw::{last_boxes, Built};
use l7r_gate_task_brief::builder_done::Found;
use l7r_gate_task_tick::tick;
use l7r_text::builder_pool::Base;

use super::super::super::branches::STAGING;
use super::super::followed;
use super::super::staged::{self, HAND_IN_TRIES};
use super::super::unclosed::{self, Unclosed};
use super::{onto_staging, ticked, Close, Onto, LAST, REPAIRED};

// What [`moot_ticked`] adds to the moot's reply: said inside its parentheses, its end (`nothing owed`, or the tick owed), and a
// refusal put before its stderr. `unclosed` is a line of its own after the reply, for a feature its ticks left with no task and not closed.
pub(super) struct Ticked {
    pub(super) said: String,
    pub(super) owed: String,
    pub(super) refusal: String,
    pub(super) unclosed: String,
}

// `origin/main` as a moot line names it.
const MAIN: &str = "origin/main";

const NOTHING_OWED: &str = "nothing owed";

impl Ticked {
    // Nothing said, nothing refused: only the reply's end.
    fn quiet(owed: String) -> Self {
        Self {
            said: String::new(),
            owed,
            refusal: String::new(),
            unclosed: String::new(),
        }
    }
}

// The moot repair's tasks ticked. A moot says only that the repair's change is on main or staging, and would leave its tasks' boxes
// open for someone to tick by hand. So where the moot line ([`moot_tasks`]) found every change on origin/main, its tasks still open
// at `staging`'s tip are ticked there as `make tick` ticks them, with the note `why` (the feature's report written first where they
// are its last boxes), committed and swapped as a withdrawal is.
//
// A decision: a refused tick (an open fix of the round arbiter's, a closing check) does not undo the moot, which is the lane's
// answer and stands. The tree is put back and freed, the one line ends with the tick owed, and the refusal is said on stderr; the
// queue passes the tasks over as owed their tick (`builder_queue::policy::on_main`). A change found on `staging` alone ticks
// nothing here, its tasks being owed their promotion. With a hand-in base off `staging` nothing is ticked either, and the reply
// names the `make tick` owed.
pub(super) fn moot_ticked(
    f: &Found,
    knob: Base,
    repair: &str,
    why: &str,
    close: &Close,
) -> Result<Ticked, String> {
    let tasks = moot_tasks(f.common(), repair);
    if tasks.is_empty() {
        return Ok(Ticked::quiet(NOTHING_OWED.to_owned()));
    }
    let names = tasks
        .iter()
        .map(|(k, ts)| format!("{k} {}", ts.join(",")))
        .collect::<Vec<_>>()
        .join("; ");
    let base = followed(f, knob);
    if !staged::onto(base) {
        return Ok(Ticked::quiet(format!(
            "make tick owes {names}: hand-in-base is {}, and this ticks onto {STAGING} only",
            staged::word(base)
        )));
    }
    let left: RefCell<Vec<Unclosed>> = RefCell::default();
    let write = |tree: &Path| {
        let mut done = Vec::new();
        let mut ids = Vec::new();
        for (feature, ts) in &tasks {
            let open: Vec<String> = ts
                .iter()
                .filter(|t| open_at(tree, feature, t))
                .cloned()
                .collect();
            if open.is_empty() {
                continue;
            }
            let last = last_boxes(tree, feature, &open);
            let place = if last { LAST } else { REPAIRED };
            let built: Vec<Built> = open
                .iter()
                .map(|t| Built {
                    task: t.clone(),
                    why: why.to_owned(),
                    decided: false,
                })
                .collect();
            ticked(tree, feature, &built, close, place)?;
            done.push(format!("{feature} {}", open.join(",")));
            ids.extend(open.into_iter().map(|t| (feature.clone(), t)));
        }
        left.replace(unclosed::found(tree, &ids));
        if done.is_empty() {
            return Ok(None);
        }
        let ticks = done.join("; ");
        let message = f.message();
        let rest = message.split_once('\n').map_or("", |(_, r)| r);
        let head = format!(
            "ticked as already built: {ticks} (repair {repair} answered moot, its change on origin/main)"
        );
        Ok(Some((format!("{head}\n{rest}"), ticks)))
    };
    Ok(match onto_staging(f, &write)? {
        Onto::Moved(sha, ticks) => Ticked {
            said: format!(
                "; {ticks} ticked, committed as {} and {STAGING} moved to it",
                sha.get(..10).unwrap_or(&sha)
            ),
            owed: NOTHING_OWED.to_owned(),
            refusal: String::new(),
            unclosed: unclosed::notice(Some(f.common()), &sha, &left.borrow()),
        },
        Onto::Nothing => Ticked::quiet(NOTHING_OWED.to_owned()),
        Onto::Refused(refusal) => Ticked {
            said: String::new(),
            owed: format!("its tasks' tick refused (below), make tick owes {names}"),
            refusal,
            unclosed: String::new(),
        },
        Onto::Lost => Ticked::quiet(format!(
            "the swap of {STAGING} was lost {} times running, make tick owes {names}",
            HAND_IN_TRIES + 1
        )),
        Onto::Base(refusal) => Ticked {
            said: String::new(),
            owed: format!("{STAGING} could not be read (below), make tick owes {names}"),
            refusal: refusal.stderr,
            unclosed: String::new(),
        },
    })
}

// Whether a moot `line` found all it rests on on origin/main. A line answered by a commit that cites a ruling (`moot/cited.rs` of the
// `lane_dispatch` crate) names that commit's branch in its own `on`, its `on_main` empty. Any other rests on its `on_main`: an entry of
// a repair whose `why` is `main` names no base, which means main. With neither (a ruling alone, `moot/ruled.rs`) nothing says where the
// work stands, so it is not on main.
fn all_on_main(line: &serde_json::Value) -> bool {
    if let Some(on) = line["on"].as_str() {
        return on == MAIN;
    }
    let found = line["on_main"].as_array().map_or(&[][..], Vec::as_slice);
    !found.is_empty()
        && found
            .iter()
            .all(|e| e["on"].as_str().unwrap_or(MAIN) == MAIN)
}

// The tasks a moot line ticks. It is the last `moot` line of the pool's log under `common` that answers `repair`, and it counts
// only where all it rests on is on origin/main ([`all_on_main`]). They are the tasks of the hand-ins whose commits its changes are, each under its own feature, once,
// in the log's order.
fn moot_tasks(common: &Path, repair: &str) -> Vec<(String, Vec<String>)> {
    let pool = l7r_lane::lane_log::kept::hand_in_lines(common);
    let Some(line) = pool
        .iter()
        .rev()
        .find(|l| l["event"] == l7r_lane::lane_log::MOOT && l["repair_of"] == repair)
    else {
        return Vec::new();
    };
    if !all_on_main(line) {
        return Vec::new();
    }
    let changes: Vec<&str> = line["changes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(serde_json::Value::as_str)
        .collect();
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    let hand_ins = l7r_lane::lane_log::hand_ins(&pool);
    let theirs = hand_ins.iter().filter(|h| {
        changes
            .iter()
            .any(|c| l7r_lane::lane_log::names(&h.commit, c))
    });
    for (k, t) in theirs.flat_map(l7r_lane::lane_log::HandIn::owned) {
        match out.iter_mut().find(|(key, _)| *key == k) {
            Some((_, ts)) if ts.contains(&t) => {}
            Some((_, ts)) => ts.push(t),
            None => out.push((k, vec![t])),
        }
    }
    out
}

// Whether `task`'s box is open in `feature`'s tasks.md in `tree`'s repository.
fn open_at(tree: &Path, feature: &str, task: &str) -> bool {
    let open = format!("- [ ] {task} ");
    tick::spec_dir(&tick::repo_root(tree), feature)
        .map(|d| l7r_records::features::task_view::open_tasks(&d))
        .is_some_and(|text| text.lines().any(|l| l.starts_with(&open)))
}
