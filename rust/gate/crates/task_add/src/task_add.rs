// `make task-add`: a task filed under the next free id. It is a tool because a task written by hand costs a session a thousand tokens or
// more and lets two filings pick one id.
//
// A TASK IS A FILE OF ITS OWN ([`own_file`]), whoever files it. `FORM=line` files it as a box of tasks.md and a section of plan.md
// instead, which the rest of this comment tells of. A `FOLD_INTO=` note is no task: it goes where its task stands ([`fold::into`]).
//
// THE BOX goes before the GM-review box, else at the end of tasks.md, with its research line. THE SECTION is the SECTION= file, whose
// `{T}` stands for the id; it goes into plan.md before the feature's `## T<n> - the close` heading, else at the end. With no file
// given, the plan gate's template goes there. Past review-tier `builder` no section is written, unless there is a SECTION= file or
// PERF=1 or the filing checklist gives it text ([`stubless`]).
//
// IT ARCHIVES NOTHING AND ROLLS NO FILE OVER. That is left to the writer onto `staging` ([`cli_into`] says why).
//
// `make quick` IS RUN OVER WHAT IT WROTE ([`quick`], [`checked`]), so a line that would fail the landing's checks is refused here. On
// a red the checks run again with the box and section taken out: a failure only the filing brings refuses it, and a failure that was
// there without it is said and the filing kept. `QUICK_OK="<reason>"` files it anyway, recorded in the guard log.
//
// ONE FILING AT A TIME, AND ONLY ITS OWN TEXT TAKEN OUT. The run holds the feature's filing lock ([`lock`]) from reading the id to its
// end, since an unlocked read and write lets one filing overwrite another's. And a withdrawal takes the exact box and section out of
// the files as they are then ([`Insert::withdrawn`]), never writing back a copy saved before the checks: that would lose every other
// edit made while they ran. The checks run in the tree itself and not in a copy, because their lines read whatever they like of it.

use std::fmt::Write as _;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_gate_plan::plan::template::{section_for, RED_EXIT};
// `LANE_FEATURE`, below, is the feature named to someone who files under `F=main`, a lane repair's holder; the round arbiter uses the
// same constant
use l7r_base::escape::enough;
use l7r_check_rounds::checks::arbiter::LANE_FEATURE;
use l7r_os::log::Entry;
use l7r_records::features::lookup;
use l7r_text::layout::common_dir;
use l7r_text::py_text::strip;
use serde_json::Value;

use crate::insert::{add_box, Insert, GM_BOX};
use crate::re;
use crate::tick::{repo_root, spec_dir, Env};
use crate::{raised, read_strict, reply, write_file, Reply};
use asks::Asks;
use checked::{checked, Put};
#[cfg(test)]
use id::RESERVED;
use id::{next_id, release, reserve};
use parents::parents;
pub use parents::{cli_wrote_by, PARENTS};

// The usage line, said where `F=` is not one word or the title is empty.
const USAGE: &str = "usage: make task-add F=<feature> TITLE=\"<what the task does>\" [SECTION=<file with {T}>] RESEARCH=sources|physical|rendering [PERF=1] [BUGFIX=1] [BLOCKING=1] [DETECTION=1] [REGRESSES=<commit or task>] [KIND=<kind>/<domain>] [FIGURES= POPULATION= BEFORE=, asked of a measurement or docs task] [LANDS_CODE=<what needs a compiler, or none> DOCS_MINUTES=<n>, asked of any other] [FILES=\"<paths>\"] [TYPE=<type>] [SPEEDUP=no:<why>, asked where its words speak of time or memory] [WAITS=\"S118 F123.T118\"] [FOLD_INTO=T<n>, or S<n> with no F=]\n  the task is a file of its own (498 T33), its SECTION= a text or a draft with a header; a standalone task: FORM=file and no F=; a line of the feature's tasks.md: FORM=line\n";

static CLOSE: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^## T[0-9]+ - the close\b"));

fn add_section(plan: &str, tid: &str, section: &str) -> Insert {
    let body = format!("{}\n\n", section.replace("{T}", tid).trim_end_matches('\n'));
    match CLOSE.find(plan).ok().flatten() {
        Some(close) => Insert {
            at: close.start(),
            text: body,
        },
        // ONE blank line before it, as the by-section merge (`rust/gate/crates/land_carry/src/carry/sections.rs`) writes it: with
        // any other spacing, a section that merge rebuilt and the filer's own copy conflict in the next merge
        None => Insert {
            at: plan.len(),
            text: format!("{}{body}", blank_before(plan)),
        },
    }
}

// What leaves one blank line between `plan`'s end and a section after it.
fn blank_before(plan: &str) -> &'static str {
    if plan.is_empty() || plan.ends_with("\n\n") {
        ""
    } else if plan.ends_with('\n') {
        "\n"
    } else {
        "\n\n"
    }
}

// Whether a section's approach block routes a red result (its item 6) through neither `make arbiter-ask` nor `make budget-change`. It
// asks the plan lint's own rule, so that no section is warned of here which `make decide` and `make plan-delta` would pass.
// PROCESS: `PLAN_LINTED_BEFORE_REVIEW.red_exit_routed`
fn lacks_red_exit(section: &str) -> bool {
    l7r_gate_plan::plan::red_exit_unrouted(&section.replace("{T}", "T0"))
}

// `l7r-gate task-add ...` from `cwd`, the title handed in as the environment's `TASK_TITLE`.
#[must_use]
pub fn cli(words: &[String], cwd: &Path, title: &str) -> Reply {
    cli_kind_with(words, cwd, title, &process_env)
}

// [`cli`] with the environment read through `env`. It asks every box for its kind tag ([`kind`]); [`cli_wrote`], the tier review's
// carry, asks none.
pub(crate) fn cli_kind_with(words: &[String], cwd: &Path, title: &str, env: Env) -> Reply {
    cli_into(words, cwd, title, env, &mut wrote::Wrote::default(), true)
}

// [`cli`], and the exact text the filing put into each file ([`wrote::Wrote`]), so that a caller can commit the filing's own lines and
// no other change of those files. A refused filing's text may stand in it, so the caller reads the reply's code first.
#[must_use]
pub fn cli_kind_wrote(words: &[String], cwd: &Path, title: &str) -> (Reply, wrote::Wrote) {
    let mut wrote = wrote::Wrote::default();
    let said = cli_into(words, cwd, title, &process_env, &mut wrote, true);
    (said, wrote)
}

// [`cli_kind_wrote`] for the tier review's carry, which is asked for no kind tag; a filing that is not kept gives no text.
#[must_use]
pub fn cli_wrote(words: &[String], cwd: &Path, title: &str) -> (Reply, wrote::Wrote) {
    cli_wrote_with(words, cwd, title, &process_env)
}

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

fn process_env(k: &str) -> Option<String> {
    std::env::var(k).ok()
}

// One guard-log entry (`make guard-log GUARD=task-add`) of a refusal or an escape taken. A log that cannot be written stops no filing.
fn record(event: &str, detail: &str, rule: &str) {
    let detail: String = detail.chars().take(400).collect();
    let _ = l7r_os::log::write(&Entry {
        guard: "task-add",
        event,
        detail: &detail,
        rule,
        context: None,
        input: &Value::Null,
        session_name: "",
    });
}

// `title` with its expected benefit, by which the scheduling policy ranks performance work: without one the task would rank last as
// unestimated, and nobody would know why. Performance work is `PERF=1` or a title the queue reads as such. Such a filing has its benefit
// in the title already, or gives `BENEFIT=` (`TASK_BENEFIT`), written after the title's leading tags, or, where the benefit is unknown,
// `BENEFIT_OK="<reason>"`, recorded and written `[benefit: unknown, GUESS]`. With none of the three it is refused and nothing is
// written. A `BENEFIT=` on any other task is written too.
// PROCESS: BUILDER_SCHEDULING_POLICY.perf_by_benefit
fn benefit(title: &str, performance: bool, env: Env) -> Result<String, Reply> {
    use l7r_queue::builder_queue::policy::benefit::{tagged, value, FORM, OPEN, UNKNOWN};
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
    let perf = performance || l7r_queue::builder_queue::perf::performance("", title, "");
    if !perf {
        return Ok(title.to_owned());
    }
    // a title's own field is read as the policy reads it, so that a malformed one is refused here and not filed to rank last;
    // `unknown, GUESS` is the one value that is no number and stands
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

// `title` with the mark `make task-time` and `make feature-report` count a regression by: `REGRESSES=<commit or task>`
// (`TASK_REGRESSES`), written `[regresses: <ref>]` after its leading tags. A value naming neither, or one given beside a title that
// carries its own tag, is refused and nothing is written.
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

// `title` with the class marks the scheduling policy ranks by, `[blocking]` before `[bugfix]`; a mark it already bears is not doubled.
fn tag(title: &str, fix: bool, block: bool) -> String {
    let tagged = format!("{} {title}", l7r_queue::builder_queue::policy::BUGFIX_TAG);
    let title = if fix && !title.is_empty() && !l7r_queue::builder_queue::policy::bugfix(title) {
        tagged.as_str()
    } else {
        title
    };
    let blocked = format!("{} {title}", l7r_queue::builder_queue::policy::BLOCKING_TAG);
    if block && !title.is_empty() && !l7r_queue::builder_queue::policy::blocking(title) {
        blocked
    } else {
        title.to_owned()
    }
}

// `title` with the `[detection]` mark first, for a gap in the tools that was found by hand.
fn detected(title: &str, detect: bool) -> String {
    use l7r_queue::builder_queue::policy::{detection, DETECTION_TAG};
    if detect && !title.is_empty() && !detection(title) {
        format!("{DETECTION_TAG} {title}")
    } else {
        title.to_owned()
    }
}

// What the command line's words say: `--physical`, `--performance`, the words left, the `--section` file, and the title with the marks
// that `--bugfix`, `--blocking` and `--detection` ask for.
fn flags(words: &[String], title: &str) -> (bool, bool, Vec<String>, String, String) {
    let physical = words.iter().any(|a| a == "--physical");
    let performance = words.iter().any(|a| a == "--performance");
    let fix = words.iter().any(|a| a == "--bugfix");
    let block = words.iter().any(|a| a == "--blocking");
    let detect = words.iter().any(|a| a == "--detection");
    let mut args: Vec<String> = words
        .iter()
        .filter(|a| {
            ![
                "--physical",
                "--performance",
                "--bugfix",
                "--blocking",
                "--detection",
            ]
            .contains(&a.as_str())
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
        detected(&tag(strip(title), fix, block), detect),
    )
}

// `QUICK_OK`'s reason, "" where none is given; a value too short to be a reason is refused.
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

// The state of the tree the filing is made in: [`released::Released`] where no hand-in will carry the filing, so that it is committed
// and filed onto `staging` at its end. Refused where the filing would reach no other tree, before an id is read.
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

// [`cli`] with the environment read through `env` and no kind tag asked, for the tests that check a filed line word for word: a line is
// filed where `words` name no form.
#[cfg(test)]
pub(crate) fn cli_with(words: &[String], cwd: &Path, title: &str, env: Env) -> Reply {
    let mut words = words.to_vec();
    if !words.iter().any(|w| w == "--form") {
        words.extend(["--form", "line"].map(str::to_owned));
    }
    cli_into(&words, cwd, title, env, &mut wrote::Wrote::default(), false)
}

// A title over several lines, as a carried finding's list is, put on one: a box is one line, and the rest would fall out of it.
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

// `title` with every mark a filing writes on its line, and the note said where a conversion's bare ident was put in backticks. A mark
// refused is left out, and the next ones are asked of the line without it.
fn marked(title: &str, root: &Path, performance: bool, asks: &mut Asks) -> (String, String) {
    let (env, need_kind) = asks.who();
    let m = asks.or(regresses(title, env), &[], || title.to_owned());
    // a title that carries a kind tag, malformed, is mended there
    let own = m.contains(l7r_gate_core::change_kind::OPEN);
    let fields: &[&str] = if own { &[] } else { &["KIND"] };
    let kinded = kind::written(&m, env, need_kind);
    let known = kinded.is_ok();
    let m = asks.or(kinded, fields, || kind::stand_in(&m));
    let unnoted = |m: &str| (m.to_owned(), String::new());
    let (m, note) = asks.or(procedure::written(&m, root, env), &[], || {
        unnoted(&procedure::stand_in(&m, env))
    });
    // before the rank, which is asked by the kind, and after the procedure, by which a conversion is known
    let coded = compiler::asked(&m, root, env, (need_kind, known));
    let (m, also) = asks.or(coded, &["LANDS_CODE", "DOCS_MINUTES"], || unnoted(&m));
    // before the benefit, since a speed filing is tagged [perf] here and is then asked for its benefit
    let ranked = rank::asked(&m, performance, env, need_kind);
    let m = asks.or(ranked, &["BLOCKING"], || rank::stand_in(&m));
    // after the rank, whose [perf] tag makes a wait until a time no form
    let m = asks.or(waits::read(m.clone(), performance), &[], || m.clone());
    let m = if performance { rank::tagged(&m) } else { m };
    let m = asks.or(benefit(&m, performance, env), &["BENEFIT"], || m.clone());
    (m, note + &also)
}

// The place in make prioritize's list that the filing of `title` asks for.
fn placing(title: &str, asks: &mut Asks) -> priority::Place {
    let (env, need) = asks.who();
    let place = priority::asked(title, env, need);
    asks.or(place, &["PRIORITY"], || priority::Place::Unasked)
}

// The filing's `research:` field, as [`research::asked`] reads it.
fn researched(of: (bool, bool), asks: &mut Asks) -> String {
    asks.or(research::asked(asks.who(), of), &["RESEARCH"], String::new)
}

// The filing checklist's first answers, as [`checklist::asked`] writes them.
fn listed(at: (&Path, &Path), title: &str, section: &Path, asks: &mut Asks) -> String {
    let (env, need) = asks.who();
    let list = checklist::asked(at, title, section, env, need);
    asks.or(list, &["FIGURES", "POPULATION", "BEFORE"], String::new)
}

// The directory of `feature`, where a filing under it goes; refused where there is no such feature.
fn placed(root: &Path, feature: &str) -> Result<std::path::PathBuf, Reply> {
    // the builder of a repair to `main` is briefed `F=main`, which is no feature: one who files under it is told where to
    if feature == l7r_queue::builder_queue::repairs::staged::MAIN_KEY {
        return Err(reply(String::new(), format!("task-add: F=main is a lane repair's holder, no feature of its own: file a defect of the lane, its repairs or the builders' tooling under F={LANE_FEATURE} (the follow-ups of 468, the landing lane's, closed), and one in a feature's own code under that feature (`git log -1 --format=%s -- <path>` names it)\n"), 2));
    }
    let d = spec_dir(root, feature).filter(|d| d.join("tasks.md").is_file());
    d.ok_or_else(|| {
        let why = format!(
            "task-add: no single feature {feature} with a tasks.md under {}\n",
            root.display()
        );
        reply(String::new(), why, 2)
    })
}

// Refuses a title that is no task to file: a finding some task already carries, or a small mend.
fn no_task(root: &Path, title: &str, env: Env) -> Result<(), Reply> {
    carried::refusal(root, title, env)
        // a lint, a wording, a doc line: mended in the filer's own commit, which costs less than a task
        .or_else(|| trivial::refusal(title, env))
        .map_or(Ok(()), Err)
}

// The path of the SECTION= file `section`; `cwd`, a directory, where none is given.
fn section_file(cwd: &Path, section: &str) -> Result<std::path::PathBuf, Reply> {
    let path = cwd.join(section);
    if section.is_empty() || path.is_file() {
        return Ok(path);
    }
    Err(reply(
        String::new(),
        format!("task-add: SECTION={section} is not a file\n"),
        2,
    ))
}

// `QUICK_OK`'s reason, and the check lines of `make quick` in `root`.
fn quick_of(root: &Path, env: Env) -> Result<(String, Vec<String>), Reply> {
    let quick_ok = quick_reason(env)?;
    let lines = quick::lines(root).map_err(|why| reply(String::new(), format!("task-add: refused, nothing written - make quick's checks cannot be listed, so what it writes cannot be checked (feature 451 T19): {why}\nRun it from the repository, whose Makefile has `quick:`.\n"), 2))?;
    Ok((quick_ok, lines))
}

// Is it a filing by hand that names no home, neither a feature nor a form (`given`, with the form's words) nor a task to be a note under?
fn unhoused(rest: &[String], given: &[String], (env, need): (Env, bool)) -> bool {
    let noted = env("TASK_FOLD_INTO").is_some_and(|w| !strip(&w).is_empty());
    need && !noted && rest.len() == given.len() && flags(rest, "").2.is_empty()
}

// The filing every entry above runs: what it wrote goes into `wrote`, and `need_kind` says whether the box must carry its kind tag.
fn cli_into(
    words: &[String],
    cwd: &Path,
    title: &str,
    told: Env,
    wrote: &mut wrote::Wrote,
    need_kind: bool,
) -> Reply {
    let joined = one_line(title);
    // a place of a refusal's own line left unfilled is no answer
    let env: Env = &|name: &str| asks::given(told, name);
    let given = asks::filled(words, told);
    let mut asks = Asks::of((&given, &joined), env, need_kind);
    let form = own_file::form(&given, env);
    let words = match form {
        Ok(own_file::Form::Line(rest)) if !unhoused(&rest, &given, (env, need_kind)) => rest,
        Ok(form) => {
            let (own_file::Form::Line(rest) | own_file::Form::File(rest)) = &form;
            if matches!(form, own_file::Form::Line(_)) {
                asks.homeless();
            }
            return own_file::cli(rest, cwd, &joined, &mut asks, wrote)
                .unwrap_or_else(|refused| refused);
        }
        Err(refused) => return refused,
    };
    let (physical, performance, args, section, tagged) = flags(&words, &joined);
    // a note under a standalone task names no feature
    let alone = fold::into::standalone(env) && args.iter().all(|f| lookup::is_home(f));
    if (args.len() != 1 && !alone) || tagged.is_empty() {
        return reply(String::new(), USAGE.to_owned(), 2);
    }
    let root = repo_root(cwd);
    let (title, wrapped) = marked(&tagged, &root, performance, &mut asks);
    let title = title.as_str();
    let place = placing(title, &mut asks);
    let research = researched((false, physical), &mut asks);
    asks.or(no_task(&root, title, env), &[], || ());
    let (feature, d) = if alone {
        ("standalone", own_file::folder(&root))
    } else {
        (args[0].as_str(), placed(&root, &args[0]))
    };
    let d = asks.or(d, &[], || root.clone());
    let (section, section_path) = asks.section(cwd, section);
    let into = asks.or(fold::into::asked(env, &section, physical), &[], || None);
    // the filing checklist's first answers, which go after the section as PERF=1's questions do
    let list = listed((&root, &d), title, &section_path, &mut asks);
    let (quick_ok, lines) = asks.or(quick_of(&root, env), &[], Default::default);
    if let Err(refused) = asks.end() {
        return refused;
    }
    let speed = match speed(&root, performance, title, (&section, &section_path)) {
        Ok(speed) => speed,
        Err(refused) => return refused,
    };
    let released = match tree_of(&root, feature, title) {
        Ok(released) => released,
        Err(refused) => return refused,
    };
    let _held = match lock(&root, &d, env) {
        Ok(held) => held,
        Err(refused) => return refused,
    };
    // ONE WRITER: the box and the section go into tasks.md and plan.md alone. Only the writer onto `staging` (`make file-staged`, or a
    // hand-in's commit) archives finished tasks and rolls a file over into parts, after its merge. Were each filing to do so, two trees
    // would make the same part or move and their merge would conflict.
    let after = |mut said: Reply| {
        // the note that a conversion's bare ident was put in backticks
        said.stderr.insert_str(0, &wrapped);
        said
    };
    let at = (root.as_path(), d.as_path(), feature);
    let quick = (lines.as_slice(), quick_ok.as_str());
    // the finding goes as a note under an open task's box, with no box of its own
    if let Some(into) = into {
        let folded = fold::into::file(at, &into, title, quick, released.as_ref(), (env, wrote));
        return after(priority::put((&root, &d), (&into, ""), &place, folded));
    }
    // asked under the lock, so that no other filing takes the last place meanwhile
    if let Some(refused) = cap::refusal(&d) {
        return after(refused);
    }
    after(
        match file(
            &root,
            &d,
            title,
            &section,
            &section_path,
            &research,
            &format!("{speed}{list}"),
        ) {
            Ok(filed) => {
                let box_ = (title, &place);
                kept(at, quick, box_, released.as_ref(), env, filed, wrote)
            }
            Err((err, why)) => raised("task-add", String::new(), &err, &why),
        },
    )
}

// A box [`file`] wrote, taken to its end: its text put into `wrote`, `make quick`'s checks run over it ([`checked`]), its tree's end
// made ([`ended`]), and what else is to say of it said. `at` and `quick` are as [`fold::into::file`] takes them.
fn kept(
    at: (&Path, &Path, &str),
    (lines, quick_ok): (&[String], &str),
    (title, place): (&str, &priority::Place),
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
    let put = (&filing, &placed);
    let said = checked(root, &put, lines, (out, err), quick_ok)
        .unwrap_or_else(|why| raised("task-add", String::new(), "", &why));
    let ended = ended(at, released, &filing.tid, || drop(marked), said, env);
    let ended = fold::told(root, d, &filing.tid, title, env, ended);
    let ended = paused(root, d, &filing.tid, ended, env);
    let ended = priority::put((root, d), (&filing.tid, title), place, ended);
    let waits = env("TASK_WAITS").unwrap_or_default(); // `make task-add WAITS=`
    procedure::queued(at, (&filing.tid, &waits), title, (ended, wrote)) // a conversion queued
}

// A filing's end. Under the tree's lock, and so after any hand-in that set the filing aside, its in-flight mark is removed by `unmark`.
// A filing kept in a released tree is then committed and filed onto `staging`, and so is one whose tree was held at the start and
// released by its hand-in meanwhile. `at` is the tree, the feature's directory and the feature as named; `what` names the filing.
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
        (Some(r), _) if said.code == 0 => released::file(root, (d, r), what, said, env),
        (None, Some(r)) if said.code == 0 => match released::refusal(&r, root, feature) {
            Some(no) => {
                let mut said = said;
                let _ = write!(said.stderr, "task-add: {what} is kept in {} uncommitted, but its hand-in released the tree while it ran: {}", root.display(), no.stderr);
                said.code = 1;
                said
            }
            None => released::file(root, (d, &r), what, said, env),
        },
        _ => said,
    };
    drop(tree);
    ended
}

// A filing kept while the pool is paused, `make pool-hold FILINGS=on` stands or a run list stands, or a close-out's fix round: the task
// held, or put on the run list, as it is filed, and that said. Where the hold cannot be written that is said too, and the filing is kept.
fn paused(root: &Path, d: &Path, tid: &str, mut said: Reply, env: Env) -> Reply {
    let Some(common) = common_dir(root).filter(|_| said.code == 0) else {
        return said;
    };
    let name = d.file_name().unwrap_or_default().to_string_lossy();
    let number = l7r_text::names::key_of(&name);
    let utc = l7r_gate_core::record::repo::utc_now();
    // a run list taking its tasks' follow-ups takes this one by its parents
    let parents = parents(&common, root, env);
    // a run list records the task's own kind, to count its follow-ups by, and takes a session's own filing by its domain
    let lines = l7r_gate_core::change_kind::lines(root, &number);
    let line = lines.get(&l7r_records::features::tasks::id_key(tid));
    let tag = line
        .and_then(|line| l7r_gate_core::change_kind::of(line))
        .and_then(Result::ok);
    let kind = tag.map(|t| t.kind.word);
    // no hold on filings holds a [detection] box, which joins a run list after its prioritized head
    let detection = line.is_some_and(|l| {
        l.split_once(tid)
            .is_some_and(|(_, t)| l7r_queue::builder_queue::policy::detection(t.trim_start()))
    });
    // a close-out's fix round is held for the close-out's own brief and never joins the run list
    let held = match close_out::held(&common, (&number, tid), &utc, env) {
        Ok(None) if detection => l7r_lane::pool_hold::detection::detected(
            &common,
            &format!("{number} {tid}"),
            &utc,
            kind,
        )
        .map(Some),
        Ok(None) => l7r_lane::pool_hold::hold_filed_as(
            &common,
            &format!("{number} {tid}"),
            &utc,
            (&parents, kind, tag.map(|t| t.domain)),
        ),
        closing => closing,
    };
    match held {
        Ok(Some(line)) => said.stdout.push_str(&line),
        Ok(None) => {}
        Err(e) => {
            let _ = writeln!(said.stderr, "task-add: {tid} filed, but not held as it is filed - {e}; make pool-hold TASKS=\"{number} {tid}\" REASON=\"<why>\" holds it");
        }
    }
    said
}

// How long a filing waits for another's lock, in seconds (GUESS, a knob: `L7R_TASK_ADD_LOCK_WAIT`). A filing holds it for up to two runs
// of quick's checks, the slowest measured near 15 seconds, and for its own filing onto `staging` where it makes one, which was not
// measured. The wait is meant to outlast these and still refuse a holder that hangs.
// PROCESS: TASK_ID_FROM_ONE_WRITER.one_filing_at_a_time
const LOCK_WAIT_S: f64 = 120.0;

// The feature's filing lock, held from the id's read to the filing's end: an `flock` in the git common directory, so that
// every worktree of the clone waits on the same one. Where no repository stands it is under `<root>/.git`. After [`LOCK_WAIT_S`] the
// filing is refused with nothing written, and the lock file is named.
// PROCESS: TASK_ID_FROM_ONE_WRITER.one_filing_at_a_time
pub(crate) fn lock(root: &Path, d: &Path, env: Env) -> Result<std::fs::File, Reply> {
    let name = d.file_name().unwrap_or_default().to_string_lossy();
    let path = common_dir(root)
        .unwrap_or(root.join(".git"))
        .join(format!("task-add-{name}.lock"));
    let wait = env("L7R_TASK_ADD_LOCK_WAIT")
        .and_then(|w| strip(&w).parse::<f64>().ok())
        .unwrap_or(LOCK_WAIT_S);
    match l7r_os::tool::flock_within(&path, wait) {
        Ok(Some(held)) => Ok(held),
        Ok(None) => Err(reply(String::new(), format!("task-add: refused, nothing written - another make task-add of {name} still holds {} after {wait} s: two filings at once threw both away (feature 451 T84). Wait for it to end and file again; its process: fuser -v {}; the wait is L7R_TASK_ADD_LOCK_WAIT seconds.\n", path.display(), path.display()), 2)),
        Err(e) => Err(raised("task-add", String::new(), "", &format!("{}: {e}", path.display()))),
    }
}

// One filing's own text, put into the files as they stand by [`Filing::put_in`] and taken out of them by [`Filing::take_out`].
struct Filing<'a> {
    // The tree the filing writes in, whose own git directory keeps its in-flight mark ([`in_flight`]).
    root: &'a Path,
    d: &'a Path,
    tid: String,
    title: &'a str,
    // its `research:` field
    research: &'a str,
    section: String,
}

// Where a filing's text went: each file's [`Insert`], and whether the filing made plan.md.
struct Placed {
    tasks: Insert,
    plan: Insert,
    plan_made: bool,
}

// A file's text with its line endings as they are, since only the filing's own text may change when it is taken out.
fn current(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    String::from_utf8(bytes).map_err(|e| format!("UnicodeDecodeError: {}: {e}", path.display()))
}

impl Filing<'_> {
    // The box and the section put into the files as they are now. The in-flight mark is written first, under the tree's lock, so that a
    // hand-in never stages the text half written.
    fn put_in(&self) -> Result<Placed, String> {
        let _tree = in_flight::hold(self.root)?;
        let (tasks_path, plan_path) = (self.d.join("tasks.md"), self.d.join("plan.md"));
        let tasks = read_strict(&tasks_path)?;
        let physical = self.research.starts_with(research::PHYSICAL);
        let mut boxed = add_box(&tasks, &self.tid, self.title, physical);
        let line = |words: &str| format!("\n      research: {words}\n");
        let of = |physical| {
            if physical {
                research::PHYSICAL
            } else {
                research::RENDERING
            }
        };
        boxed.text = boxed
            .text
            .replacen(&line(of(physical)), &line(self.research), 1);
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
        // no section to write: plan.md is untouched, and the empty insert is one that [`Filing::take_out`] passes over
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

    // The box and the section taken out of the files as they are now, whatever else was written meanwhile, and a plan.md the filing
    // made removed when nothing else is in it. Both files are tried before an error is given, which names each that failed.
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

// Removes a filing's in-flight mark however its run ends, an early return included.
struct Unmark<'a, 'b>(&'a Filing<'b>);

impl Drop for Unmark<'_, '_> {
    fn drop(&mut self) {
        in_flight::unmark(self.0.root, self.0.d, &self.0.tid);
    }
}

// The Speed-up questions that a filing as a line with PERF=1 (`performance`) has after its section, which may carry them already.
fn speed(
    root: &Path,
    performance: bool,
    title: &str,
    (section, path): (&str, &Path),
) -> Result<String, Reply> {
    let text = if section.is_empty() {
        Ok(String::new())
    } else {
        read_strict(path)
    };
    text.and_then(|t| questions::speed((root, performance), title, &t))
        .map_err(|why| raised("task-add", String::new(), "", &why))
}

// Whether a filing writes nothing into plan.md: it has no SECTION= file and nothing to add after one (`extra`, PERF=1's questions or the
// filing checklist), and past review-tier `builder` a builder writes no plan section, so a template would never be filled.
fn stubless(d: &Path, section: &str, extra: bool) -> bool {
    section.is_empty() && !extra && !l7r_lane_facts::knobs::review_tier_at(d).at_builder()
}

// What the section of a filing titled `title` opens with: the SECTION= file's text, or its kind's template where none is given.
fn base_text(stubless: bool, title: &str, section: &str, path: &Path) -> Result<String, String> {
    if stubless {
        Ok(String::new())
    } else if section.is_empty() {
        Ok(section_for(title))
    } else {
        read_strict(path)
    }
}

fn red_exit_note(section: &str) -> String {
    format!("task-add: SECTION={section}'s checklist item 6 routes no red exit through `make arbiter-ask` or `make budget-change` - the plan review will ask for: {RED_EXIT}\n")
}

// The box and the section written: what was printed, the filing and where its text went. The error holds what was printed before it.
fn file<'a>(
    root: &'a Path,
    d: &'a Path,
    title: &'a str,
    section: &str,
    section_path: &Path,
    research: &'a str,
    extra: &str,
) -> Result<(String, String, Filing<'a>, Placed), (String, String)> {
    let mut err = String::new();
    let tier = l7r_lane_facts::knobs::review_tier_at(d);
    let stubless = stubless(d, section, !extra.is_empty());
    let base =
        base_text(stubless, title, section, section_path).map_err(|why| (String::new(), why))?;
    let text = format!("{base}{extra}");
    if !section.is_empty() && lacks_red_exit(&text) {
        err = red_exit_note(section);
    }
    let fail = |why: String| (err.clone(), why);
    let filing = Filing {
        root,
        d,
        tid: next_id(d).map_err(fail)?,
        title,
        research,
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

mod asks;
mod cap;
pub mod carried;
mod checked;
mod checklist;
pub mod close_out;
mod closed;
pub mod compiler;
pub mod coordinator;
mod fold;
mod held;
mod id;
pub mod in_flight;
mod kind;
pub mod lookups;
mod own_file;
mod parents;
mod priority;
mod procedure;
mod questions;
mod quick;
mod rank;
mod released;
mod research;
mod speed_up;
mod subject;
pub mod task_move;
pub mod trivial;
mod waits;
pub mod wrote;

#[cfg(test)]
mod tests;
