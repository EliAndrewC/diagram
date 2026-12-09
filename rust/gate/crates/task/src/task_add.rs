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
//! `TASK_TITLE`. NO LANDS-OPEN MARK OR LINE (feature 405 T32, D4; the GM 2026-10-20): a task nobody has started holds no landing, so a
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
use l7r_shared::py_text::{strip, SPACE_CLASS};
use l7r_shared::speckit::archive;
use serde_json::Value;

use crate::tick::text::re;
use crate::tick::{repo_root, spec_dir, Env};
use crate::{raised, read_strict, reply, write_file, Reply};

const PHYSICAL: &str = "      - [ ] research pass  - [ ] source-reader confirmed  - [ ] quote-check confirmed  - [ ] source-applicability confirmed  - [ ] recorded and cited\n";

// Python's `\s` (its whitespace) and `\d` read as ASCII digits, which every task id is
static ID: LazyLock<Regex> = LazyLock::new(|| {
    re(&format!(
        r"(?m)^(?:[{SPACE_CLASS}]*- \[[ xX]\]|##) T([0-9]+)[a-z]?\b"
    ))
});
static GM_BOX: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^- \[[ x]\] GM review\b"));
static CLOSE: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^## T[0-9]+ - the close\b"));

/// One more than the highest id of the feature's own tasks - its boxes and its plan's `## T<n>` sections - zero-padded as its ids are.
/// Never an id a title or a section merely QUOTES (feature 405 T31, D3): 405's moved titles name "(385 T147)", and reading every
/// `T<n>` gave its new tasks T148 on.
///
/// ONE WRITER ACROSS TREES (feature 451 T255; the parallel trials of 2026-11-25: builders in two worktrees each filed T247, then
/// T248, renumbered by hand): the id is also past every id of the same four files on `main` and `origin/main` as last fetched
/// (`git show <ref>:./<file>`, no fetch under the lock), and past every id [`RESERVED`] records for the feature - the file every
/// worktree of the clone shares, written under the filing lock ([`lock`], already in the git common directory) before the box goes
/// in ([`reserve`]). A filing withdrawn gives its id back ([`release`]), so the next filing takes it, as before.
fn next_id(d: &Path) -> Result<String, String> {
    let mut text = String::new();
    for name in FILES {
        if d.join(name).is_file() {
            text += &read_strict(&d.join(name))?;
        }
        for r in ["main", "origin/main"] {
            let (code, out) = crate::git(d, &["show", &format!("{r}:./{name}")]);
            if code == Some(0) {
                text += &String::from_utf8_lossy(&out);
            }
        }
    }
    // a split archive's ids from its index alone, never its parts (451 T537): here and on the two refs
    let index = |r: Option<&str>| {
        let at = |rel: &str| match r {
            None => std::fs::read_to_string(d.join(rel)).ok(),
            Some(r) => {
                let (code, out) = crate::git(d, &["show", &format!("{r}:./{rel}")]);
                (code == Some(0)).then(|| String::from_utf8_lossy(&out).into_owned())
            }
        };
        archive::RECORDS
            .iter()
            .flat_map(|record| archive::ids(&at, record))
            .fold(String::new(), |mut out, id| {
                _ = writeln!(out, "- [x] {id}");
                out
            })
    };
    for r in [None, Some("main"), Some("origin/main")] {
        text += &index(r);
    }
    let digits: Vec<String> = ID
        .captures_iter(&text)
        .map_while(Result::ok)
        .map(|c| c[1].to_owned())
        .collect();
    let top = digits
        .iter()
        .filter_map(|n| n.parse::<u128>().ok())
        .chain(reserved(d).into_iter().map(|(n, _)| n))
        .max()
        .unwrap_or(0);
    // the feature's own width (474 T23): its widest zero-padded id, two digits where it has none
    let width = digits
        .iter()
        .filter(|n| n.len() > 1 && n.starts_with('0'))
        .map(String::len)
        .max()
        .unwrap_or(2);
    Ok(format!("T{:0width$}", top + 1))
}

/// The files whose ids are taken: the feature's tasks, its ticked ones (feature 449 T142) and its plan's sections.
const FILES: [&str; 4] = [
    "tasks.md",
    l7r_shared::speckit::tasks::DONE,
    "plan.md",
    "plan-done.md",
];

/// The reservation file in the git common directory: one line an id handed out, `<feature> T<n>`, never rewritten but by
/// [`release`] under the lock. A tree git does not know has no other worktree to clash with, and keeps none.
const RESERVED: &str = "task-ids.txt";

/// The reservation file of the repository holding `d`, none outside git: its common directory read by the layout resolver from the
/// files (463 T065), the one store every tree of the clone - or of the develop branch layout's main checkout - shares, a tree git
/// cannot answer for among them.
fn reserved_path(d: &Path) -> Option<std::path::PathBuf> {
    common_dir(d).map(|c| c.join(RESERVED))
}

/// The ids [`RESERVED`] holds for `d`'s feature, as numbers with their lines; none where it cannot be read.
fn reserved(d: &Path) -> Vec<(u128, String)> {
    let name = d.file_name().unwrap_or_default().to_string_lossy();
    reserved_path(d)
        .and_then(|p| std::fs::read_to_string(p).ok())
        .unwrap_or_default()
        .lines()
        .filter_map(|l| {
            let (f, t) = l.split_once(' ')?;
            let n = t.strip_prefix('T')?.parse().ok()?;
            (f == name).then(|| (n, l.to_owned()))
        })
        .collect()
}

/// `tid` recorded as handed out for `d`'s feature, under the filing lock.
fn reserve(d: &Path, tid: &str) -> Result<(), String> {
    use std::io::Write as _;
    let Some(path) = reserved_path(d) else {
        return Ok(());
    };
    let name = d.file_name().unwrap_or_default().to_string_lossy();
    std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(&path)
        .and_then(|mut f| writeln!(f, "{name} {tid}"))
        .map_err(|e| format!("{}: {e}", path.display()))
}

/// `tid` given back: a withdrawn filing's id is the next filing's again. A file that cannot be rewritten leaves a gap, never a clash.
fn release(d: &Path, tid: &str) {
    let Some(path) = reserved_path(d) else {
        return;
    };
    let name = d.file_name().unwrap_or_default().to_string_lossy();
    let line = format!("{name} {tid}");
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let kept: String = text
        .lines()
        .filter(|l| *l != line)
        .flat_map(|l| [l, "\n"])
        .collect();
    let _ = std::fs::write(&path, kept);
}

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
    cli_with(words, cwd, title, &process_env)
}

/// [`cli`], and the text a filing it KEPT wrote: each file and the exact text put into it (its box, its section), none where it kept
/// nothing - what a caller committing only its own lines takes out of the file to find them (477 T132: the tier review's carry).
#[must_use]
pub fn cli_wrote(
    words: &[String],
    cwd: &Path,
    title: &str,
) -> (Reply, Vec<(std::path::PathBuf, String)>) {
    cli_wrote_with(words, cwd, title, &process_env)
}

/// [`cli_wrote`] with the environment's variables read through `env`.
pub(crate) fn cli_wrote_with(
    words: &[String],
    cwd: &Path,
    title: &str,
    env: Env,
) -> (Reply, Vec<(std::path::PathBuf, String)>) {
    let mut wrote = Vec::new();
    let said = cli_into(words, cwd, title, env, &mut wrote);
    if said.code != 0 {
        wrote.clear();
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

/// The command line's words read (split out of [`cli_with`] for clippy's function length): `--physical`, `--performance`, the words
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

/// [`cli`] with the environment's variables read through `env` (a closure in the tests).
pub(crate) fn cli_with(words: &[String], cwd: &Path, title: &str, env: Env) -> Reply {
    cli_into(words, cwd, title, env, &mut Vec::new())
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

/// [`cli_with`], each file a filing wrote and its text put into `wrote` ([`cli_wrote`]).
fn cli_into(
    words: &[String],
    cwd: &Path,
    title: &str,
    env: Env,
    wrote: &mut Vec<(std::path::PathBuf, String)>,
) -> Reply {
    let joined = one_line(title);
    let (physical, performance, args, section, tagged) = flags(words, &joined);
    let title = tagged.as_str();
    if args.len() != 1 || title.is_empty() {
        return reply(
            String::new(),
            "usage: make task-add F=<feature> TITLE=\"<what the task does>\" [SECTION=<file with {T}>] [RESEARCH=physical] [PERF=1] [BUGFIX=1] [BLOCKING=1] [REGRESSES=<commit or task>] [FILES=\"<paths>\"] [FOLD_INTO=T<n>]\n"
                .to_owned(),
            2,
        );
    }
    let estimated = match regresses(title, env).and_then(|m| benefit(&m, performance, env)) {
        Ok(t) => t,
        Err(refused) => return refused,
    };
    let title = estimated.as_str();
    let root = repo_root(cwd);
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
    // 477 T26: the finding as a note under an open task's box, no box of its own
    if let Some(into) = into {
        let at = (root.as_path(), d.as_path(), args[0].as_str());
        let quick = (lines.as_slice(), quick_ok.as_str());
        return fold::into::file(at, &into, title, quick, released.as_ref(), env);
    }
    match file(
        &root,
        &d,
        title,
        &section,
        &section_path,
        physical,
        performance,
    ) {
        Ok((out, err, filing, placed)) => {
            wrote.push((d.join("tasks.md"), placed.tasks.text.clone()));
            if !placed.plan.text.is_empty() {
                wrote.push((d.join("plan.md"), placed.plan.text.clone()));
            }
            let marked = Unmark(&filing);
            let said = checked(&root, &filing, &placed, &lines, (out, err), &quick_ok)
                .unwrap_or_else(|why| raised("task-add", String::new(), "", &why));
            let at = (root.as_path(), d.as_path(), args[0].as_str());
            let ended = ended(
                at,
                released.as_ref(),
                &filing.tid,
                || drop(marked),
                said,
                env,
            );
            let ended = fold::told(&root, &d, &filing.tid, title, env, ended);
            closed(&d, &filing.tid, paused(&root, &d, &filing.tid, ended))
        }
        Err((err, why)) => raised("task-add", String::new(), &err, &why),
    }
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
fn paused(root: &Path, d: &Path, tid: &str, mut said: Reply) -> Reply {
    let Some(common) = common_dir(root).filter(|_| said.code == 0) else {
        return said;
    };
    let name = d.file_name().unwrap_or_default().to_string_lossy();
    let number: String = name.chars().take_while(char::is_ascii_digit).collect();
    let utc = l7r_gate_core::record::repo::utc_now();
    match l7r_shared::pool_hold::hold_filed(&common, &format!("{number} {tid}"), &utc) {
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
    let stubless = section.is_empty() && !performance && !tier.at_builder();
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
pub mod in_flight;
mod quick;
mod released;
pub mod trivial;

#[cfg(test)]
mod tests;
