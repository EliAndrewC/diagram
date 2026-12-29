// `make task-add`: a task filed under the next free id. It is a tool because a task written by hand costs a session a thousand tokens or
// more and lets two filings pick one id.
//
// A TASK IS A FILE OF ITS OWN ([`own_file`]), whoever files it. A `FOLD_INTO=` note is no task: it goes into the file of the task it is
// a note under ([`fold::into`]).
//
// THE TEXT under the file's header is the SECTION= file, whose `{T}` stands for the id. With no file given, the plan gate's template goes
// there. Past review-tier `builder` no section is written, unless there is a SECTION= file or PERF=1 or the filing checklist gives it
// text ([`stubless`]).
//
// IT ARCHIVES NOTHING. That is left to the writer onto `staging` (`make file-staged`, or a hand-in's commit), after its merge: were each
// filing to do so, two trees would make the same move and their merge would conflict.
//
// `make quick` IS RUN OVER WHAT IT WROTE ([`quick`], [`checked`]), so a filing that would fail the landing's checks is refused here. On
// a red the checks run again with what it wrote taken out: a failure only the filing brings refuses it, and a failure that was
// there without it is said and the filing kept. `QUICK_OK="<reason>"` files it anyway, recorded in the guard log.
//
// ONE FILING AT A TIME. The run holds the feature's filing lock ([`lock`]) from reading the id to its end, since two that read the ids at
// once would take the same one. The checks run in the tree itself and not in a copy, because their lines read whatever they like of it.

use std::fmt::Write as _;
use std::path::Path;

use karo_gate_plan::plan::template::{section_for, RED_EXIT};
// `LANE_FEATURE`, below, is the feature named to someone who files under `F=main`, a lane repair's holder; the round arbiter uses the
// same constant
use karo_base::escape::enough;
use karo_check_rounds::checks::arbiter::LANE_FEATURE;
use karo_os::log::Entry;
use karo_records::features::lookup;
use karo_text::layout::common_dir;
use karo_text::py_text::strip;
use serde_json::Value;

use crate::tick::{repo_root, spec_dir, Env};
use crate::{raised, read_strict, reply, Reply};
use asks::Asks;
use checked::{checked, Put};
#[cfg(test)]
use id::{next_id, RESERVED};
use parents::parents;
pub use parents::{cli_wrote_by, PARENTS};

// The usage line, said where `F=` is not one word or the title is empty.
const USAGE: &str = "usage: make task-add F=<feature> KIND=<kind>/<domain> TITLE=\"<what the task does>\" [SECTION=<file with {T}>] RESEARCH=sources|physical|rendering [PERF=1] [BUGFIX=\"<severity> <day it happened>\"] [BLOCKING=1] [DETECTION=1] [REGRESSES=<commit or task>] [FIGURES= POPULATION= BEFORE=, asked of a docs task, never of TYPE=Measurement] [LANDS_CODE=<what needs a compiler, or none> DOCS_MINUTES=<n>, asked of any other] [FILES=\"<paths>\"] [TYPE=<type>] [SPEEDUP=no:<why>, asked where its words speak of time or memory] [FIGURE=<a name in .settings/pace.json, or none:why>, asked of a Speed-up] [RULE=\"serves|changes <IDENT>.<rule>\"] [WAITS=\"S118 F123.T118\"] [FOLD_INTO=T<n>, or S<n> with no F=]\n  the task is a file of its own (498 T33), its SECTION= a text or a draft with a header; a standalone task: FORM=file and no F=\n";

// Whether a section's approach block routes a red result (its item 6) through neither `make arbiter-ask` nor `make budget-change`. It
// asks the plan lint's own rule, so that no section is warned of here which `make decide` and `make plan-delta` would pass.
// PROCESS: `PLAN_LINTED_BEFORE_REVIEW.red_exit_routed`
fn lacks_red_exit(section: &str) -> bool {
    karo_gate_plan::plan::red_exit_unrouted(&section.replace("{T}", "T0"))
}

// `karo-gate task-add ...` from `cwd`, the title handed in as the environment's `TASK_TITLE`.
#[must_use]
pub fn cli(words: &[String], cwd: &Path, title: &str) -> Reply {
    cli_kind_with(words, cwd, title, &process_env)
}

// [`cli`] with the environment read through `env`. It asks every box for its kind tag ([`kind`]); [`cli_wrote`], the tier review's
// carry, asks none.
pub(crate) fn cli_kind_with(words: &[String], cwd: &Path, title: &str, env: Env) -> Reply {
    cli_into(words, cwd, title, env, &mut wrote::Wrote::default(), true)
}

// [`cli`], and each file the filing made or changed ([`wrote::Wrote`]), so that a caller can commit the filing's own change and
// no other of those files. A refused filing's change may stand in it, so the caller reads the reply's code first.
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
    (said, wrote)
}

fn process_env(k: &str) -> Option<String> {
    std::env::var(k).ok()
}

// One guard-log entry (`make guard-log GUARD=task-add`) of a refusal or an escape taken. A log that cannot be written stops no filing.
fn record(event: &str, detail: &str, rule: &str) {
    let detail: String = detail.chars().take(400).collect();
    let _ = karo_os::log::write(&Entry {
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
    use karo_queue::builder_queue::policy::benefit::{tagged, value, FORM, OPEN, UNKNOWN};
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
    let perf = performance || karo_queue::builder_queue::perf::performance("", title, "");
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
    // ESCAPE RECORDED HERE: BENEFIT_OK
    record("escaped", &unknown, "BENEFIT_OK");
    Ok(tagged(title, UNKNOWN))
}

// `title` with the mark `make task-time` and `make feature-report` count a regression by: `REGRESSES=<commit or task>`
// (`TASK_REGRESSES`), written `[regresses: <ref>]` after its leading tags. A value naming neither, or one given beside a title that
// carries its own tag, is refused and nothing is written.
fn regresses(title: &str, env: Env) -> Result<String, Reply> {
    use karo_gate_core::regresses::{parse, tagged, OPEN};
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
    let tagged = format!("{} {title}", karo_queue::builder_queue::policy::BUGFIX_TAG);
    let title = if fix && !title.is_empty() && !karo_queue::builder_queue::policy::bugfix(title) {
        tagged.as_str()
    } else {
        title
    };
    let blocked = format!(
        "{} {title}",
        karo_queue::builder_queue::policy::BLOCKING_TAG
    );
    if block && !title.is_empty() && !karo_queue::builder_queue::policy::blocking(title) {
        blocked
    } else {
        title.to_owned()
    }
}

// `title` with the `[detection]` mark first, for a gap in the tools that was found by hand.
fn detected(title: &str, detect: bool) -> String {
    use karo_queue::builder_queue::policy::{detection, DETECTION_TAG};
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
    // ESCAPE RECORDED ELSEWHERE: QUICK_OK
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
// and filed onto `staging` at its end. Refused where [`held::refusal`] says so, before an id is read.
fn tree_of(root: &Path, feature: &str, title: &str) -> Result<Option<released::Released>, Reply> {
    let released = released::of(root);
    released
        .is_none()
        .then(|| held::refusal(root, feature, title))
        .flatten()
        .map_or(Ok(released), Err)
}

// [`cli`] with the environment read through `env` and no kind tag asked, for the tests that check a filed task word for word.
#[cfg(test)]
pub(crate) fn cli_with(words: &[String], cwd: &Path, title: &str, env: Env) -> Reply {
    cli_into(words, cwd, title, env, &mut wrote::Wrote::default(), false)
}

// A title over several lines, as a carried finding's list is, put on one: a field of a file's header is one line, and the rest would fall out of it.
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
    // before the rank, which a bug's severity answers
    let (title, raised) = severity::written(title, asks);
    let m = asks.or(regresses(&title, env), &[], || title.clone());
    // a title that carries a kind tag, malformed, is mended there
    let own = karo_os::change_kind::carried(&m);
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
    (m, raised + &note + &also)
}

// The place in make prioritize's list that the filing of `title` asks for.
fn placing(title: &str, asks: &mut Asks) -> priority::Place {
    let (env, need) = asks.who();
    let place = priority::asked(title, env, need);
    asks.or(place, &["PRIORITY"], || priority::Place::Unasked)
}

// The filing's `research:` field and boxes, as [`research::asked`] has them of the project of `root`.
fn researched(root: &Path, of: (bool, bool), asks: &mut Asks) -> research::Filed {
    let filed = research::asked(root, asks.who(), of);
    asks.or(filed, &["RESEARCH"], research::Filed::default)
}

// The filing checklist's first answers, as [`checklist::asked`] writes them; `measured` is whether the task is given the Measurement list.
fn listed(
    at: (&Path, &Path),
    title: &str,
    section: &Path,
    measured: bool,
    asks: &mut Asks,
) -> String {
    let list = checklist::asked(at, title, section, asks.who(), measured);
    asks.or(list, &["FIGURES", "POPULATION", "BEFORE"], String::new)
}

// The directory of `feature`, where a filing under it goes; refused where there is no such feature.
fn placed(root: &Path, feature: &str) -> Result<std::path::PathBuf, Reply> {
    // the builder of a repair to `main` is briefed `F=main`, which is no feature: one who files under it is told where to
    if feature == karo_queue::builder_queue::repairs::staged::MAIN_KEY {
        return Err(reply(String::new(), format!("task-add: F=main is a lane repair's holder, no feature of its own: file a defect of the lane, its repairs or the builders' tooling under F={LANE_FEATURE} (the follow-ups of 468, the landing lane's, closed), and one in a feature's own code under that feature (`git log -1 --format=%s -- <path>` names it)\n"), 2));
    }
    // a feature with a plan takes its first task, and one with none is filed alone: nothing is built under it yet
    let d = spec_dir(root, feature).filter(|d| {
        use karo_records::features::spec_dir::{has_plan, has_tasks};
        has_plan(d) || has_tasks(d)
    });
    d.ok_or_else(|| {
        let why = format!(
            "task-add: no single feature {feature} with a plan.md under {}\n",
            root.display()
        );
        reply(String::new(), why, 2)
    })
}

// Whether `feature`, a number or `standalone`, takes one more task in `root`: it is there, not closed and not at its cap. A program asks it
// before it files, since it has no one to read the refusal.
#[must_use]
pub fn takes(root: &Path, feature: &str) -> bool {
    lookup::is_home(feature) || placed(root, feature).is_ok_and(|d| cap::refusal(&d).is_none())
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
    asks.or(asks::marks_read(env), &[], || ());
    asks.or(designated::of(env).map(|_| ()), &[], || ());
    let rest = match own_file::form(&given, env) {
        Ok(own_file::Form::Note(rest)) => {
            return note(&rest, cwd, &joined, &mut asks, wrote).unwrap_or_else(|refused| refused)
        }
        Ok(own_file::Form::File(rest)) => rest,
        Ok(own_file::Form::Homeless) if need_kind => {
            asks.homeless();
            given.clone()
        }
        Ok(own_file::Form::Homeless) => return reply(String::new(), USAGE.to_owned(), 2),
        Err(refused) => return refused,
    };
    own_file::cli(&rest, cwd, &joined, &mut asks, wrote).unwrap_or_else(|refused| refused)
}

// A `FOLD_INTO=` note, asked what a filing is and written into the file of the task it goes under.
fn note(
    words: &[String],
    cwd: &Path,
    title: &str,
    asks: &mut Asks,
    wrote: &mut wrote::Wrote,
) -> Result<Reply, Reply> {
    let (env, _) = asks.who();
    let (physical, performance, args, section, tagged) = flags(words, title);
    // a note under a standalone task names no feature
    let alone = fold::into::standalone(env) && args.iter().all(|f| lookup::is_home(f));
    if (args.len() != 1 && !alone) || tagged.is_empty() {
        return Err(reply(String::new(), USAGE.to_owned(), 2));
    }
    let root = repo_root(cwd);
    let (title, wrapped) = marked(&tagged, &root, performance, asks);
    let title = title.as_str();
    let place = placing(title, asks);
    researched(&root, (false, physical), asks);
    asks.or(no_task(&root, title, env), &[], || ());
    let (feature, d) = if alone {
        ("standalone", Ok(own_file::folder(&root)))
    } else {
        (args[0].as_str(), placed(&root, &args[0]))
    };
    let d = asks.or(d, &[], || root.clone());
    let (section, section_path) = asks.section(cwd, section);
    let into = asks.or(fold::into::asked(env, &section, physical), &[], String::new);
    listed((&root, &d), title, &section_path, false, asks);
    let (quick_ok, lines) = asks.or(quick_of(&root, env), &[], Default::default);
    asks.end()?;
    let _held = lock(&root, &d, env)?;
    let at = (root.as_path(), d.as_path(), feature);
    let folded = fold::into::file(at, &into, title, (&lines, &quick_ok), (env, wrote));
    let mut said = priority::put((&root, &d), (&into, ""), &place, folded);
    // the note that a conversion's bare ident was put in backticks
    said.stderr.insert_str(0, &wrapped);
    Ok(said)
}

// A filing kept while the pool is paused, `make pool-hold FILINGS=on` stands or a run list stands, or a close-out's fix round: the task
// held, or put on the run list, as it is filed, and that said. Where the hold cannot be written that is said too, and the filing is kept.
fn paused(root: &Path, d: &Path, tid: &str, mut said: Reply, env: Env) -> Reply {
    let Some(common) = common_dir(root).filter(|_| said.code == 0) else {
        return said;
    };
    let name = d.file_name().unwrap_or_default().to_string_lossy();
    let number = karo_text::names::key_of(&name);
    let utc = karo_gate_core::record::repo::utc_now();
    // a run list taking its tasks' follow-ups takes this one by its parents
    let parents = parents(&common, root, env);
    // a run list records the task's own kind, to count its follow-ups by, and takes a session's own filing by its domain
    let lines = karo_gate_core::change_kind::lines(root, &number);
    let line = lines.get(&karo_records::features::tasks::id_key(tid));
    let tag = line
        .and_then(|line| karo_gate_core::change_kind::of(line))
        .and_then(Result::ok);
    let kind = tag.map(|t| t.kind.word);
    // no hold on filings holds a [detection] box, which joins a run list after its prioritized head
    let detection = line.is_some_and(|l| {
        l.split_once(tid)
            .is_some_and(|(_, t)| karo_queue::builder_queue::policy::detection(t.trim_start()))
    });
    // under designated work, what puts it in is marked and whether it is in is said
    let words = line
        .and_then(|l| l.split_once(tid))
        .map_or("", |(_, t)| t.trim_start());
    match designated::marked(&common, root, (&format!("{number} {tid}"), words), &parents) {
        Ok(line) => said.stdout.push_str(&line),
        Err(e) => {
            let _ = writeln!(said.stderr, "task-add: {tid} filed, but not written into the designated work - {e}; make designate ADD=\"{number} {tid}\" takes it in");
        }
    }
    // a close-out's fix round is held for the close-out's own brief and never joins the run list
    let held = match close_out::held(&common, (&number, tid), &utc, env) {
        Ok(None) if detection => karo_lane::pool_hold::detection::detected(
            &common,
            &format!("{number} {tid}"),
            &utc,
            kind,
        )
        .map(Some),
        Ok(None) => karo_lane::pool_hold::hold_filed_as(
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

// How long a filing waits for another's lock, in seconds (GUESS, a knob: `KARO_TASK_ADD_LOCK_WAIT`). A filing holds it for up to two runs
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
    let wait = env("KARO_TASK_ADD_LOCK_WAIT")
        .and_then(|w| strip(&w).parse::<f64>().ok())
        .unwrap_or(LOCK_WAIT_S);
    match karo_os::tool::flock_within(&path, wait) {
        Ok(Some(held)) => Ok(held),
        Ok(None) => Err(reply(String::new(), format!("task-add: refused, nothing written - another make task-add of {name} still holds {} after {wait} s: two filings at once threw both away (feature 451 T84). Wait for it to end and file again; its process: fuser -v {}; the wait is KARO_TASK_ADD_LOCK_WAIT seconds.\n", path.display(), path.display()), 2)),
        Err(e) => Err(raised("task-add", String::new(), "", &format!("{}: {e}", path.display()))),
    }
}

// Whether a filing writes no section: it has no SECTION= file and nothing to add after one (`extra`, PERF=1's questions or the
// filing checklist), and past review-tier `builder` a builder writes no plan section, so a template would never be filled.
fn stubless(d: &Path, section: &str, extra: bool) -> bool {
    section.is_empty() && !extra && !karo_lane_facts::knobs::review_tier_at(d).at_builder()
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

mod asks;
mod cap;
pub mod carried;
mod change;
mod checked;
mod checklist;
pub mod close_out;
mod closed;
pub mod compiler;
pub mod coordinator;
pub(crate) mod designated;
mod figure;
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
mod rule;
mod severity;
mod speed_up;
mod subject;
pub mod task_move;
pub mod trivial;
mod waits;
pub mod wrote;

#[cfg(test)]
mod tests;
