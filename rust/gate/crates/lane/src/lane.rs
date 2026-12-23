// `l7r-gate lane <verb>` (feature 461 T11, `contracts/lane-cli.md`): the lane's command line. T11 builds `status` (`make lane`):
// each hand-in on the lane and its state, each open batch and its state, the last landed batch's line and the repairs open, all
// COMPUTED (`log.rs`) from the pool's log, the done refs, `origin/main` and the lane's log (the repairs by the queue's reader, 461 T65). It only reads: no fetch (the
// `origin/main` the clone last fetched), nothing created, and an empty lane ends 0. T12 adds the runner's verbs (`runner.rs`):
// `start` (`make lane-start`), `stop [--now]` (`make lane-stop`, `NOW=1`) and the runner's own `--work <common>`; T20 `wait`
// (`make lane-wait`, `wake.rs`), the coordinator's wake-up; T152 `hold` and `release` (`make lane-hold REASON=`, `make lane-release`,
// `hold.rs`), and the standing hold on `status`'s first line; 464 T44 `end` (`make lane-end BATCH= REASON=`, `end.rs`), an open
// batch ended on the round arbiter's ruling; T130 `tiers` (`make tiers`, `tiers.rs`), the knobs of the three
// branches shown and set.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use l7r_gate_core::Reply;
use l7r_gate_task_base::held::REFS;
use l7r_lane::task_refs::TASK_BRANCHES;
use l7r_queue::builder_queue::repairs::{Repair, FIXUP};

use crate::dispatch::run::restart::over;
use crate::dispatch::run::stop as run_stop;
use crate::git::{common_dir, git};
use crate::hold;
use crate::log::{self, HandInState, World};
use crate::runner;
use crate::supervised::Which;
use crate::wake;

const USAGE: &str = "usage: l7r-gate lane status|start [--tier lane|check]|stop [--now] [--tier lane|check]|wait|watchdog [stop|report]|hold|release|end|eject|run-stop|restart-override|restart-reviews|segment|tiers [set <knob>=<value> --why <reason> | staged --why <reason> | origin --why <reason>]|review <verb> <batch> ... (make lane, make lane-start [TIER=lane|check], make lane-stop [NOW=1] [TIER=lane|check], make lane-wait, make watchdog, make watchdog-stop REASON=, make watchdog-report, make lane-hold REASON=, make lane-release, make lane-end BATCH= REASON=, make lane-eject BATCH= C= REASON=, make restart-override T= F= REASON=, make restart-reviews, make tiers [SET=<knob>=<value> REASON=], make tiers-staged REASON=, make tiers-origin REASON=, make tier-review, make status-line [DRAFT=<file>], scripts/statusline-segment)\n";

// `l7r-gate lane <args>` from `cwd`, any tree of the clone; `exe` is this binary, which `start` runs again as the runner, and `env`
// the process's environment (the runner's knobs).
#[must_use]
pub fn cli(args: &[String], cwd: &Path, exe: &Path, env: &dyn Fn(&str) -> Option<String>) -> Reply {
    let in_clone = |verb: &dyn Fn(&Path) -> Reply| {
        clone_or(common_dir(cwd), cwd).map_or_else(|refused| refused, |common| verb(&common))
    };
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words.as_slice() {
        ["status", ..] => status(cwd),
        // the status line's one line (470 T124), nothing outside a repository
        ["segment"] => crate::segment::cli(cwd),
        // the status line's redraw: the line kept, a refresh started beside it (470 T162, `segment/kept.rs`)
        ["segment", "--cached"] => {
            crate::segment::kept::cached(cwd, exe, std::time::Instant::now())
        }
        ["segment", "--refresh"] => crate::segment::kept::refresh(cwd),
        // the line a draft of the format would give now, its errors named (502 T02), the tracked file with none given
        ["segment", "--draft"] => crate::segment::draft::cli(cwd, None),
        ["segment", "--draft", file] => crate::segment::draft::cli(cwd, Some(file)),
        // both tiers' runners (461 T135, plan D20): the lane's first, whose start builds the program the correctness tier's runs
        // under a standing hold the correctness tier's runner alone, which the hold does not hold (461 T184)
        // or the one `--tier` names (497 T86)
        ["start", rest @ ..] => match tier_named(rest) {
            Ok(one) => in_clone(&|c| start(c, exe, one)),
            Err(refused) => refused,
        },
        // both runners, the lane's first, then one closing line naming what became of each, printed last (464 T58, `stop.rs`); or
        // the one `--tier` names, the other left running - and `--now` with none named refused over what each would lose (497 T86)
        ["stop", "--now", rest @ ..] => match tier_named(rest) {
            Ok(one) => in_clone(&|c| stop::now(c, one, crate::locks::STOP_WAIT_S, hold::now())),
            Err(refused) => refused,
        },
        ["stop", rest @ ..] => match tier_named(rest) {
            Ok(one) => in_clone(&|c| stop::stop(c, false, one, crate::locks::STOP_WAIT_S)),
            Err(refused) => refused,
        },
        ["wait"] => in_clone(&|c| wake::wait_cli(c, env)),
        // 477 T398: the coordinator watchdog, its stop with the session's reason, and the share of its wakes acted on
        ["watchdog"] => in_clone(&|c| crate::watchdog::cli(c, env)),
        ["watchdog", "stop"] => {
            in_clone(&|c| crate::watchdog::stop(c, env("REASON").as_deref(), hold::now()))
        }
        ["watchdog", "report"] => in_clone(&|c| crate::watchdog::report_cli(c, env, hold::now())),
        // 461 T152: the hold's reason and holder from the environment, as `make lane-hold REASON= [WHO=]` exports them; 477 T751:
        // `WIND_DOWN=1` a wind-down
        ["hold"] => in_clone(&|c| {
            let (reason, who) = (env("REASON"), env("WHO"));
            let wind_down = env("WIND_DOWN").is_some_and(|v| v.trim() == "1");
            hold::hold_as(
                c,
                cwd,
                (reason.as_deref(), who.as_deref()),
                wind_down,
                crate::locks::STOP_WAIT_S,
            )
        }),
        ["release"] => in_clone(&|c| {
            let origin = l7r_lane::lane_wake::serves_hand_ins(&l7r_lane::tiers::hand_in_base(c));
            hold::release(c, origin, &|| {
                runner::start(
                    c,
                    &runner::runner_exe(c, exe),
                    "setsid",
                    crate::locks::START_WAIT_S,
                )
            })
        }),
        // 464 T44: an open batch ended on the round arbiter's ruling, `make lane-end BATCH= REASON=` exporting both
        ["end"] => in_clone(&|c| {
            let (batch, reason) = (env("BATCH"), env("REASON"));
            crate::end::end(c, cwd, batch.as_deref(), reason.as_deref())
        }),
        // 477 T146: one change of an open batch asked ejected on the round arbiter's ruling, `make lane-eject BATCH= C= REASON=`
        ["eject"] => in_clone(&|c| {
            let (batch, change, reason) = (env("BATCH"), env("C"), env("REASON"));
            crate::eject_ask::eject(
                c,
                cwd,
                batch.as_deref(),
                change.as_deref(),
                reason.as_deref(),
            )
        }),
        [verb @ ("run-stop" | "restart-override" | "restart-reviews")] => {
            in_clone(&|c| run_list(verb, c, env))
        }
        // 477 T500: the correctness tier carried past a commit on the round arbiter's ruling, `make tier-carry C= REASON=`
        ["tier-carry"] => in_clone(&|c| {
            let (change, reason) = (env("C"), env("REASON"));
            crate::tier_carry::carry(c, cwd, change.as_deref(), reason.as_deref())
        }),
        // 464 T97: a repair whose change is already on origin/main answered moot, `make repair-moot R= REASON=` exporting both
        ["moot"] => in_clone(&|c| moot_freeing(c, cwd, env)),
        ["tiers"] => in_clone(&crate::tiers::show),
        // 464 T05 (461 plan D24): the switch, both bases at once - `make tiers-staged`, `make tiers-origin`
        ["tiers", "staged", "--why", why] => in_clone(&|c| {
            crate::tiers::switch::staged(c, cwd, why, &l7r_gate_core::record::repo::utc_now())
        }),
        ["tiers", "origin", "--why", why] => in_clone(&|c| {
            crate::tiers::switch::origin(c, cwd, why, &l7r_gate_core::record::repo::utc_now())
        }),
        ["tiers", "set", pair, "--why", why] => in_clone(&|c| {
            crate::tiers::set(c, cwd, pair, why, &l7r_gate_core::record::repo::utc_now())
        }),
        // 464 T06: the tier review of a batch, `make tier-review`
        ["review", rest @ ..] => {
            in_clone(&|c| crate::review::cli(rest, c, cwd, &l7r_gate_core::record::repo::utc_now()))
        }
        ["--work", common] => runner::work_cli(Path::new(common), env),
        ["--work", "--tier", "check", common] => runner::check::work_cli(Path::new(common), env),
        // 486 T12: a runner's supervisor, which starts it again where it dies with work waiting
        ["--supervise", which, launcher, common] => match crate::supervised::Which::parse(which) {
            Some(w) => {
                runner::supervise::supervise_cli(w, Path::new(launcher), Path::new(common), env)
            }
            None => reply(String::new(), USAGE.to_owned(), 2),
        },
        _ => reply(String::new(), USAGE.to_owned(), 2),
    }
}

// The runner `--tier lane|check` names in what follows `start` or `stop` (`TIER=`, 497 T86), none where nothing follows; anything
// else the usage's refusal.
fn tier_named(rest: &[&str]) -> Result<Option<Which>, Reply> {
    let one = match rest {
        [] => return Ok(None),
        ["--tier", name] => Which::parse(name),
        _ => None,
    };
    one.map(Some)
        .ok_or_else(|| reply(String::new(), USAGE.to_owned(), 2))
}

// `make lane-start [TIER=]`: the runner `one` names started, else both, the lane's first (461 T135). A standing hold keeps the lane's
// from starting, never the correctness tier's (461 T184): said and passed over where both are asked, the runner's own refusal
// where the lane's alone is.
fn start(c: &Path, exe: &Path, one: Option<Which>) -> Reply {
    let exe = runner::runner_exe(c, exe);
    let check = || runner::check::start(c, &exe, "setsid", crate::locks::START_WAIT_S);
    if one == Some(Which::Check) {
        return check();
    }
    let lane = match hold::standing(c).filter(|_| one.is_none()) {
        Some(h) => reply(hold::alone(&h, hold::now()), String::new(), 0),
        None => runner::start(c, &exe, "setsid", crate::locks::START_WAIT_S),
    };
    if one.is_some() {
        return lane;
    }
    both(lane, &check())
}

// The session's verbs over the runner's run-list builders: `run-stop` (494 T49), one ended, its task held and its clean tree freed;
// `restart-override`, its word over a restart review's verdict, and `restart-reviews`, the reviews and overrides counted (489 T98).
fn run_list(verb: &str, c: &Path, env: &dyn Fn(&str) -> Option<String>) -> Reply {
    let now = l7r_gate_core::record::repo::utc_now();
    match verb {
        "run-stop" => run_stop::cli(c, env, &now, Path::new("/proc")),
        "restart-override" => over::overrule(c, env, &now),
        _ => over::count(c),
    }
}

// `lane moot` (`crate::moot::cli`), then the closed repair's clean pool tree freed (477 T582, `watchdog::heal::free_closed`): r521's b2
// stayed held over 21 hours after its close.
fn moot_freeing(c: &Path, cwd: &Path, env: &dyn Fn(&str) -> Option<String>) -> Reply {
    let closed = crate::moot::cli(c, cwd, env);
    match env("R").filter(|r| !r.trim().is_empty()) {
        Some(id) => crate::watchdog::heal::free_closed(
            c,
            id.trim(),
            closed,
            &crate::watchdog::heal::clean,
            &crate::watchdog::release,
        ),
        None => closed,
    }
}

// `l7r-gate land ...` under a hand landing's own hold (461 T160, `hold.rs`'s `Hand`): the landing `land` (the land crate's
// `cli_held`, handed in by its door `l7r_gate_land::lane_door`, 499 T37) from `cwd`, the hold's lines on stderr as they come, its
// release starting the runner (`exe`'s) as `make lane-release` does.
#[must_use]
pub fn held(args: &[String], cwd: &Path, exe: &Path, land: &HeldLanding<'_>) -> Reply {
    held_by(args, cwd, exe, common_dir(cwd), land)
}

// A landing run under a hand hold: `l7r_gate_land::cli_held`'s shape.
type HeldLanding<'a> = dyn Fn(&[String], &Path, &dyn l7r_gate_land_run::HandHold) -> Reply + 'a;

// [`held`] with the clone git `found` ([`common_dir`]'s answer) and the landing `land` it holds the lane for: the land crate's
// in the binary, a stand-in in a test (a whole landing is no unit test's). A git that never answered starts no landing: run unheld,
// it would land beside a batch (462 T643).
fn held_by(
    args: &[String],
    cwd: &Path,
    exe: &Path,
    found: Result<Option<PathBuf>, String>,
    land: &HeldLanding<'_>,
) -> Reply {
    let common = match found {
        Ok(common) => common,
        Err(e) => return unanswered(cwd, &e),
    };
    let start = || in_lane(common.as_deref(), cwd, exe);
    let hand = hold::Hand {
        serve: common.as_deref().is_some_and(|c| {
            l7r_lane::lane_wake::serves_hand_ins(&l7r_lane::tiers::hand_in_base(c))
        }),
        common: common.clone(),
        cwd: cwd.to_path_buf(),
        start: &start,
        wait_s: crate::locks::STOP_WAIT_S,
        say: &say,
        placed: std::cell::RefCell::new(None),
    };
    land(args, cwd, &hand)
}

// The lane's runner started in the clone of `common` (else `cwd` is in none), as `make lane-release` starts it.
fn in_lane(common: Option<&Path>, cwd: &Path, exe: &Path) -> Reply {
    common.map_or_else(
        || nowhere(cwd),
        |c| {
            runner::start(
                c,
                &runner::runner_exe(c, exe),
                "setsid",
                crate::locks::START_WAIT_S,
            )
        },
    )
}

// A line of the hold's, on stderr.
fn say(line: &str) {
    eprint!("{line}");
}

// The clone git `found` ([`common_dir`]'s answer), else the verb's refusal: no repository, or a git that never answered.
fn clone_or(found: Result<Option<PathBuf>, String>, cwd: &Path) -> Result<PathBuf, Reply> {
    match found {
        Ok(Some(common)) => Ok(common),
        Ok(None) => Err(nowhere(cwd)),
        Err(e) => Err(unanswered(cwd, &e)),
    }
}

// A git that never said which clone `cwd` is in: an error, never read as an answer (462 T643).
fn unanswered(cwd: &Path, e: &str) -> Reply {
    reply(
        String::new(),
        format!(
            "lane: git could not say which clone {} is in ({e}) - nothing was done; run it again\n",
            cwd.display()
        ),
        1,
    )
}

fn nowhere(cwd: &Path) -> Reply {
    reply(
        String::new(),
        format!("lane: {} is in no git repository\n", cwd.display()),
        1,
    )
}

// Two runners' replies as one: their words in order, the worse exit (461 T135).
fn both(a: Reply, b: &Reply) -> Reply {
    reply(
        a.stdout + &b.stdout,
        a.stderr + &b.stderr,
        a.code.max(b.code),
    )
}

fn reply(stdout: String, stderr: String, code: i32) -> Reply {
    Reply {
        stdout,
        stderr,
        code,
    }
}

// `make lane`: the lane as it stands, read from the clone `cwd` belongs to.
fn status(cwd: &Path) -> Reply {
    let common = match clone_or(common_dir(cwd), cwd) {
        Ok(common) => common,
        Err(refused) => return refused,
    };
    let mut r = Reading::read(cwd, &common);
    let repairs = l7r_queue::builder_queue::repairs::open_with(&common, &mut r.texts);
    // a standing hold first (461 T152), with its age and reason
    let held = hold::status_line(&common, hold::now());
    // 489 T08: the validation switch off, said beside the hold - a deliberate stop, main not moving no stall
    let held = held + &crate::validation::status_line(&common, hold::now());
    let built = crate::built::built_line(&common, &r.lane, r.name, r.tips.at(&r.tools));
    // the correctness tier's lines (461 T135, plan D20), after the lane's
    let check = runner::check::status(&common, &|b| {
        r.tips.at(&format!("refs/heads/{b}")).map(str::to_owned)
    });
    // 494 T52: promotion held for an ejected change's repair, the repair and its builder named
    let check = check + &crate::segment::waits::status_line(&common, cwd);
    // the lane's tree's lock held by another (461 T116): why a hand-in shows waiting with no batch formed
    let tree = crate::tree_lock::status_line(&common);
    // 502 T38: a runner's step waiting on a lock past two minutes, and who holds it
    let tree = tree + &crate::lock_wait::status_line(&r.lane, Path::new("/proc"));
    // the state the runner's step declines a batch in, where one stands (477 T314)
    let tree = tree + &crate::run::declines::status_line(&r.lane);
    // a task ticked over its ejected work while its repair reads open (477 T274: the queue's reading, not done or moot lines alone)
    let open: BTreeSet<String> = repairs.iter().map(|x| x.id.clone()).collect();
    let ticked = ticked_ejected::line(&r.all, &r.lane, &open, &mut r.texts);
    // 477 T626: the open detection tasks with their age, after the hold
    let detection = crate::detection::status_line(&common, cwd, hold::now());
    // 477 T744: origin/main unmoved behind develop, a plain report line - no stall, no wake
    let main = l7r_lane::lane_wake::heartbeat::main_report(&common, hold::now())
        .map(|l| l + "\n")
        .unwrap_or_default();
    reply(
        // 486 T12: each runner's supervisor and its last restart or gave-up line, after the tier's
        held + &detection
            + &tree
            + &report(
                &r.world(),
                &r.subjects,
                &repairs,
                r.queued(cwd, &common).promoted,
            )
            + &ticked
            + &built
            + &check
            + &main
            + &runner::supervise::status_line(&common),
        String::new(),
        0,
    )
}

// WHAT `make lane` READS OF THE HAND-INS, from the clone `common` and its refs from `cwd`: the hand-ins on the lane, what
// `origin/main` holds of them, the batches and every hand-in's subject. One reading for `make lane` and the status segment's
// validation queue ([`stage_queues`], 470 T162, 497 T89), so the segment's `<m> queued` is `make lane`'s `<m> for validation`.
struct Reading {
    tips: Tips,
    // The tools' branch as `make lane` names it, and its full ref.
    name: &'static str,
    tools: String,
    lane: Vec<serde_json::Value>,
    all: Vec<log::HandIn>,
    hand_ins: Vec<log::HandIn>,
    on_main: BTreeSet<String>,
    batches: Vec<log::Batch>,
    subjects: BTreeMap<String, String>,
    // origin/main's tasks read once a feature, shared by the landed reading and the repairs' (470 T97).
    texts: l7r_records::features::tasks::TextsAt,
}

impl Reading {
    fn read(cwd: &Path, common: &Path) -> Self {
        let pool = crate::log::pool(common);
        let lane = log::read(common);
        // 470 T97: every ref `make lane` reads in ONE `for-each-ref` - the hand-in refs (the done refs and the task branches, 463
        // T156), the tools' branch and the correctness tier's two
        let (name, rev) = crate::built::tools_ref(common);
        let tools = if rev.starts_with("refs/") {
            rev.to_owned()
        } else {
            format!("refs/remotes/{rev}")
        };
        let tips = Tips::read(
            cwd,
            &[
                REFS,
                TASK_BRANCHES,
                &tools,
                "refs/heads/develop",
                "refs/heads/staging",
            ],
        );
        let refs: BTreeSet<String> = tips.hand_ins();
        let all = log::hand_ins(&pool);
        let hand_ins = log::on_lane(all.clone(), &refs, &lane);
        // 470 T97: what origin/main holds, of the hand-ins and of the repairs answering the ejected among them, and every hand-in's
        // subject, from ONE `git log --no-walk` and ONE walk of origin/main, where `repaired_on`, `landed_on` and the subjects asked
        // three `git log`s and two walks (0.8 s of 1.4 s in git at load 32, 2026-12-04)
        let repairs_of = log::Repaired::of(&hand_ins, &lane, &pool);
        let mut asked: Vec<String> = hand_ins.iter().map(|h| h.commit.clone()).collect();
        asked.extend(repairs_of.commits());
        let (held, subjects) =
            l7r_gate_task_base::held::held_and_subjects(cwd, "origin/main", &asked);
        // AN EJECTED HAND-IN ITS REPAIR LANDED IS HISTORY (468 T128): `state` reads it ejected before landed (461 T136), so it
        // read `ejected -> repair <r>` for good once its repair reached main (468 T93 / r179)
        let repaired = repairs_of.on(&held);
        let hand_ins: Vec<_> = hand_ins
            .into_iter()
            .filter(|h| !repaired.contains_key(&h.commit))
            .collect();
        let mut texts = l7r_records::features::tasks::TextsAt::new(cwd, "origin/main");
        let on_main = log::landed_given(&held, &mut texts, &hand_ins, &lane);
        let batches = log::batches(&lane);
        Self {
            tips,
            name,
            tools,
            lane: lane.to_vec(),
            all,
            hand_ins,
            on_main,
            batches,
            subjects,
            texts,
        }
    }

    fn world(&self) -> World<'_> {
        World {
            hand_ins: &self.hand_ins,
            all: &self.all,
            on_main: &self.on_main,
            log: &self.lane,
            batches: &self.batches,
        }
    }

    // The hand-ins waiting, told apart by the stage each is queued for ([`Queued`]).
    fn queued(&self, cwd: &Path, common: &Path) -> Queued {
        let states = log::states(&self.world());
        let commits: Vec<String> = self
            .hand_ins
            .iter()
            .zip(states)
            .filter(|(_, s)| *s == HandInState::Waiting)
            .map(|(h, _)| h.commit.clone())
            .collect();
        let staged = matches!(
            l7r_lane::tiers::hand_in_base(common),
            Ok(l7r_base::builder_pool::Base::Staged)
        );
        let held =
            staged.then(|| l7r_gate_task_base::held::held_by(cwd, "refs/heads/develop", &commits));
        let promoted = held
            .as_ref()
            .map(|h| commits.iter().filter(|c| h.contains(*c)).count());
        let on_staging = held
            .map(|h| {
                commits
                    .iter()
                    .filter(|c| !h.contains(*c))
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();
        Queued {
            waiting: commits.len(),
            promoted,
            on_staging,
        }
    }
}

// A HAND-IN IS QUEUED FOR ONE STAGE AT A TIME (494 T47; the GM 2026-12-19: "if something has not reached develop yet then it
// shouldn't be counted as queued for validation, and if it's queued for validation then surely it's already reached develop and
// thus isn't queued for promotion, right?"): of the hand-ins waiting, those `develop` holds are validation's and the rest, on
// `staging` alone, promotion's. `develop` is asked as `origin/main` is (`held_by`: the commit's author's time and subject in its
// history), never by a ref, so a promoted hand-in is not lost from the count (470 T162). Where the hand-ins pass no `staging`
// (the hand-in base is not `staged`) there is one queue, validation's.
struct Queued {
    waiting: usize,
    // Those `develop` holds; none where the hand-ins pass no `staging`.
    promoted: Option<usize>,
    // The commits of the rest, on `staging` alone (497 T89): promotion's; none where the hand-ins pass no `staging`.
    on_staging: Vec<String>,
}

// THE STATUS SEGMENT'S TWO QUEUES (470 T162, 497 T89), from one [`Reading`]: `validation` the hand-ins waiting that `develop` holds,
// `promotion` the commits of those on `staging` alone - each a hand-in, never a filing, a merge or an ejection's revert.
pub(crate) struct Stages {
    pub(crate) validation: usize,
    pub(crate) promotion: Vec<String>,
}

// The status segment's [`Stages`] under `common`, its refs from `cwd`.
#[must_use]
pub(crate) fn stage_queues(cwd: &Path, common: &Path) -> Stages {
    let q = Reading::read(cwd, common).queued(cwd, common);
    Stages {
        validation: q.promoted.unwrap_or(q.waiting),
        promotion: q.on_staging,
    }
}

// `make lane`'s `<m> waiting`, and after it the stage each waits for where there are two: ` (1 for promotion, 3 for validation)`,
// a stage none waits for left out.
fn waiting_words(waiting: usize, promoted: Option<usize>) -> String {
    let stages: Vec<String> = promoted
        .map(|v| [(waiting - v, "promotion"), (v, "validation")])
        .into_iter()
        .flatten()
        .filter(|(n, _)| *n > 0)
        .map(|(n, stage)| format!("{n} for {stage}"))
        .collect();
    if stages.is_empty() {
        format!("{waiting} waiting")
    } else {
        format!("{waiting} waiting ({})", stages.join(", "))
    }
}

// The hand-ins of `states` waiting: `make lane`'s `<m> waiting`.
fn waiting(states: &[HandInState]) -> usize {
    states
        .iter()
        .filter(|s| **s == HandInState::Waiting)
        .count()
}

// The refs `make lane` reads, by ONE `git for-each-ref` (470 T97: four calls before - the done refs, the tools' branch, develop and
// staging): each ref's full name and the object it names.
struct Tips(Vec<(String, String)>);

impl Tips {
    // `patterns`' refs under `cwd` (a `for-each-ref` pattern: a full name, or a prefix ending `/`); none where git fails.
    fn read(cwd: &Path, patterns: &[&str]) -> Self {
        let mut args = vec!["for-each-ref", "--format=%(refname) %(objectname)"];
        args.extend(patterns);
        Self(
            git(cwd, &args)
                .unwrap_or_default()
                .lines()
                .filter_map(|l| l.split_once(' '))
                .map(|(r, o)| (r.to_owned(), o.to_owned()))
                .collect(),
        )
    }

    // The commits the hand-in refs keep - a done ref or a task branch, read by `task_refs::names` as its reader does (463 T156).
    fn hand_ins(&self) -> BTreeSet<String> {
        self.0
            .iter()
            .filter(|(r, _)| !l7r_lane::task_refs::names(r).is_empty())
            .map(|(_, o)| o.clone())
            .collect()
    }

    // The object `name` (a full ref name) names, where it stands.
    fn at(&self, name: &str) -> Option<&str> {
        self.0
            .iter()
            .find(|(r, _)| r == name)
            .map(|(_, o)| o.as_str())
    }
}

// A FIX-UP WHOSE BUILDER DID NOT START, SAID UNDER ITS BATCH (477 T513): where batch `b` awaits its fix-up and the last run-list
// dispatch of its repair in `log` is a refused brief or a failed start (`dispatch::run::REFUSED`), its time and what it said;
// "" where a later dispatch started it, or none was tried. WHY: lane-468 sat 40 minutes awaiting its fix-up r512, its builder
// never started and no line of `make lane` saying why.
fn unstarted(log: &[serde_json::Value], b: &log::Batch) -> String {
    let repair = b
        .lines
        .iter()
        .rev()
        .find(|l| l["event"] == "fixup")
        .and_then(|l| l["repair"].as_str())
        .filter(|_| b.state == log::BatchState::Fixing);
    let Some(repair) = repair else {
        return String::new();
    };
    let tail = format!("(repair {repair})");
    let last = log.iter().rev().find(|l| {
        l["event"] == crate::moves::MOVE
            && (l["move"] == crate::dispatch::run::REFUSED
                || l["move"] == crate::dispatch::run::DISPATCHED)
            && l["task"].as_str().is_some_and(|t| t.ends_with(&tail))
    });
    last.filter(|l| l["move"] == crate::dispatch::run::REFUSED)
        .map(|l| {
            format!(
                "  its fix-up's builder did not start ({}): {}\n",
                l["utc"].as_str().unwrap_or_default(),
                l["said"].as_str().unwrap_or_default()
            )
        })
        .unwrap_or_default()
}

// What `make lane` prints of `w`: the hand-ins not yet landed or superseded (the landed are history, the log's), each with its
// state; each open batch and, under it and under the last landed batch's line, each `flaky` line of that batch (461 T127); the repairs open (`repairs`, the queue's reader's, as
// [`log::repairs_open`] names them), and under them each batch's fix-up entry with the command that briefs its builder (461
// T169): a fix-up is briefed by that command alone, and its batch waits whole on it. `promoted` is [`Queued`]'s.
#[must_use]
pub fn report(
    w: &World,
    subjects: &BTreeMap<String, String>,
    repairs: &[Repair],
    promoted: Option<usize>,
) -> String {
    let states = log::states(w);
    let waiting = waiting_words(waiting(&states), promoted);
    let live: Vec<_> = w
        .hand_ins
        .iter()
        .zip(states)
        .filter(|(_, s)| !matches!(s, HandInState::Landed | HandInState::Superseded))
        .collect();
    let mut out = format!("lane: {} hand-in(s) on the lane, {waiting}\n", live.len());
    for (h, s) in &live {
        let _ = writeln!(
            out,
            "  {} {}  {}  {s}  {}  \"{}\"",
            h.feature,
            h.tasks.join(","),
            h.commit.get(..10).unwrap_or(&h.commit),
            h.at,
            subjects.get(&h.commit).map_or("", String::as_str)
        );
    }
    let open: Vec<_> = w.batches.iter().filter(|b| b.open()).collect();
    if open.is_empty() {
        out.push_str("lane: no batch open\n");
    }
    for b in open {
        let _ = writeln!(
            out,
            "lane: batch {} {}, {} change(s)",
            b.id,
            b.state,
            b.changes.len()
        );
        out.push_str(&unstarted(w.log, b));
        out.push_str(&log::flaky_rows(&b.lines));
    }
    let last = w.log.iter().rev().find(|l| l["event"] == "landed");
    match last {
        Some(l) => {
            let count = |k: &str| l[k].as_array().map_or(0, Vec::len);
            let _ = writeln!(
                out,
                "lane: the last landed batch {}: {} landed, {} ejected, {} run(s), {} minutes",
                l["batch"].as_str().unwrap_or_default(),
                count("landed"),
                count("ejected"),
                l["runs"],
                l["minutes"]
            );
            // 461 T127: its flaky suites, from the lines of the batch that landed (the last of that id)
            let id = l["batch"].as_str().unwrap_or_default();
            if let Some(b) = w.batches.iter().rev().find(|b| b.id == id) {
                out.push_str(&log::flaky_rows(&b.lines));
            }
        }
        None => out.push_str("lane: no batch landed yet\n"),
    }
    if repairs.is_empty() {
        out.push_str("lane: no repair open\n");
    } else {
        let ids: Vec<&str> = repairs.iter().map(|r| r.id.as_str()).collect();
        let _ = writeln!(out, "lane: repairs open: {}", ids.join(", "));
    }
    for r in repairs.iter().filter(|r| r.kind == FIXUP) {
        let _ = writeln!(
            out,
            "  {} the fix-up of batch {}: {}",
            r.id,
            r.batch,
            r.command()
        );
    }
    out
}

mod stop;
mod ticked_ejected;

#[cfg(test)]
pub(crate) mod tests;
