// The lane's command line, `karo-gate lane <verb>`. Most verbs are behind a `make` target; [`USAGE`] names the main ones. `make lane`
// (`status`) says each hand-in on the lane and its state, each open batch and its state, the last landed batch and the repairs open. All of
// it is computed from the pool's log, the hand-in refs, `origin/main` as the clone last fetched it, and the lane's log, so there is no kept
// state that could fall out of step. `status` only reads: it fetches and creates nothing, and an empty lane ends 0.
//
// The other verbs are dispatched here and live in modules of their own: `runner.rs` (`start`, and the runner's own `--work`), `stop.rs`,
// `wake.rs` (`wait`, the coordinator's wake-up), `hold.rs` (`hold`, `release`), `end.rs` (an open batch ended on the round arbiter's
// ruling) and `tiers.rs` (the settings of the three branches), among others.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use karo_gate_core::Reply;
use karo_gate_task_base::held::REFS;
use karo_lane::lane_log::tail::Rows;
use karo_lane_facts::ref_names::TASK_BRANCHES;
use karo_queue::builder_queue::repairs::{Repair, FIXUP};

use crate::asks::{Asks, Programs};
use crate::dispatch::run::restart::over;
use crate::dispatch::run::stop as run_stop;
use crate::git::common_dir;
use crate::hold;
use crate::log::{self, HandInState, World};
use crate::mend;
use crate::quiet_job;
use crate::runner;
use crate::supervised::Which;
use crate::wake;
use crate::watchdog::apart;

const USAGE: &str = "usage: karo-gate lane status|start [--tier lane|check]|stop [--now] [--tier lane|check]|wait|watchdog [stop|restart|report|turns|screen-turns|screen-drawn|passed-over|slow-run]|hold|release|end|eject|develop-fix|promotion-mend|quiet-job|desk|spec-cycle|builders-start|run-stop|restart-override|restart-reviews|work-price|segment|tiers [set <knob>=<value> --why <reason>]|review <verb> <batch> ... (make lane, make lane-start [TIER=lane|check], make lane-stop [NOW=1] [TIER=lane|check], make lane-wait, make watchdog, make watchdog-stop REASON= [FOR=] [WORDS=], make watchdog-restart, make watchdog-report, make slow-run [RUN=], make session-turns [DAYS=], make lane-hold REASON=, make lane-release, make lane-end BATCH= REASON=, make lane-eject BATCH= C= REASON=, make develop-fix C= BATCH= CRATE= REASON=, make promotion-mend C= [BATCH=] [ANSWERS=], make quiet-job SCRIPT= WHAT=, make desk ASK=|EVERY=, make spec-cycle F= WHAT= HEADING=, make restart-override T= F= REASON=, make restart-reviews, make work-price, make tiers [SET=<knob>=<value> REASON=], make tier-review, make status-line [DRAFT=<file>], scripts/statusline-segment)\n";

// The coordinator watchdog's verbs: the watch itself, one read of its own that it asks of a child of its program, its stop with the
// session's reason, its restart, the share of its wakes acted on, and the session's turns a day.
fn watchdog(words: &[&str], common: &Path, env: &dyn Fn(&str) -> Option<String>) -> Reply {
    match words {
        [] => crate::watchdog::cli(common, env, &apart::child),
        ["ask", what] => apart::cli(common, env, &crate::segment::shown, what),
        ["stop"] => {
            let (reason, minutes, words) = (env("REASON"), env("FOR"), env("WORDS"));
            let quiet = (minutes.as_deref(), words.as_deref());
            crate::watchdog::stop(common, reason.as_deref(), quiet, hold::now())
        }
        ["restart"] => crate::watchdog::restart::cli(common),
        ["slow-run"] => crate::watchdog::slow_run_cli(common, env, hold::now()),
        ["turns"] => crate::watchdog::turns_cli(common, env),
        ["screen-turns"] => {
            let now = karo_gate_core::record::repo::utc_now();
            crate::watchdog::screen_turns_cli(common, env, &now)
        }
        ["screen-drawn"] => {
            let now = karo_gate_core::record::repo::utc_now();
            crate::watchdog::screen_drawn_cli(common, env, &now)
        }
        ["passed-over"] => {
            let now = karo_gate_core::record::repo::utc_now();
            crate::watchdog::passed_over_cli(common, env, &now)
        }
        _ => crate::watchdog::report_cli(common, env, hold::now()),
    }
}

// `karo-gate lane <args>` from `cwd`, any tree of the clone; `exe` is this binary, which `start` runs again as the runner, and `env`
// the process's environment (the runner's knobs).
#[must_use]
pub fn cli(args: &[String], cwd: &Path, exe: &Path, env: &dyn Fn(&str) -> Option<String>) -> Reply {
    cli_in(args, cwd, exe, env, &Programs(cwd))
}

// [`cli`] with the clone it is asked in, and what `git` and `date` say there, given by `asks`.
pub(crate) fn cli_in(
    args: &[String],
    cwd: &Path,
    exe: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    asks: &dyn Asks,
) -> Reply {
    let in_clone = |verb: &dyn Fn(&Path) -> Reply| {
        clone_or(asks.clone_dir(), cwd).map_or_else(|refused| refused, |common| verb(&common))
    };
    // how long a runner is waited for, to start and to end
    let start_s = asks.wait_s(crate::locks::START_WAIT_S);
    let stop_s = asks.wait_s(crate::locks::STOP_WAIT_S);
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    // where every build reads the compiler places
    let slots = || karo_lane::compiler_places::dir(Path::new(&env("HOME").unwrap_or_default()));
    match words.as_slice() {
        ["status", ..] => status(cwd, asks),
        // the status line's one line, nothing outside a repository
        ["segment"] => crate::segment::cli(cwd, asks),
        // the status line's redraw: the line kept, a refresh started beside it (`segment/kept.rs`)
        ["segment", "--cached"] => {
            crate::segment::kept::cached(cwd, exe, std::time::Instant::now())
        }
        ["segment", "--refresh"] => crate::segment::kept::refresh(cwd, asks),
        // the line a draft of the format would give now, its errors named; the tracked file's where no draft is given
        ["segment", "--draft"] => crate::segment::draft::cli(cwd, None, asks),
        ["segment", "--draft", file] => crate::segment::draft::cli(cwd, Some(file), asks),
        // Both tiers' runners, or the one `--tier` names. The lane's is first, since its start builds the program the correctness tier's
        // runs. Under a standing hold only the correctness tier's starts: the hold does not hold it.
        ["start", rest @ ..] => match tier_named(rest) {
            Ok(one) => in_clone(&|c| start(c, (exe, start_s), one)),
            Err(refused) => refused,
        },
        // Both runners, the lane's first, then a closing line naming what became of each (`stop.rs`); or the one `--tier` names, the other
        // left running. `--now` with none named is refused, saying what each would lose.
        ["stop", "--now", rest @ ..] => match tier_named(rest) {
            Ok(one) => in_clone(&|c| stop::now(c, one, stop_s, hold::now())),
            Err(refused) => refused,
        },
        ["stop", rest @ ..] => match tier_named(rest) {
            Ok(one) => in_clone(&|c| stop::stop(c, false, one, stop_s)),
            Err(refused) => refused,
        },
        ["wait"] => in_clone(&|c| wake::wait_cli(c, env)),
        ["watchdog", rest @ ..]
            if matches!(
                rest,
                [] | ["stop"
                    | "restart"
                    | "report"
                    | "turns"
                    | "screen-turns"
                    | "screen-drawn"
                    | "passed-over"
                    | "slow-run"]
                    | ["ask", _]
            ) =>
        {
            in_clone(&|c| watchdog(rest, c, env))
        }
        // the reason and the holder from the environment, as `make lane-hold REASON= [WHO=]` exports them; `WIND_DOWN=1` a wind-down
        ["hold"] => in_clone(&|c| {
            let (reason, who) = (env("REASON"), env("WHO"));
            let wind_down = env("WIND_DOWN").is_some_and(|v| v.trim() == "1");
            hold::hold_as(
                c,
                cwd,
                (reason.as_deref(), who.as_deref()),
                wind_down,
                stop_s,
            )
        }),
        ["release"] => in_clone(&|c| {
            hold::release(c, &|| {
                runner::start(c, &runner::runner_exe(c, exe), "setsid", start_s)
            })
        }),
        // an open batch ended on the round arbiter's ruling, `make lane-end BATCH= REASON=` exporting both
        ["end"] => in_clone(&|c| {
            let (batch, reason) = (env("BATCH"), env("REASON"));
            crate::end::end(c, cwd, batch.as_deref(), reason.as_deref())
        }),
        // one change of an open batch asked ejected on the round arbiter's ruling, `make lane-eject BATCH= C= REASON=`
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
        [verb @ ("builders-start" | "run-stop" | "restart-override" | "restart-reviews"
        | "work-price")] => in_clone(&|c| run_list(verb, c, env)),
        // the correctness tier carried past a commit on the round arbiter's ruling, `make tier-carry C= REASON=`
        ["tier-carry"] => in_clone(&|c| {
            let (change, reason) = (env("C"), env("REASON"));
            crate::tier_carry::carry(c, cwd, change.as_deref(), reason.as_deref())
        }),
        // a fix of what stops promotion put onto develop at once, `make develop-fix C= CRATE= REASON= [BATCH=] [SKIP_CHECK=]`
        ["develop-fix"] => in_clone(&|c| develop_fix::cli(c, cwd, exe, env, (start_s, stop_s))),
        // a mend of a red promotion answered for and owed, `make promotion-mend C= [BATCH=] [ANSWERS=]`
        ["promotion-mend"] => in_clone(&|c| {
            let word = |name: &str| env(name).unwrap_or_default();
            let ask = mend::Ask {
                change: word("C"),
                batches: word("BATCH"),
                answers: word("ANSWERS"),
            };
            mend::cli(c, cwd, &ask, karo_lane::owed_due::news::secs(hold::now()))
        }),
        // an ask for the session's helper, `make desk ASK= | EVERY=`
        ["desk"] => in_clone(&|c| {
            let asked = [env("ASK"), env("EVERY")];
            crate::watchdog::desk::cli(c, cwd, asked, hold::now())
        }),
        // a spec or plan amendment's cycle: its ask, `make spec-cycle`, and the cycle itself, which the runner starts
        ["spec-cycle"] => in_clone(&|c| {
            karo_gate_lane_dispatch::spec_cycle::ask::cli(
                c,
                env,
                &karo_gate_core::record::repo::utc_now(),
            )
        }),
        ["spec-cycle", "run", feature] => in_clone(&|c| {
            karo_gate_lane_dispatch::spec_cycle::hands::cli(c, &|k| karo_text::env::opt(k), feature)
        }),
        // a script run apart from the session, `make quiet-job SCRIPT= WHAT=`, and that job itself
        ["quiet-job"] => in_clone(&|c| {
            let asked = (env("SCRIPT"), env("WHAT"));
            quiet_job::start(
                c,
                cwd,
                (exe, "setsid"),
                asked,
                &karo_gate_core::record::repo::utc_now(),
            )
        }),
        [karo_lane::quiet_job::FLAG, id, script, what] => in_clone(&|c| {
            let now = karo_gate_core::record::repo::utc_now;
            quiet_job::work(c, (id, script, what), &mut std::io::stdin(), &now)
        }),
        // a repair whose change is already on origin/main answered moot, `make repair-moot R= REASON=` exporting both
        ["moot"] => in_clone(&|c| moot_freeing(c, cwd, env)),
        ["tiers"] => in_clone(&|c| crate::tiers::show_here(c, &slots())),
        ["tiers", "set", pair, "--why", why] => in_clone(&|c| {
            let now = karo_gate_core::record::repo::utc_now();
            crate::tiers::set_here(c, cwd, pair, why, &now, &slots())
        }),
        // the record's commit, alone and filed onto `staging`, the last step of each target that writes a setting
        ["setting-filed", paths @ ..] => {
            crate::review::setting::cli(cwd, env("MSG").as_deref(), paths)
        }
        // the tier review of a batch, `make tier-review`
        ["review", rest @ ..] => in_clone(&|c| {
            crate::review::cli(rest, c, cwd, &karo_gate_core::record::repo::utc_now())
        }),
        ["--work", common] => runner::work_cli(Path::new(common), env),
        ["--work", "--tier", "check", common] => runner::check::work_cli(Path::new(common), env),
        // a runner's supervisor, which starts it again where it dies with work waiting
        ["--supervise", which, launcher, common] => match crate::supervised::Which::parse(which) {
            Some(w) => {
                runner::supervise::supervise_cli(w, Path::new(launcher), Path::new(common), env)
            }
            None => reply(String::new(), USAGE.to_owned(), 2),
        },
        _ => reply(String::new(), USAGE.to_owned(), 2),
    }
}

// The runner `--tier lane|check` names in what follows `start` or `stop` (`TIER=`), none where nothing follows; anything else is the
// usage's refusal.
fn tier_named(rest: &[&str]) -> Result<Option<Which>, Reply> {
    let one = match rest {
        [] => return Ok(None),
        ["--tier", name] => Which::parse(name),
        _ => None,
    };
    one.map(Some)
        .ok_or_else(|| reply(String::new(), USAGE.to_owned(), 2))
}

// `make lane-start [TIER=]`: the runner `one` names started, else both, the lane's first. A standing hold keeps the lane's from starting,
// never the correctness tier's. Where both are asked the hold is said and the lane's passed over; where the lane's alone is asked, the
// runner's own refusal answers.
fn start(c: &Path, (exe, wait_s): (&Path, f64), one: Option<Which>) -> Reply {
    let exe = runner::runner_exe(c, exe);
    let check = || runner::check::start(c, &exe, "setsid", wait_s);
    if one == Some(Which::Check) {
        return check();
    }
    let lane = match hold::standing(c).filter(|_| one.is_none()) {
        Some(h) => reply(hold::alone(&h, hold::now()), String::new(), 0),
        None => runner::start(c, &exe, "setsid", wait_s),
    };
    if one.is_some() {
        return lane;
    }
    both(lane, &check())
}

// The session's verbs over the runner's run-list builders: `builders-start`, tasks started by name; `run-stop`, one ended, its task held and its clean tree freed;
// `restart-override`, its word over a restart review's verdict; `restart-reviews`, the reviews and overrides counted; and `work-price`, each feature's spend beside its price.
fn run_list(verb: &str, c: &Path, env: &dyn Fn(&str) -> Option<String>) -> Reply {
    let now = karo_gate_core::record::repo::utc_now();
    match verb {
        "builders-start" => crate::dispatch::run::named::cli(c, env, &now),
        "run-stop" => run_stop::cli(c, env, &now, Path::new("/proc")),
        "restart-override" => over::overrule(c, env, &now),
        "work-price" => crate::dispatch::run::priced::cli(c, &now),
        _ => over::count(c),
    }
}

// `lane moot` (`crate::moot::cli`), then the closed repair's clean pool tree freed (`watchdog::heal::free_closed`): otherwise the tree
// stays held for a repair that nobody will build.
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

// `karo-gate land ...` under a hand landing's own hold (`hold.rs`'s `Hand`): the landing `land` (the land crate's `cli_held`, handed in by
// its door `karo_gate_land::lane_door`) from `cwd`, the hold's lines on stderr as they come, its release starting the runner (`exe`'s) as
// `make lane-release` does.
#[must_use]
pub fn held(args: &[String], cwd: &Path, exe: &Path, land: &HeldLanding<'_>) -> Reply {
    held_by(
        args,
        cwd,
        (exe, crate::locks::START_WAIT_S),
        common_dir(cwd),
        land,
    )
}

// A landing run under a hand hold: `karo_gate_land::cli_held`'s shape.
type HeldLanding<'a> = dyn Fn(&[String], &Path, &dyn karo_gate_land_run::HandHold) -> Reply + 'a;

// [`held`] with the clone git `found` ([`common_dir`]'s answer) and the landing `land` it holds the lane for: the land crate's in the
// binary, a stand-in in a test (a whole landing is no unit test's). Where git never answered, no landing starts: run without a hold, it
// could land beside a batch.
fn held_by(
    args: &[String],
    cwd: &Path,
    exe: (&Path, f64),
    found: Result<Option<PathBuf>, String>,
    land: &HeldLanding<'_>,
) -> Reply {
    let common = match found {
        Ok(common) => common,
        Err(e) => return unanswered(cwd, &e),
    };
    let start = || in_lane(common.as_deref(), cwd, exe);
    let hand = hold::Hand {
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
fn in_lane(common: Option<&Path>, cwd: &Path, (exe, wait_s): (&Path, f64)) -> Reply {
    common.map_or_else(
        || nowhere(cwd),
        |c| runner::start(c, &runner::runner_exe(c, exe), "setsid", wait_s),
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

// A git that never said which clone `cwd` is in: an error, never read as "no repository".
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

// Two runners' replies as one: their words in order, the worse exit.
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
fn status(cwd: &Path, asks: &dyn Asks) -> Reply {
    let common = match clone_or(asks.clone_dir(), cwd) {
        Ok(common) => common,
        Err(refused) => return refused,
    };
    said(&common, cwd, asks)
}

// [`status`] of the clone `common`, its refs and tasks as `asks` gives them.
fn said(common: &Path, cwd: &Path, asks: &dyn Asks) -> Reply {
    let mut r = Reading::read(common, asks);
    let repairs = karo_queue::builder_queue::repairs::open(common);
    // a standing hold first, with its age and reason
    let held = hold::status_line(common, hold::now());
    // the validation switch off, said beside the hold: main not moving is then deliberate, no stall
    let held = held + &crate::validation::status_line(common, hold::now());
    let built = crate::built::built_line(common, &r.lane, r.name, r.tips.at(&r.tools));
    // the correctness tier's lines, after the lane's
    let check = asks.check(common, &|b| {
        r.tips.at(&format!("refs/heads/{b}")).map(str::to_owned)
    });
    // promotion held for an ejected change's repair, the repair and its builder named
    let check = check + &crate::segment::waits::status_line(common, asks);
    // the lane's tree's lock held by another: why a hand-in shows waiting with no batch formed
    let tree = crate::tree_lock::status_line(common);
    // a runner's step waiting long on a lock, and who holds it
    let tree = tree + &crate::lock_wait::status_line(&r.lane, &asks.proc());
    // the state the runner's step declines a batch in, where one stands
    let tree = tree + &crate::run::declines::status_line(&r.lane);
    // a task ticked over its ejected work while its repair reads open, by the queue's reading rather than by done or moot lines alone
    let open: BTreeSet<String> = repairs.iter().map(|x| x.id.clone()).collect();
    let ticked = ticked_ejected::line(&r.all, &r.lane, &open, &mut r.texts);
    // the open detection tasks with their age, after the hold
    let detection = crate::detection::status_line(common, cwd, hold::now());
    // origin/main unmoved behind develop, a plain report line: no stall, no wake
    let main = asks
        .main_report(common, hold::now())
        .map(|l| l + "\n")
        .unwrap_or_default();
    reply(
        // each runner's supervisor and its last restart or gave-up line, after the tier's
        held + &detection
            + &tree
            + &report(
                &r.world(),
                &r.subjects,
                &repairs,
                r.queued(common, asks).promoted,
            )
            + &ticked
            + &built
            + &check
            + &main
            + &runner::supervise::status_line(common),
        String::new(),
        0,
    )
}

// WHAT `make lane` READS OF THE HAND-INS, from the clone `common` and what git says of its refs: the hand-ins on the lane, what `origin/main`
// holds of them, the batches and every hand-in's subject. `make lane` and the status segment's queues ([`stage_queues`]) share this one
// reading, so the segment's `<m> queued` is always `make lane`'s `<m> for validation`.
struct Reading {
    tips: Tips,
    // The tools' branch as `make lane` names it, and its full ref.
    name: &'static str,
    tools: String,
    lane: Arc<Rows>,
    all: Vec<log::HandIn>,
    hand_ins: Vec<log::HandIn>,
    on_main: BTreeSet<String>,
    batches: Vec<log::Batch>,
    subjects: BTreeMap<String, String>,
    // origin/main's tasks read once a feature, shared by the landed reading and the repairs'.
    texts: karo_records::features::tasks::TextsAt,
}

impl Reading {
    fn read(common: &Path, asks: &dyn Asks) -> Self {
        let pool = crate::log::pool(common);
        let all = log::hand_ins(&pool);
        let lane = log::read(common);
        let batches = log::batches(&lane);
        Self::over(asks, (lane, pool), (all, batches))
    }

    // [`Reading::read`] over the lane's log and the pool's as the caller read them, the pool's hand-ins `all` and the lane's `batches`.
    // NAMES MAIN: says where main itself stands
    fn over(
        asks: &dyn Asks,
        (lane, pool): (Arc<Rows>, Arc<Rows>),
        (all, batches): (Vec<log::HandIn>, Vec<log::Batch>),
    ) -> Self {
        // Git was most of this command's time, so every ref `make lane` reads comes from one `for-each-ref`: the hand-in refs (the done
        // refs and the task branches), the tools' branch and the correctness tier's two.
        let (name, rev) = crate::built::TOOLS_REF;
        let tools = if rev.starts_with("refs/") {
            rev.to_owned()
        } else {
            format!("refs/remotes/{rev}")
        };
        let tips = Tips(asks.refs(&[
            REFS,
            TASK_BRANCHES,
            &tools,
            "refs/heads/develop",
            "refs/heads/staging",
        ]));
        let refs: BTreeSet<String> = tips.hand_ins();
        let hand_ins = log::on_lane(all.clone(), &refs, &lane);
        // For the same reason one `git log --no-walk` and one walk of origin/main give what origin/main holds, of the hand-ins and of the
        // repairs answering the ejected among them, and every hand-in's subject.
        let repairs_of = log::Repaired::of(&hand_ins, &lane, &pool);
        let mut asked: Vec<String> = hand_ins.iter().map(|h| h.commit.clone()).collect();
        asked.extend(repairs_of.commits());
        let (held, subjects) = asks.held("origin/main", &asked);
        // An ejected hand-in whose repair landed is history. `state` reads a hand-in as ejected before it reads it as landed, so one left
        // in the list would be shown as `ejected -> repair <r>` forever.
        let repaired = repairs_of.on(&held);
        let hand_ins: Vec<_> = hand_ins
            .into_iter()
            .filter(|h| !repaired.contains_key(&h.commit))
            .collect();
        let mut texts = asks.tasks();
        let on_main = log::landed_given(&held, &mut texts, &hand_ins, &lane);
        Self {
            tips,
            name,
            tools,
            lane,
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
    fn queued(&self, common: &Path, asks: &dyn Asks) -> Queued {
        let states = log::states(&self.world());
        let commits: Vec<String> = self
            .hand_ins
            .iter()
            .zip(states)
            .filter(|(_, s)| *s == HandInState::Waiting)
            .map(|(h, _)| h.commit.clone())
            .collect();
        let staged = karo_os::work_base::tiered(common);
        let held = staged.then(|| asks.held("refs/heads/develop", &commits).0);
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

// PROCESS: STATUS_LINE_SAYS_EACH_ONCE.one_stage_at_a_time
// A HAND-IN IS QUEUED FOR ONE STAGE AT A TIME: of the hand-ins waiting, those `develop` holds wait for validation, and the rest, on
// `staging` alone, for promotion. `develop` is asked as `origin/main` is (`held_by`: the commit's author's time and subject in its
// history), never by a ref, so that a promoted hand-in is not lost from the count. Where the repository has no `staging`
// there is one queue, validation's.
struct Queued {
    waiting: usize,
    // Those `develop` holds; none where there is no `staging`.
    promoted: Option<usize>,
    // The commits of the rest, on `staging` alone: promotion's; none where there is no `staging`.
    on_staging: Vec<String>,
}

// THE STATUS SEGMENT'S TWO QUEUES, from one [`Reading`]: `validation` the hand-ins waiting that `develop` holds, `promotion` the commits of
// those on `staging` alone - each a hand-in, never a filing, a merge or an ejection's revert.
pub(crate) struct Stages {
    pub(crate) validation: usize,
    pub(crate) promotion: Vec<String>,
}

// The status segment's [`Stages`] over `logs`, its one reading of the logs, which holds the lines a hand-in's state is read from; the refs
// as `asks` gives them.
#[must_use]
pub(crate) fn stage_queues(asks: &dyn Asks, logs: &karo_lane::lane_wake::Reading) -> Stages {
    let common = logs.common();
    let (lane, pool) = logs.logs();
    let batches = karo_lane::lane_log::batch_states(&lane);
    let all = logs.hand_ins().to_vec();
    let r = Reading::over(asks, (lane, pool), (all, batches));
    let q = r.queued(common, asks);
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

// The refs `make lane` reads, by ONE `git for-each-ref`: each ref's full name and the object it names.
struct Tips(Vec<(String, String)>);

impl Tips {
    // The commits the hand-in refs keep: a done ref or a task branch, told by `karo_lane_facts::ref_names::names`, the reader of both.
    fn hand_ins(&self) -> BTreeSet<String> {
        self.0
            .iter()
            .filter(|(r, _)| !karo_lane_facts::ref_names::names(r).is_empty())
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

// A FIX-UP WHOSE BUILDER DID NOT START, SAID UNDER ITS BATCH: where batch `b` awaits its fix-up and the last run-list dispatch of its
// repair in `log` is a refused brief or a failed start (`dispatch::run::REFUSED`), its time and what it said; "" where a later dispatch
// started it, or none was tried. Without the line the batch waits for a builder that does not exist and `make lane` does not say why.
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

// What `make lane` prints of `w`: the hand-ins not yet landed or superseded (the landed are history, the log's), each with its state; each
// open batch, and under it and under the last landed batch's line each `flaky` line of that batch; the repairs open (`repairs`, the queue's
// reader's), and under them each batch's fix-up entry with the command that briefs its builder, since only that command briefs a fix-up and
// its whole batch waits on it. `promoted` is [`Queued`]'s.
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
                "lane: the last landed batch {}: {} landed, {} ejected, {} run(s), {} minutes beside the builders",
                l["batch"].as_str().unwrap_or_default(),
                count("landed"),
                count("ejected"),
                l["runs"],
                l["minutes"]
            );
            // its flaky suites, from the lines of the batch that landed (the last of that id)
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

mod develop_fix;
mod stop;
mod ticked_ejected;

#[cfg(test)]
pub(crate) mod tests;
