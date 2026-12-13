//! `l7r-gate task-add <feature> [--section FILE] [--physical] [--performance] [--bugfix] [--blocking]` - `make task-add`: a task box, and its plan section,
//! filed with the next free id (feature 385 T64, plan D83). Ported whole from `scripts/task-add.py` by feature 449 T135
//! (`ask:449-phase3-remainder`): the root and the feature's directory are the tick's own ([`crate::tick::repo_root`],
//! [`crate::tick::spec_dir`]), asked in process where the Python ran `l7r-gate tick --resolve`; the section's template is the plan
//! gate's ([`l7r_gate_plan::plan::template`]), which the approach gate reads too.
//!
//! WHY. The GM, 2026-10-18: inserting a task "somewhere in the middle of the task list ... sounds like something that could potentially
//! eat up a lot of tokens if we are doing it by hand. And hence why it should get tooling." Tasks T41-T64 were each added by a
//! hand-written insertion script of 1-2k tokens, and two hand-picked ids (T47, T48) collided with an umbrella heading.
//!
//! THE ID is one more than the highest id of the feature's own tasks in its tasks.md, tasks-done.md (the ticked tasks `make tick`
//! archives, feature 449 T142: an id there is taken), plan.md and plan-done.md. THE BOX goes before
//! the GM-review box (as `claims-carry` places its boxes), else at the end, with its research line. THE SECTION, given, is a file whose
//! text has `{T}` for the id; it goes into plan.md before the feature's `## T<n> - the close` heading, else at the end; none given, the
//! template stub goes there at review-tier `builder` alone, and past it no section at all (484 T56: `check md-size`). The title is
//! `TASK_TITLE`. BEFORE ANY OF IT the tick's archive step runs ([`crate::tick::archived`], 484 T59): the finished plan sections
//! and ticked boxes moved out, so a tasks.md or plan.md `check md-size` holds at its baseline row has their room for the new text;
//! where nothing finished is left the refusal stands, the ratchet's (FR-009). NO LANDS-OPEN MARK OR LINE (feature 405 T32, D4; the GM 2026-10-20): a task nobody has started holds no landing, so a
//! task filed mid-feature needs neither.
//!
//! MAKE QUICK OVER WHAT IT WROTE (feature 451 T19, D16; FR-011): the box and section written, quick's checks run over them
//! ([`quick`]); on a red they run again with the box and section taken out, and where the with-line run has a failure the other lacks,
//! they stay out and the filing is refused, naming those failures; a red the same without the line is reported as already there and
//! the line kept (put in again). `QUICK_OK="<reason>"` files it anyway, recorded by the tool in the guard log (`make guard-log
//! GUARD=task-add`), as `PERF_LATER_OK` is by `make task-start`.
//!
//! ONE FILING AT A TIME, AND ONLY ITS OWN TEXT TAKEN OUT (feature 451 T84, measured 2026-11-21). The run snapshotted tasks.md and
//! plan.md before it wrote, ran quick, and on a red wrote the whole-file snapshots back - its `was`, then its `now` - so any
//! other edit of the two files made while quick ran went with them. Measured in a scratch tree, a stand-in quick sleeping 1 s and red
//! with a finding outside specs/: two `task-add` 0.3 s apart lost BOTH boxes and both sections in 6 of 6 rounds, each run printing
//! "filed ... already red ... so it is kept"; another writer's line appended during the run without the line was lost in 3 of 3 rounds,
//! during the run with it in 0 of 3 (it was in `now`), and on a refusal in 3 of 3. With a green quick and no stagger 0 of 6 were lost,
//! but the id's read then the write is an unlocked read-modify-write. So the run holds the feature's filing lock ([`lock`], an `flock`
//! under the git common directory) from the id's read to quick's last run, and a withdrawal takes out of the CURRENT text the exact box
//! and section this run put in ([`Insert::withdrawn`]), never a copy written back; a red already there runs quick without the line by
//! withdrawing it and putting it in again by the same rules ([`Filing::put_in`]) - not on a copy of the tree, as quick's lines run in the
//! root itself and read what they like of it.

use std::fmt::Write as _;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_gate_plan::plan::template::{PERFORMANCE, RED_EXIT, TEMPLATE};
// the landing lane's feature, under which a `why` `main` repair's builder files what it finds (468 T153) - one constant with the
// round arbiter's record of a lane batch's own ask (477 T36)
use l7r_shared::checks::arbiter::LANE_FEATURE;
use l7r_shared::escape::enough;
use l7r_shared::layout::common_dir;
use l7r_shared::log::Entry;
use l7r_shared::py_text::strip;
use serde_json::Value;

use crate::tick::text::re;
use crate::tick::{repo_root, spec_dir, Env};
use crate::{raised, read_strict, reply, write_file, Reply};
#[cfg(test)]
use id::RESERVED;
use id::{next_id, release, reserve};
use parents::parents;
pub use parents::{cli_wrote_by, PARENTS};

/// The usage line, said where `F=` is not one word or the title is empty.
const USAGE: &str = "usage: make task-add F=<feature> TITLE=\"<what the task does>\" [SECTION=<file with {T}>] [RESEARCH=physical] [PERF=1] [BUGFIX=1] [BLOCKING=1] [REGRESSES=<commit or task>] [KIND=<kind>/<domain>] [FILES=\"<paths>\"] [FOLD_INTO=T<n>]\n";

const PHYSICAL: &str ="      - [ ] research pass  - [ ] source-reader confirmed  - [ ] quote-check confirmed  - [ ] source-applicability confirmed  - [ ] recorded and cited\n";

static GM_BOX: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^- \[[ x]\] GM review\b"));
static CLOSE: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^## T[0-9]+ - the close\b"));

/// What one filing puts into one file: `text` at byte `at` of the text it read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Insert {
    at: usize,
    text: String,
}

impl Insert {
    /// `to` with the text put in.
    pub(crate) fn applied(&self, to: &str) -> String {
        format!("{}{}{}", &to[..self.at], self.text, &to[self.at..])
    }

    /// `now` with the text taken out - the copy nearest `at`, so the one put there when another writer's edit above it moved it - or
    /// `None` when no copy is left.
    fn withdrawn(&self, now: &str) -> Option<String> {
        let at = now
            .match_indices(self.text.as_str())
            .map(|(i, _)| i)
            .min_by_key(|i| i.abs_diff(self.at))?;
        Some(format!("{}{}", &now[..at], &now[at + self.text.len()..]))
    }
}

pub(crate) fn add_box(tasks: &str, tid: &str, title: &str, physical: bool) -> Insert {
    let research = if physical { "physical" } else { "rendering" };
    let boxed = format!(
        "- [ ] {tid} {title}\n      research: {research}\n{}",
        if physical { PHYSICAL } else { "" }
    );
    match GM_BOX.find(tasks).ok().flatten() {
        Some(gm) => Insert {
            at: gm.start(),
            text: boxed,
        },
        None => Insert {
            at: tasks.len(),
            text: format!("{}{boxed}", if tasks.ends_with('\n') { "" } else { "\n" }),
        },
    }
}

fn add_section(plan: &str, tid: &str, section: &str) -> Insert {
    let body = format!("{}\n\n", section.replace("{T}", tid).trim_end_matches('\n'));
    match CLOSE.find(plan).ok().flatten() {
        Some(close) => Insert {
            at: close.start(),
            text: body,
        },
        // ONE blank line before it, the form the by-section merge (`land`'s `carry/sections.rs`, `append`) writes, so a filing that
        // merge rebuilt and the filer's own text meet in a later merge as the same lines (477 T39: a second blank line before each
        // section filed at the end conflicted on every carry of `staging` into the coordinator's tree)
        None => Insert {
            at: plan.len(),
            text: format!("{}{body}", blank_before(plan)),
        },
    }
}

/// What puts one blank line between `plan`'s end and a section after it: none on an empty plan or one already ending in a blank line.
fn blank_before(plan: &str) -> &'static str {
    if plan.is_empty() || plan.ends_with("\n\n") {
        ""
    } else if plan.ends_with('\n') {
        "\n"
    } else {
        "\n\n"
    }
}

/// A section whose checklist item 6 does not route a red result through `make arbiter-ask`.
fn lacks_red_exit(section: &str) -> bool {
    let item6 = l7r_shared::speckit::splitlines(section)
        .into_iter()
        .find(|ln| {
            ln.trim_start_matches(l7r_shared::py_text::is_space)
                .starts_with("6.")
        })
        .unwrap_or("");
    !item6.contains("make arbiter-ask")
}

/// `l7r-gate task-add ...` from `cwd`, `title` what `TASK_TITLE` says; `QUICK_OK` from the environment.
#[must_use]
pub fn cli(words: &[String], cwd: &Path, title: &str) -> Reply {
    cli_kind_with(words, cwd, title, &process_env)
}

/// [`cli`]'s own filing, with the environment's variables read through `env`: the kind tag asked of every box (477 T343,
/// [`kind`]), where `cli_with`, the older tests' entry, and [`cli_wrote`], the tier review's carry, ask none.
pub(crate) fn cli_kind_with(words: &[String], cwd: &Path, title: &str, env: Env) -> Reply {
    cli_into(words, cwd, title, env, &mut wrote::Wrote::default(), true)
}

/// [`cli`], and what the filing wrote ([`wrote::Wrote`]): each file and the exact text a filing it KEPT put into it (its box, its
/// section), none where it kept nothing - what a caller committing only its own lines takes out of the file to find them (477 T132:
/// the tier review's carry) - and each record its archive step changed, its text before and after, kept or refused (484 T62).
#[must_use]
pub fn cli_wrote(words: &[String], cwd: &Path, title: &str) -> (Reply, wrote::Wrote) {
    cli_wrote_with(words, cwd, title, &process_env)
}

/// [`cli_wrote`] with the environment's variables read through `env`.
pub(crate) fn cli_wrote_with(
    words: &[String],
    cwd: &Path,
    title: &str,
    env: Env,
) -> (Reply, wrote::Wrote) {
    let mut wrote = wrote::Wrote::default();
    let said = cli_into(words, cwd, title, env, &mut wrote, false);
    if said.code != 0 {
        wrote.inserted.clear();
    }
    (said, wrote)
}

/// The process's environment, as the production entry reads it.
fn process_env(k: &str) -> Option<String> {
    std::env::var(k).ok()
}

/// One guard-log entry of quick's refusal or its escape (`make guard-log GUARD=task-add`, `make audit`); never fails.
fn record(event: &str, detail: &str, rule: &str) {
    let detail: String = detail.chars().take(400).collect();
    let _ = l7r_shared::log::write(&Entry {
        guard: "task-add",
        event,
        detail: &detail,
        rule,
        context: None,
        input: &Value::Null,
        session_name: "",
    });
}

/// A PERFORMANCE TASK'S EXPECTED BENEFIT (461 T220; the GM 2026-11-30: "you are appropriately prioritizing these efficiency /
/// performance tasks according to how important they are, i.e. how much benefit they are expected to grant?"): `title` as it is
/// filed. A task that is performance work - `PERF=1`, or a `[perf]` title (the set-down hook's reading) - carries the scheduling
/// policy's benefit field ([`l7r_shared::builder_queue::policy::benefit`]): its own, `BENEFIT=` (`TASK_BENEFIT`) written after its
/// leading tags, or, for an unknown, `BENEFIT_OK="<reason>"`, written `[benefit: unknown, GUESS]` and recorded; else it is refused,
/// nothing written, naming the form. A field the title already carries is read by `value`, refused with its error unless it is
/// [`UNKNOWN`] (461 T227). A `BENEFIT=` on any other task is written too, as given.
fn benefit(title: &str, performance: bool, env: Env) -> Result<String, Reply> {
    use l7r_shared::builder_queue::policy::benefit::{tagged, value, FORM, OPEN, UNKNOWN};
    let refuse = |why: String| {
        Err(reply(
            String::new(),
            format!("task-add: refused, nothing written - {why}\n"),
            2,
        ))
    };
    let given = env("TASK_BENEFIT")
        .map(|w| strip(&w).to_owned())
        .unwrap_or_default();
    if !given.is_empty() {
        return match value(&given) {
            Ok(_) if title.contains(OPEN) => refuse(format!(
                "BENEFIT= given, and the title carries its own {OPEN}...]: give one"
            )),
            Ok(_) => Ok(tagged(title, &given)),
            Err(why) => refuse(format!("BENEFIT={why}")),
        };
    }
    let perf = performance || l7r_shared::guards::set_down_hooks::performance("", title, "");
    if !perf {
        return Ok(title.to_owned());
    }
    // 461 T227 (lane-31's review f52): a title's own field is read as the policy reads it (`benefit::of`, its first field), so a
    // malformed one is refused here rather than filed to rank last as unestimated; `unknown, GUESS` is the one inside it stands
    if let Some((_, rest)) = title.split_once(OPEN) {
        let Some((inside, _)) = rest.split_once(']') else {
            return refuse(format!(
                "the title's {OPEN}...] field has no closing `]`; the form is {FORM}"
            ));
        };
        if inside.trim() == UNKNOWN {
            return Ok(title.to_owned());
        }
        return match value(inside) {
            Ok(_) => Ok(title.to_owned()),
            Err(why) => refuse(format!("the title's benefit field {why}")),
        };
    }
    let unknown = env("BENEFIT_OK")
        .map(|w| strip(&w).to_owned())
        .unwrap_or_default();
    if unknown.is_empty() {
        return refuse(format!("a performance task carries its expected benefit, which the scheduling policy ranks it by (461 T220): give BENEFIT=\"<n> min/day, <source>\" or BENEFIT=\"<n> turns/day, <source>\" (the field {FORM}), or for an unknown BENEFIT_OK=\"<reason>\", written [benefit: {UNKNOWN}] (recorded)"));
    }
    if !enough(&unknown) {
        record("blocked", &unknown, "BENEFIT_OK-no-reason");
        return refuse("BENEFIT_OK needs a REASON, not just a value - two words and eight characters: why the benefit is unknown (461 T220)".to_owned());
    }
    record("escaped", &unknown, "BENEFIT_OK");
    Ok(tagged(title, UNKNOWN))
}

/// THE REGRESSION TAG (471 T18, `l7r_gate_core::regresses`): `REGRESSES=<commit or task>` (`TASK_REGRESSES`) written on the line as
/// `[regresses: <ref>]` after its leading tags, the mark `make task-time` and `make feature-report` count a regression by; a form
/// naming no commit and no task, or one given beside a title carrying its own tag, refused with nothing written.
fn regresses(title: &str, env: Env) -> Result<String, Reply> {
    use l7r_gate_core::regresses::{parse, tagged, OPEN};
    let given = env("TASK_REGRESSES")
        .map(|w| strip(&w).to_owned())
        .unwrap_or_default();
    if given.is_empty() {
        return Ok(title.to_owned());
    }
    let refuse = |why: String| {
        Err(reply(
            String::new(),
            format!("task-add: refused, nothing written - {why}\n"),
            2,
        ))
    };
    if title.contains(OPEN) {
        return refuse(format!(
            "REGRESSES= given, and the title carries its own {OPEN}...]: give one"
        ));
    }
    match parse(&given) {
        Ok(target) => Ok(tagged(title, &target)),
        Err(why) => refuse(format!("REGRESSES={why}")),
    }
}

/// `title` with its class marks: `[bugfix]` where `fix` asks it, then `[blocking]` written first where `block` does - a mark it
/// already bears, or an empty title, left as it is.
fn tag(title: &str, fix: bool, block: bool) -> String {
    let tagged = format!("{} {title}", l7r_shared::builder_queue::policy::BUGFIX_TAG);
    let title = if fix && !title.is_empty() && !l7r_shared::builder_queue::policy::bugfix(title) {
        tagged.as_str()
    } else {
        title
    };
    let blocked = format!(
        "{} {title}",
        l7r_shared::builder_queue::policy::BLOCKING_TAG
    );
    if block && !title.is_empty() && !l7r_shared::builder_queue::policy::blocking(title) {
        blocked
    } else {
        title.to_owned()
    }
}

/// The command line's words read (split out of `cli_into` for clippy's function length): `--physical`, `--performance`, the words
/// left, `--section`'s file, and the title tagged by `--bugfix` and `--blocking`.
fn flags(words: &[String], title: &str) -> (bool, bool, Vec<String>, String, String) {
    let physical = words.iter().any(|a| a == "--physical");
    let performance = words.iter().any(|a| a == "--performance");
    // 461 T81 (FR-011): BUGFIX=1 tags the box `[bugfix]`, the process-bugfix class's one mark, which the scheduling policy reads
    let fix = words.iter().any(|a| a == "--bugfix");
    // 461 T228: BLOCKING=1 tags it `[blocking]`, written first, the class the policy ranks above every other
    let block = words.iter().any(|a| a == "--blocking");
    let mut args: Vec<String> = words
        .iter()
        .filter(|a| {
            !["--physical", "--performance", "--bugfix", "--blocking"].contains(&a.as_str())
        })
        .cloned()
        .collect();
    let mut section = String::new();
    if let Some(i) = args.iter().position(|a| a == "--section") {
        section = args.get(i + 1).cloned().unwrap_or_default();
        args.drain(i..(i + 2).min(args.len()));
    }
    (
        physical,
        performance,
        args,
        section,
        tag(strip(title), fix, block),
    )
}

/// `QUICK_OK`'s reason, "" where none is given; a value too short to be a reason refused (feature 451 T19).
fn quick_reason(env: Env) -> Result<String, Reply> {
    let quick_ok = env("QUICK_OK")
        .map(|w| strip(&w).to_owned())
        .unwrap_or_default();
    if !quick_ok.is_empty() && !enough(&quick_ok) {
        record("blocked", &quick_ok, "QUICK_OK-no-reason");
        return Err(reply(String::new(), "task-add: QUICK_OK needs a REASON, not just a value - two words and eight characters: why this line is filed although make quick's checks fail on it (feature 451 T19)\n".to_owned(), 2));
    }
    Ok(quick_ok)
}

/// The tree the filing is made in: a pool tree no task holds (464 T147), its filing committed and filed onto staging at the end, or
/// refused here where nothing would; a held tree whose hand-in keeps its filing off staging (464 T173), refused before the id is read.
fn tree_of(root: &Path, feature: &str, title: &str) -> Result<Option<released::Released>, Reply> {
    let released = released::of(root);
    if let Some(refused) = released
        .as_ref()
        .and_then(|r| released::refusal(r, root, feature))
    {
        return Err(refused);
    }
    released
        .is_none()
        .then(|| held::refusal(root, feature, title))
        .flatten()
        .map_or(Ok(released), Err)
}

/// [`cli`] with the environment's variables read through `env` (a closure in the tests), asking no kind tag: the older tests' entry
/// (477 T343), whose filings keep their exact lines.
#[cfg(test)]
pub(crate) fn cli_with(words: &[String], cwd: &Path, title: &str, env: Env) -> Reply {
    cli_into(words, cwd, title, env, &mut wrote::Wrote::default(), false)
}

/// 477 T140: a title over lines (a carried finding's list) filed as one line, so its box stays whole; a one-line title as given.
fn one_line(title: &str) -> std::borrow::Cow<'_, str> {
    if title.contains('\n') {
        title
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .into()
    } else {
        title.into()
    }
}

/// `cli_with`, what the filing wrote put into `wrote` ([`cli_wrote`]); `need_kind` where a box must carry its kind tag.
fn cli_into(
    words: &[String],
    cwd: &Path,
    title: &str,
    env: Env,
    wrote: &mut wrote::Wrote,
    need_kind: bool,
) -> Reply {
    let joined = one_line(title);
    let (physical, performance, args, section, tagged) = flags(words, &joined);
    let title = tagged.as_str();
    if args.len() != 1 || title.is_empty() {
        return reply(String::new(), USAGE.to_owned(), 2);
    }
    let root = repo_root(cwd);
    let estimated = match regresses(title, env)
        .and_then(|m| kind::written(&m, env, need_kind))
        .and_then(|m| procedure::written(&m, &root, env))
        .and_then(|(m, note)| benefit(&m, performance, env).map(|t| (t, note)))
    {
        Ok(t) => t,
        Err(refused) => return refused,
    };
    let (estimated, wrapped) = estimated;
    let title = estimated.as_str();
    // a finding of a batch already carried as a task (468 T117): that line named, nothing written
    if let Some(refused) = carried::refusal(&root, title, env) {
        return refused;
    }
    // a lint, a wording, a doc line (468 T152): fixed in the filer's own commit, nothing written
    if let Some(refused) = trivial::refusal(title, env) {
        return refused;
    }
    // 468 T153: a `why` `main` repair's builder is briefed `F=main`, which no specs directory holds - the feature to file under named
    if args[0] == l7r_shared::builder_queue::repairs::staged::MAIN_KEY {
        return reply(String::new(), format!("task-add: F=main is a lane repair's holder, no feature of its own: file a defect of the lane, its repairs or the builders' tooling under F={LANE_FEATURE} (the follow-ups of 468, the landing lane's, closed), and one in a feature's own code under that feature (`git log -1 --format=%s -- <path>` names it)\n"), 2);
    }
    let Some(d) = spec_dir(&root, &args[0]).filter(|d| d.join("tasks.md").is_file()) else {
        return reply(
            String::new(),
            format!(
                "task-add: no single specs/{}* directory with a tasks.md under {}\n",
                args[0],
                root.display()
            ),
            2,
        );
    };
    let section_path = cwd.join(&section);
    if !section.is_empty() && !section_path.is_file() {
        return reply(
            String::new(),
            format!("task-add: SECTION={section} is not a file\n"),
            2,
        );
    }
    let into = match fold::into::asked(env, &section, physical) {
        Ok(into) => into,
        Err(refused) => return refused,
    };
    let quick_ok = match quick_reason(env) {
        Ok(quick_ok) => quick_ok,
        Err(refused) => return refused,
    };
    let lines = match quick::lines(&root) {
        Ok(lines) => lines,
        Err(why) => return reply(String::new(), format!("task-add: refused, nothing written - make quick's checks cannot be listed, so what it writes cannot be checked (feature 451 T19): {why}\nRun it from the repository, whose Makefile has `quick:`.\n"), 2),
    };
    let released = match tree_of(&root, &args[0], title) {
        Ok(released) => released,
        Err(refused) => return refused,
    };
    let _held = match lock(&root, &d, env) {
        Ok(held) => held,
        Err(refused) => return refused,
    };
    // THE FINISHED TEXT ARCHIVED FIRST (484 T59), as the tick archives it: `check md-size` holds a baselined tasks.md or plan.md to
    // its row, and 405's tasks.md stood at its 142,992 bytes with 130 ticked boxes never archived (ticked before 449 T142), so a box
    // went in only where a ticked one had gone out. Kept whatever the filing's end: it is the tick's own step, on finished text. The
    // plan's sections move only where the filing writes plan.md a section: their move leaves a marker line, so a plan.md the
    // filing does not write is left as it stands (484 T56).
    let plan = into.is_none() && !stubless(&d, &section, performance);
    let section_bytes = plan.then(|| incoming(&section, &section_path, performance));
    let (first, first_err) = made_room((&root, &d), section_bytes, (title, physical), wrote);
    let after = |mut said: Reply| {
        said.stdout.insert_str(0, &first);
        said.stderr.insert_str(0, &first_err);
        // 485 T17: a conversion's bare ident put in backticks, said
        said.stderr.insert_str(0, &wrapped);
        said
    };
    let at = (root.as_path(), d.as_path(), args[0].as_str());
    let quick = (lines.as_slice(), quick_ok.as_str());
    // 477 T26: the finding as a note under an open task's box, no box of its own
    if let Some(into) = into {
        return after(fold::into::file(
            at,
            &into,
            title,
            quick,
            released.as_ref(),
            env,
        ));
    }
    after(
        match file(
            &root,
            &d,
            title,
            &section,
            &section_path,
            physical,
            performance,
        ) {
            Ok(filed) => kept(at, quick, title, released.as_ref(), env, filed, wrote),
            Err((err, why)) => raised("task-add", String::new(), &err, &why),
        },
    )
}

/// A box [`file`] wrote, taken to its end: each file it wrote put into `wrote`, `make quick`'s lines asked of it ([`checked`]), then
/// [`ended`], the fold told, a paused feature and a closed one said. `at` and `quick` as [`fold::into::file`] takes them.
fn kept(
    at: (&Path, &Path, &str),
    (lines, quick_ok): (&[String], &str),
    title: &str,
    released: Option<&released::Released>,
    env: Env,
    (out, err, filing, placed): (String, String, Filing<'_>, Placed),
    wrote: &mut wrote::Wrote,
) -> Reply {
    let (root, d, _) = at;
    wrote
        .inserted
        .push((d.join("tasks.md"), placed.tasks.text.clone()));
    if !placed.plan.text.is_empty() {
        wrote
            .inserted
            .push((d.join("plan.md"), placed.plan.text.clone()));
    }
    let marked = Unmark(&filing);
    let said = checked(root, &filing, &placed, lines, (out, err), quick_ok)
        .unwrap_or_else(|why| raised("task-add", String::new(), "", &why));
    let ended = ended(at, released, &filing.tid, || drop(marked), said, env);
    let ended = fold::told(root, d, &filing.tid, title, env, ended);
    let ended = closed(d, &filing.tid, paused(root, d, &filing.tid, ended, env));
    procedure::queued(at, &filing.tid, title, ended) // 485 T18: a conversion queued
}

/// A filing's end under the tree's lock, after any hand-in that set it aside (468 T36), its in-flight mark removed by `unmark`: a
/// released tree's filing kept is committed and filed onto staging (464 T147), and so is one in a tree held at the start that its
/// hand-in released meanwhile. `at` is the tree, the feature's directory and the feature as named; `what` names the filing.
fn ended(
    (root, d, feature): (&Path, &Path, &str),
    released: Option<&released::Released>,
    what: &str,
    unmark: impl FnOnce(),
    said: Reply,
    env: Env,
) -> Reply {
    let tree = in_flight::hold(root);
    let late = released.is_none() && released::of(root).is_some();
    unmark();
    let late = late.then(|| released::of(root)).flatten();
    let ended = match (released, late) {
        (Some(_), _) if said.code == 0 => released::file(root, d, what, said, env),
        (None, Some(r)) if said.code == 0 => match released::refusal(&r, root, feature) {
            Some(no) => {
                let mut said = said;
                let _ = write!(said.stderr, "task-add: {what} is kept in {} uncommitted, but its hand-in released the tree while it ran: {}", root.display(), no.stderr);
                said.code = 1;
                said
            }
            None => released::file(root, d, what, said, env),
        },
        _ => said,
    };
    drop(tree);
    ended
}

/// A FILING INTO A CLOSED FEATURE (470 T153): a filing kept (`said` green) into a feature whose spec's `**Status**:` closes it
/// (`l7r_shared::speckit::CLOSING`) is said unoffered, the filing kept - no walk of the scheduling policy offers such a box
/// (`l7r_shared::builder_queue::policy::closed`), and on 2026-12-05 four sat unseen (467 T60, T61; 464 T179, T180). A DECISION of T153:
/// said, not refused - a finding in a closed feature's code is still a defect of that feature - and the spec's Status is not rewritten
/// here: it is the spec's word, changed by an amendment.
fn closed(d: &Path, tid: &str, mut said: Reply) -> Reply {
    let text = std::fs::read_to_string(d.join("spec.md")).unwrap_or_default();
    if said.code != 0 || !l7r_shared::speckit::closed_text(&text) {
        return said;
    }
    let status = text
        .lines()
        .find_map(|l| l.trim().strip_prefix("**Status**:"))
        .map(str::trim)
        .unwrap_or_default();
    let status: String = status.chars().take(80).collect();
    let name = d.file_name().unwrap_or_default().to_string_lossy();
    let _ = writeln!(said.stdout, "task-add: {tid} is filed into {name}, whose spec's Status closes it ({status}): no walk of the scheduling policy offers its box, and make builder-next names it passed over only when it has no pick - reopen the feature's Status (a spec amendment) or move the box to an open feature (470 T153)");
    said
}

/// A filing kept (`said` green) while the pool is paused (468 T140, `make pool-pause`) or `make pool-hold FILINGS=on` stands (468
/// T146): the task held as it is filed, its line after `said`'s; a hold that cannot be written said too, the filing kept.
fn paused(root: &Path, d: &Path, tid: &str, mut said: Reply, env: Env) -> Reply {
    let Some(common) = common_dir(root).filter(|_| said.code == 0) else {
        return said;
    };
    let name = d.file_name().unwrap_or_default().to_string_lossy();
    let number: String = name.chars().take_while(char::is_ascii_digit).collect();
    let utc = l7r_gate_core::record::repo::utc_now();
    // 477 T344: the tasks the filing tree is held for, and those its caller names, a run list's FOLLOW=1 parents
    let parents = parents(&common, root, env);
    // 477 T360: the filed task's own kind, as its line tags it, counts its own follow-ups in a run under its kind
    // 477 T464: and its domain, a session's own tooling or bug filing joining a run list
    let tag = l7r_gate_core::change_kind::lines(root, &number)
        .get(&l7r_shared::speckit::tasks::id_key(tid))
        .and_then(|line| l7r_gate_core::change_kind::of(line))
        .and_then(Result::ok);
    match l7r_shared::pool_hold::hold_filed_as(
        &common,
        &format!("{number} {tid}"),
        &utc,
        (&parents, tag.map(|t| t.kind.word), tag.map(|t| t.domain)),
    ) {
        Ok(Some(line)) => said.stdout.push_str(&line),
        Ok(None) => {}
        Err(e) => {
            let _ = writeln!(said.stderr, "task-add: {tid} filed, but not held as it is filed - {e}; make pool-hold TASKS=\"{number} {tid}\" REASON=\"<why>\" holds it");
        }
    }
    said
}

/// How long a filing waits for another's lock, in seconds (GUESS, a knob: `L7R_TASK_ADD_LOCK_WAIT`, unmeasured): a filing holds it for
/// two runs of quick's checks - T19 measured its seven lines side by side at 0.12 s - so this outlasts a slow pair many times over and
/// still refuses a holder that hangs.
const LOCK_WAIT_S: f64 = 120.0;

/// The feature's filing lock (feature 451 T84), held from the id's read to quick's last run: an `flock` on
/// `task-add-<feature>.lock` in the git common directory, read by the layout resolver from the files (463 T065: a worktree's `.git`
/// is a FILE, so where git did not answer, the old fallback `<tree>/.git` raised and no id was reserved), `<root>/.git` only where no
/// repository stands; waited for up to [`LOCK_WAIT_S`]; refused past it with nothing written, naming the lock file.
pub(crate) fn lock(root: &Path, d: &Path, env: Env) -> Result<std::fs::File, Reply> {
    let name = d.file_name().unwrap_or_default().to_string_lossy();
    let path = common_dir(root)
        .unwrap_or(root.join(".git"))
        .join(format!("task-add-{name}.lock"));
    let wait = env("L7R_TASK_ADD_LOCK_WAIT")
        .and_then(|w| strip(&w).parse::<f64>().ok())
        .unwrap_or(LOCK_WAIT_S);
    match l7r_shared::tool::flock_within(&path, wait) {
        Ok(Some(held)) => Ok(held),
        Ok(None) => Err(reply(String::new(), format!("task-add: refused, nothing written - another make task-add of {name} still holds {} after {wait} s: two filings at once threw both away (feature 451 T84). Wait for it to end and file again; its process: fuser -v {}; the wait is L7R_TASK_ADD_LOCK_WAIT seconds.\n", path.display(), path.display()), 2)),
        Err(e) => Err(raised("task-add", String::new(), "", &format!("{}: {e}", path.display()))),
    }
}

/// One filing's own text: its id, its box's title and research line, and its section (`{T}` for the id), put into the CURRENT
/// tasks.md and plan.md by [`Filing::put_in`] and taken out of them again by [`Filing::take_out`].
struct Filing<'a> {
    /// The tree the filing writes in, whose own git directory keeps its in-flight mark (468 T36, [`in_flight`]).
    root: &'a Path,
    d: &'a Path,
    tid: String,
    title: &'a str,
    physical: bool,
    section: String,
}

/// Where a filing's text went: each file's [`Insert`], and whether the filing made plan.md.
struct Placed {
    tasks: Insert,
    plan: Insert,
    plan_made: bool,
}

/// A file's bytes as text, as they are now: no line ending rewritten, for only the filing's own text is taken out of them.
fn current(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    String::from_utf8(bytes).map_err(|e| format!("UnicodeDecodeError: {}: {e}", path.display()))
}

impl Filing<'_> {
    /// The box into tasks.md, before the GM's, and the section into plan.md, before the close, by the rules of [`add_box`] and
    /// [`add_section`] over the files as they are now.
    /// Under the tree's filing lock, its in-flight mark written first (468 T36), so a hand-in never stages the text half written.
    fn put_in(&self) -> Result<Placed, String> {
        let _tree = in_flight::hold(self.root)?;
        let (tasks_path, plan_path) = (self.d.join("tasks.md"), self.d.join("plan.md"));
        let tasks = read_strict(&tasks_path)?;
        let boxed = add_box(&tasks, &self.tid, self.title, self.physical);
        let core = |t: &str| t.trim_start_matches('\n').to_owned();
        let plan_now = std::fs::read_to_string(&plan_path).unwrap_or_default();
        let marked = add_section(&plan_now, &self.tid, &self.section);
        in_flight::mark(
            self.root,
            self.d,
            &self.tid,
            &core(&boxed.text),
            &core(&marked.text),
            "",
        )?;
        write_file(&tasks_path, boxed.applied(&tasks).as_bytes())?;
        // no section to write (484 T56, [`file`]): plan.md untouched, its insert empty, which [`Filing::take_out`] passes over
        if self.section.is_empty() {
            return Ok(Placed {
                tasks: boxed,
                plan: Insert {
                    at: 0,
                    text: String::new(),
                },
                plan_made: false,
            });
        }
        let plan_made = !plan_path.is_file();
        let plan = if plan_made {
            String::new()
        } else {
            read_strict(&plan_path)?
        };
        let section = add_section(&plan, &self.tid, &self.section);
        write_file(&plan_path, section.applied(&plan).as_bytes())?;
        Ok(Placed {
            tasks: boxed,
            plan: section,
            plan_made,
        })
    }

    /// The box and the section taken out of the files as they are now, whatever else was written meanwhile, and a plan.md the filing
    /// made removed when nothing else is in it; each file tried, then an error naming each that could not be.
    fn take_out(&self, placed: &Placed) -> Result<(), String> {
        let _tree = in_flight::hold(self.root)?;
        let failed: Vec<String> = [
            ("tasks.md", &placed.tasks, "box"),
            ("plan.md", &placed.plan, "section"),
        ]
        .into_iter()
        .filter(|(_, put, _)| !put.text.is_empty())
        .filter_map(|(name, put, what)| self.take_one(name, put, what, placed.plan_made).err())
        .collect();
        if failed.is_empty() {
            Ok(())
        } else {
            Err(failed.join("\n"))
        }
    }

    /// One file's text taken out, as [`Filing::take_out`] says.
    fn take_one(
        &self,
        name: &str,
        put: &Insert,
        what: &str,
        plan_made: bool,
    ) -> Result<(), String> {
        let path = self.d.join(name);
        let Some(left) = put.withdrawn(&current(&path)?) else {
            return Err(format!("task-add: {}'s {what} is no longer in {} as it was written, so it cannot be taken out: something else edited it while make quick's checks ran; take it out by hand", self.tid, path.display()));
        };
        if name == "plan.md" && plan_made && left.is_empty() {
            std::fs::remove_file(&path).map_err(|e| format!("{}: {e}", path.display()))
        } else {
            write_file(&path, left.as_bytes())
        }
    }
}

/// Quick's checks over what [`file`] wrote (D16): kept when green or red as before the line; else withdrawn - its own box and section
/// taken out ([`Filing::take_out`]) - and refused, unless `QUICK_OK` gives a reason. On a red it is taken out for the run without it
/// and, kept, put in again.
fn checked(
    root: &Path,
    filing: &Filing<'_>,
    placed: &Placed,
    lines: &[String],
    (mut out, mut err): (String, String),
    quick_ok: &str,
) -> Result<Reply, String> {
    let tid = &filing.tid;
    let with = quick::run(root, lines);
    if with.is_empty() {
        let _ = writeln!(
            out,
            "task-add: make quick's checks over it: clean ({} run)",
            lines.len()
        );
        return Ok(reply(out, err, 0));
    }
    filing.take_out(placed)?;
    let without = quick::run(root, lines);
    let added = quick::introduced(&with, &without);
    let name = filing.d.file_name().unwrap_or_default().to_string_lossy();
    let listed: String = added.iter().map(quick::Failure::shown).collect();
    if added.is_empty() || !quick_ok.is_empty() {
        filing.put_in()?;
    }
    if added.is_empty() {
        let already: String = with.iter().map(quick::Failure::shown).collect();
        let _ = write!(err, "task-add: make quick is already red, and not by {tid} - the same failures without it, so it is kept:\n{already}task-add: {tid} FILED and kept - the failures above are make quick's own, not this filing's (468 T36: a tail of this output read them as a refusal)\n");
        return Ok(reply(out, err, 0));
    }
    if !quick_ok.is_empty() {
        record("escaped", &format!("{name} {tid}: {quick_ok}"), "quick-ok");
        let _ = write!(err, "task-add: QUICK_OK taken (recorded) - {tid} kept although make quick's checks fail on it:\n{listed}");
        return Ok(reply(out, err, 0));
    }
    record(
        "blocked",
        &format!("{name} {tid}: {}", listed.trim()),
        "quick-red",
    );
    release(filing.d, tid);
    let number = name.split('-').next().unwrap_or_default();
    Ok(reply(String::new(), format!("{err}task-add: refused - {tid} withdrawn, its box and section taken out of tasks.md and plan.md: make quick's checks fail on what it wrote and not without it (feature 451 FR-011):\n{listed}Fix the title or the section and file it again: make task-add F={number} TITLE=\"...\" - or file it anyway: make task-add F={number} TITLE=\"...\" QUICK_OK=\"<reason>\" (recorded)\n"), 2))
}

/// A filing's in-flight mark, removed when its run ends however it ends (468 T36).
struct Unmark<'a, 'b>(&'a Filing<'b>);

impl Drop for Unmark<'_, '_> {
    fn drop(&mut self) {
        in_flight::unmark(self.0.root, self.0.d, &self.0.tid);
    }
}

/// The bytes a filing's section adds to plan.md: the SECTION= file's or the template's, PERF=1's checklist, its blank line before.
fn incoming(section: &str, section_path: &Path, performance: bool) -> usize {
    let base = if section.is_empty() {
        TEMPLATE.len()
    } else {
        std::fs::metadata(section_path)
            .map_or(0, |m| usize::try_from(m.len()).unwrap_or(usize::MAX))
    };
    base + if performance { PERFORMANCE.len() } else { 0 } + 2
}

/// What a filing rolls over before it writes (477 T328, T330): the file's series, the text it adds, the task that rolls it, and what
/// moves.
struct Roll {
    series: &'static l7r_shared::speckit::archive::series::Series,
    adds: &'static str,
    cite: &'static str,
    moves: &'static str,
}

/// The plan's roll-over before its section (477 T328).
const PLAN_ROLL: Roll = Roll {
    series: &l7r_shared::speckit::archive::plan_parts::SERIES,
    adds: "section",
    cite: "make plan-split, 477 T328",
    moves: "sections",
};

/// The open tasks' roll-over before the box (477 T330).
const TASKS_ROLL: Roll = Roll {
    series: &l7r_shared::speckit::archive::tasks_parts::SERIES,
    adds: "box",
    cite: "477 T330",
    moves: "tasks",
};

/// The filing's room made before it writes, at `root` in feature directory `d`: the tick's archive step first (484 T59); then 477
/// T328's roll-over, a plan.md the filing's section of `section` bytes (none where it writes no section) would carry past the md-size
/// bar rolled over, so the section goes into plan.md within it; and 477 T330's, a tasks.md the box of `boxed` (its title and whether
/// it is physical) would carry past the bar, so the box goes into tasks.md within it. A plan.md or tasks.md that cannot be read is
/// `put_in`'s to raise, as before. What the steps moved is put in `wrote` (484 T62), beside the filing's own text, so a caller
/// committing only what it wrote takes it too; what they said is given back, its stdout and stderr.
fn made_room(
    (root, d): (&Path, &Path),
    section: Option<usize>,
    (title, physical): (&str, bool),
    wrote: &mut wrote::Wrote,
) -> (String, String) {
    let (mut out, mut err) = (String::new(), String::new());
    let was = wrote::records(d);
    crate::tick::archived(d, "task-add", section.is_some(), &mut out, &mut err);
    let plan = section.filter(|_| std::fs::read_to_string(d.join("plan.md")).is_ok());
    if let Some(adding) = plan {
        rolled(root, d, adding, &PLAN_ROLL, &mut out, &mut err);
    }
    if let Ok(tasks) = std::fs::read_to_string(d.join("tasks.md")) {
        let adding = add_box(&tasks, "T0000", title, physical).text.len();
        rolled(root, d, adding, &TASKS_ROLL, &mut out, &mut err);
    }
    wrote.moved = wrote::moved(was, wrote::records(d));
    (out, err)
}

/// THE ROLL-OVER BEFORE THE SECTION (477 T328) AND THE BOX (477 T330): feature directory `d`'s plan.md or tasks.md rolled over into
/// its parts (`l7r_shared`'s `archive::plan_parts`, 477 T238; `archive::tasks_parts`) where `adding` bytes would carry it past the
/// md-size bar, its oldest open sections or tasks moved whole, said in `out`; a roll-over that fails said in `err`, the filing going
/// on (quick then judges the file). WHY: the roll-over was `make plan-split` by hand, and 477's plan.md reached 48,580 bytes against
/// its 25,108-byte row on 2026-12-09, every lane batch red on it (ask:lane-370-stuck-on-rows-naming-no-change); a tasks.md had none.
fn rolled(root: &Path, d: &Path, adding: usize, roll: &Roll, out: &mut String, err: &mut String) {
    let rel = d.strip_prefix(root).unwrap_or(d).display().to_string();
    let file = roll.series.file;
    match roll.series.write_room(d, adding) {
        Ok(parts) if parts.is_empty() => {}
        Ok(parts) => {
            let parts: Vec<String> = parts.iter().map(|p| format!("{rel}/{p}")).collect();
            let _ = writeln!(out, "task-add: {rel}/{file} would run past the {}-byte md-size bar with this filing's {}, so it rolled over first ({}): its oldest open {} moved whole into {}", l7r_shared::speckit::archive::MD_BOUND, roll.adds, roll.cite, roll.moves, parts.join(", "));
        }
        Err(why) => {
            let _ = writeln!(
                err,
                "task-add: {rel}/{file} could not roll over before the {} went in ({}): {why}",
                roll.adds,
                roll.cite.trim_start_matches("make plan-split, ")
            );
        }
    }
}

/// A filing of feature directory `d` that writes plan.md nothing (484 T56): no SECTION= file, no PERF=1, past review-tier `builder`.
fn stubless(d: &Path, section: &str, performance: bool) -> bool {
    section.is_empty() && !performance && !l7r_shared::tiers::review_tier_at(d).at_builder()
}

/// The box and the section written: what was printed, the filing and where its text went, or what raised after what was printed.
fn file<'a>(
    root: &'a Path,
    d: &'a Path,
    title: &'a str,
    section: &str,
    section_path: &Path,
    physical: bool,
    performance: bool,
) -> Result<(String, String, Filing<'a>, Placed), (String, String)> {
    let mut err = String::new();
    // NO STUB PAST REVIEW-TIER `builder` (484 T56): there a builder writes no plan section (461 T171, T173), so the template's
    // 2,450 bytes were never filled - and `check md-size` (484 T08) holds a plan.md over the bar to its baseline row, which every
    // stub's growth broke, refusing each filing. A SECTION= file, or PERF=1's checklist, is still written.
    let tier = l7r_shared::tiers::review_tier_at(d);
    let stubless = stubless(d, section, performance);
    let base = if stubless {
        String::new()
    } else if section.is_empty() {
        TEMPLATE.to_owned()
    } else {
        read_strict(section_path).map_err(|why| (String::new(), why))?
    };
    let text = format!("{base}{}", if performance { PERFORMANCE } else { "" });
    if !section.is_empty() && lacks_red_exit(&text) {
        err = format!("task-add: SECTION={section}'s checklist item 6 has no red exit through `make arbiter-ask` - the plan review will ask for: {RED_EXIT}\n");
    }
    let fail = |why: String| (err.clone(), why);
    let filing = Filing {
        root,
        d,
        tid: next_id(d).map_err(fail)?,
        title,
        physical,
        section: text,
    };
    reserve(d, &filing.tid).map_err(fail)?;
    let placed = filing.put_in().map_err(fail)?;
    let rel = d.strip_prefix(root).map_err(|_| {
        fail(format!(
            "ValueError: {:?} is not in the subpath of {:?}",
            d.join("tasks.md").display().to_string(),
            root.display().to_string()
        ))
    })?;
    if stubless {
        let out = format!(
            "task-add: {} filed in {} - no plan section: review-tier {}, where a builder writes none (484 T56)\n",
            filing.tid,
            rel.join("tasks.md").display(),
            tier.word()
        );
        return Ok((out, err, filing, placed));
    }
    let out = format!(
        "task-add: {} filed in {}, its section in {}{}\n",
        filing.tid,
        rel.join("tasks.md").display(),
        rel.join("plan.md").display(),
        if section.is_empty() {
            " (the template: fill each <...>)"
        } else {
            ""
        }
    );
    Ok((out, err, filing, placed))
}

pub mod carried;
mod fold;
mod held;
mod id;
pub mod in_flight;
mod kind;
mod parents;
mod procedure;
mod quick;
mod released;
pub mod trivial;
pub mod wrote;

#[cfg(test)]
mod tests;
