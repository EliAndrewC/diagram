// THE TASK'S PROCEDURE IN ITS BRIEF: a task line's `[procedure: <name>]` names `docs/process/procedures/<name>.md`, whose three
// parts - its opening check, its working checklist and its close-out - the brief carries. Where the opening check's `replaces: plan
// review` line says so, they stand in place of the default's opening steps (the plan section, `make decide` and the plan review); a
// procedure without that line keeps the plan review. A listed kind with no file yet runs the default.
//
// THE OPENING CHECK runs before the tree is taken, so before any edit; a refusal names the task and what is wrong with it, with no
// escape. For `process-decision-conversion`: the task line names exactly one ident in backticks that is a `docs/process/<IDENT>/`
// directory at the tree's base. ITS SCOPE IS BUILT THERE AND THEN: that directory, each file citing `PROCESS: <IDENT>` and those
// files' tests (`l7r_gate_comments::ident_scope`), beside the conversion's own records (`l7r_records::procedure::conversion_records`) -
// never taken from the queue entry's `files=`, a list written at filing that a later change makes stale. An entry's path outside
// the scope is refused as a wider task's, but one the scope held when it was listed ([`once_held`]) is stale: said on stderr, held
// to nothing. A diff reaching past the scope is the close-out's record's to refuse, which builds the same one at the diff's commit
// (`procedure/close/scope.rs`). A lane repair's brief does not run the check again: it mends the change the first brief checked.
//
// The block carries the parts by name, their counts and the file, not their text: the block stays under the 2,000 characters
// `agent-prefix-hooks` refuses a repeat of, and a second conversion's brief would repeat the whole file.
//
// THE ONE READER: the tag and the file are read by `l7r_records::procedure`, as `make task-add` and `make quick` read them, so a
// tag not written as a name, a name with neither a file nor a place among its listed kinds, and a file `make quick` refuses are
// refused here too. The file is read at the tree's base (`staging`'s at `staged`), so by [`procedure::parse`] over that text rather
// than [`procedure::find`], which reads the clone's own.

use std::fmt::Write as _;
use std::path::Path;

use l7r_check_rounds::checks::arbiter::iso_seconds;
use l7r_gate_comments::ident_scope;
use l7r_gate_core::word_origin::Search;
use l7r_queue::builder_queue;
use l7r_queue::builder_queue::policy::closing;
use l7r_records::features::lookup;
use l7r_records::procedure::{self, close_out};

use super::STAGING;

// The conversion kind's name.
pub const CONVERSION: &str = "process-decision-conversion";

// The verdict-apply kind's name: a step the close-out cycle dispatches, never a task filed or briefed.
// PROCESS: CLOSE_OUT_RUN_BY_SCRIPT.text_fix_applied
pub const APPLY: &str = "verdict-apply";

// Why a line tagged [`APPLY`] is no task, said alike by `make task-add`'s refusal of its filing and the brief's of a line written
// by hand.
#[must_use]
pub fn apply_is_no_task() -> String {
    format!("procedure {APPLY} is no task's: the close-out cycle dispatches the {APPLY} agent on a process-format verdict (docs/process/procedures/{APPLY}.md), nothing filed or briefed")
}

// A task's procedure as its brief carries it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Procedure {
    pub(super) name: String,
    // Its opening check names the close-out that replaces the plan review.
    pub(super) replaces: bool,
    // The top-level items of each part, in [`procedure::PARTS`]' order.
    counts: [usize; 3],
    // What its opening check found, said in the block (the ident checked and the file to read).
    found: String,
    // Its opening check was not run again, the brief a lane repair's.
    repaired: bool,
}

impl Procedure {
    // The file's path under the tree's base.
    fn path(&self) -> String {
        format!("{}/{}.md", procedure::DIR, self.name)
    }

    // The block's line carrying the procedure.
    #[must_use]
    pub fn line(&self) -> String {
        let [open, work, close] = self.counts;
        if self.name == close_out::NAME {
            // the close-out task's own, every part its builder's
            format!("PROCEDURE {} ({}, read it whole first; it replaces the plan review): its Opening check ({}) passed at this brief{}; its Working checklist ({}, each with its pitfall) is your SHAPE; its Close-out ({}) is yours, your hand-in its last.\n", self.name, self.path(), counted(open, "item"), self.found, counted(work, "step"), counted(close, "step"))
        } else if self.replaces {
            let at = if self.repaired {
                "the task's first brief, not run again at a repair's"
            } else {
                "this brief"
            };
            format!("PROCEDURE {} ({}, read it whole first; it replaces the plan review): its Opening check ({}) passed at {at}{}; its Working checklist ({}, each with its pitfall) is your SHAPE; its Close-out ({}) is the session's, after your hand-in.\n",self.name, self.path(), counted(open, "item"), self.found, counted(work, "step"), counted(close, "step"))
        } else {
            format!("PROCEDURE {} ({}, read it whole first): it keeps the plan review as its opening check; its Working checklist ({}) is yours; its Close-out ({}) is the session's.\n", self.name, self.path(), counted(work, "step"), counted(close, "step"))
        }
    }

    // The STOP POINT of a procedure replacing the plan review: no plan section, `make decide` or plan review asked.
    pub(super) fn stop(&self) -> String {
        if self.name == close_out::NAME {
            return format!("STOP POINT (fix, procedure {}): its Working checklist to the workflow's `recorded`, then hand in - no plan section, `make decide` or plan review.", self.name);
        }
        format!("STOP POINT (fix, procedure {}): its Working checklist, then hand in; the close-out is the session's - no plan section, `make decide`, plan review or claims step.", self.name)
    }
}

// The text of `rel` at the tree's base: `staging`'s where `staged`, else the clone's own file.
fn text_at(clone: &Path, staged: bool, rel: &str) -> Option<String> {
    if !staged {
        return std::fs::read_to_string(clone.join(rel)).ok();
    }
    let out = crate::git_out(clone, &["show", &format!("{STAGING}:{rel}")]).ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

// Whether `rel` is a directory at the tree's base.
fn dir_at(clone: &Path, staged: bool, rel: &str) -> bool {
    if !staged {
        return clone.join(rel).is_dir();
    }
    crate::git_out(clone, &["cat-file", "-t", &format!("{STAGING}:{rel}")])
        .is_ok_and(|o| o.status.success() && o.stdout.starts_with(b"tree"))
}

// Procedure `name`, its file `text` (at `path`) read by [`procedure::parse`], the reader `make quick` checks every file by; the
// refusal where that reader refuses it.
fn parts(name: &str, path: &str, text: &str) -> Result<Procedure, String> {
    let read = procedure::parse(name, text)
        .map_err(|why| format!("builder-brief: refused - {path}: {why}\n"))?;
    Ok(Procedure {
        name: name.to_owned(),
        replaces: read.replaces == procedure::Replaces::PlanReview,
        counts: read
            .parts
            .map(|part| part.lines().filter(|l| l.starts_with("- ")).count()),
        found: String::new(),
        repaired: false,
    })
}

// The idents `line` names in backticks, sorted and once each: the conversion's opening check's reading, `make task-add`'s at filing
// too.
#[must_use]
pub fn backticked(line: &str) -> Vec<&str> {
    let mut ids: Vec<&str> = line
        .split('`')
        .skip(1)
        .step_by(2)
        .filter(|w| ident(w))
        .collect();
    ids.sort_unstable();
    ids.dedup();
    ids
}

// An ident: a capital, then capitals, digits and underscores.
#[must_use]
pub fn ident(word: &str) -> bool {
    let mut chars = word.chars();
    chars.next().is_some_and(|c| c.is_ascii_uppercase())
        && word.len() > 1
        && chars.all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
}

// What a brief asks of its procedure: the clone, its tree's base, the feature and the tasks with their lines.
pub struct Of<'a> {
    pub(super) clone: &'a Path,
    pub(super) staged: bool,
    pub(super) key: &'a str,
    // The feature directory's name, `specs/open/features/<name>/`.
    pub(super) name: &'a str,
    pub(super) kind: &'a str,
    pub(super) task: &'a str,
    // The git common directory, where `l7r-process-format/<run>/` holds the process-format runs.
    pub(super) common: &'a Path,
    // Where Claude Code keeps the sessions' transcripts, which say what bundles a process-format agent was sent on.
    pub(super) projects: &'a Path,
    // The task's first brief: no lane repair, and no source notes written by an earlier one (a fix round's).
    pub(super) first: bool,
    // A lane repair's brief: the conversion's opening check is not run again.
    pub(super) repair: bool,
}

// The procedure the brief's tasks run, after its opening check, and the notes it says on stderr; none for the default. The refusal,
// before any tree is taken, where the bundle mixes procedures, a replacing one is briefed as another kind than a fix, its file
// lacks a part, its opening check fails, or a task's tag is [`APPLY`], a step no builder is briefed.
// PROCESS: PROCEDURE_BY_TASK_KIND.own_procedure_named
// PROCESS: PROCEDURE_BY_TASK_KIND.one_procedure_a_brief
// PROCESS: PROCEDURE_BY_TASK_KIND.opening_check_first
pub fn of(
    o: &Of,
    lines: &[(&String, String)],
    notes: &mut String,
) -> Result<Option<Procedure>, String> {
    let mut tags: Vec<(&str, Option<String>)> = Vec::new();
    for (t, l) in lines {
        let name = procedure::of(l)
            .transpose()
            .map_err(|why| refiled(o, t, &why))?;
        // a verdict-apply line written by hand is refused as its filing is, whether or not its file stands
        if name.as_deref() == Some(APPLY) {
            return Err(format!("builder-brief: refused - {} {t}'s procedure tag: {}; re-file a fix the step sets aside without the tag\n", o.key, apply_is_no_task()));
        }
        tags.push((t.as_str(), name));
    }
    let Some(name) = tags.first().and_then(|(_, n)| n.as_deref()) else {
        if tags.iter().any(|(_, n)| n.is_some()) {
            return Err(mixed(o, &tags));
        }
        return Ok(None);
    };
    if tags.iter().any(|(_, n)| n.as_deref() != Some(name)) {
        return Err(mixed(o, &tags));
    }
    let path = format!("{}/{name}.md", procedure::DIR);
    let Some(text) = text_at(o.clone, o.staged, &path) else {
        // `procedure::find`'s rule, read at the tree's base: a listed kind with no file runs the default, any other name is refused
        if !procedure::LISTED.contains(&name) {
            let why = format!("`{name}` has no procedure file ({path}) and is none of the kinds that run the default until theirs is written ({})", procedure::LISTED.join(", "));
            return Err(refiled(o, tags[0].0, &why));
        }
        let _ = writeln!(
            notes,
            "builder-brief: {} {}'s [procedure: {name}] has no {path}: it runs the default",
            o.key, o.task
        );
        return Ok(None);
    };
    let mut p = parts(name, &path, &text)?;
    if p.replaces && o.kind != "fix" {
        return Err(format!("builder-brief: refused - {} {} runs procedure {name}, which replaces the plan review: brief it KIND=fix\n  make builder-brief T={} F={} KIND=fix\n", o.key, o.task, o.task, o.key));
    }
    // a repair mends the task's own handed-in change, whose scope its first brief checked - and that change may have un-cited the
    // very files its queue entry names, which the check would then refuse
    p.repaired = name == CONVERSION && o.repair;
    if name == CONVERSION && !o.repair {
        for (t, line) in lines {
            p.found = conversion(o, t, line, notes)
                .map_err(|why| format!("builder-brief: refused - {} {t}'s opening check (procedure {name}): {why}. A conversion reaches no further than one decision's directory and the comment lines citing it (spec US2 scenario 5), so it runs the default: re-file it without the tag, or split it into a conversion task and a default task\n", o.key))?;
            if let Some(why) = unformatted(o, line) {
                return Err(format!("builder-brief: refused - {} {t}'s opening check (procedure {name}): {why}, then brief {t} again\n", o.key));
            }
        }
    }
    if name == close_out::NAME {
        p.found = close_out_args(o, lines).map_err(|why| {
            format!(
                "builder-brief: refused - {} {}'s opening check (procedure {name}): {why}\n",
                o.key, o.task
            )
        })?;
    }
    Ok(Some(p))
}

// A close-out task's opening check: one task naming one conversion, open still, that no paperwork tree closes out; what the block
// says is the workflow's args, `brief_at` the conversion's last brief in the pool's log.
fn close_out_args(o: &Of, lines: &[(&String, String)]) -> Result<String, String> {
    let [(own, line)] = lines else {
        return Err("a close-out is briefed alone, one conversion a tree".to_owned());
    };
    let ids = backticked(line);
    let (Some((feature, task)), [ident]) = (close_out::closes(line), &ids[..]) else {
        return Err(format!("{own}'s line names no one conversion (`the close-out of <feature> T<n>`, its ident in backticks)"));
    };
    let text = l7r_queue::builder_queue::light::text(o.clone, &feature);
    if !text
        .lines()
        .any(|l| l.starts_with(&format!("- [ ] {task} ")))
    {
        return Err(format!("{feature} {task} is no open task: closed out already - make task-withdraw takes {own} back"));
    }
    if let Some(tree) = closing::elsewhere(o.common, &feature, &task) {
        return Err(format!("{feature} {task} is being closed out in {tree}"));
    }
    // named with its own feature where its conversion's was at its task cap and it stands in the successor
    let other = Some(o.key).filter(|k| *k != feature);
    let own = l7r_queue::builder_queue::policy::on_main::written(other, own);
    let name = format!("{feature} {task}");
    let briefs = l7r_lane::lane_log::lines_with(
        &o.common.join(l7r_base::names::POOL_LOG),
        &["\"brief\"", &format!("\"{name}\"")],
    );
    let at = briefs
        .iter()
        .rfind(|l| l["event"] == "brief" && l["detail"] == name.as_str())
        .and_then(|l| l["utc"].as_str())
        .unwrap_or("not logged");
    Ok(format!(" for `{ident}`, {name}'s; run Workflow close-out once, args {{\"tree\": \"<your TREE>\", \"feature\": \"{feature}\", \"task\": \"{task}\", \"ident\": \"{ident}\", \"procedure\": \"{CONVERSION}\", \"brief_at\": \"{at}\", \"as\": \"{own}\"}}"))
}

// The refusal of a bundle whose tasks run different procedures.
fn mixed(o: &Of, tags: &[(&str, Option<String>)]) -> String {
    let each: Vec<String> = tags
        .iter()
        .map(|(t, n)| format!("{t} {}", n.as_deref().unwrap_or("the default")))
        .collect();
    format!(
        "builder-brief: refused - {} {} mixes procedures ({}): a bundle runs one; brief each alone\n",
        o.key,
        o.task,
        each.join(", ")
    )
}

// The refusal of task `task`'s tag, `why` the shared reader's: the task is re-filed, its tag naming a procedure or gone.
fn refiled(o: &Of, task: &str, why: &str) -> String {
    format!("builder-brief: refused - {} {task}'s procedure tag: {why}: re-file it naming a procedure, or without the tag to run the default\n", o.key)
}

// The conversion's opening check of `task` and its `line`: what the block says it found, or why it refuses; a stale path of its
// queue entries is said in `notes`.
// PROCESS: PROCEDURE_BY_TASK_KIND.one_decision_in_scope
fn conversion(o: &Of, task: &str, line: &str, notes: &mut String) -> Result<String, String> {
    let ids = backticked(line);
    let [id] = ids[..] else {
        let named: Vec<String> = ids.iter().map(|i| format!("`{i}`")).collect();
        return Err(format!(
            "its line names {} idents in backticks ({}), not exactly one",
            ids.len(),
            named.join(", ")
        ));
    };
    let dir = format!("docs/process/{id}");
    if !dir_at(o.clone, o.staged, &dir) {
        return Err(format!("{dir}/ is no directory at the tree's base"));
    }
    let queue = lookup::dir_named(o.clone, o.name)
        .and_then(|d| std::fs::read_to_string(d.join(l7r_base::names::QUEUE_FILE)).ok());
    let entries = builder_queue::parse(&queue.unwrap_or_default()).unwrap_or_default();
    let base = if o.staged { STAGING } else { "HEAD" };
    let scope = ident_scope::files(o.clone, base, id);
    let within = |f: &str| f == dir || f.starts_with(&format!("{dir}/"));
    for f in entries
        .iter()
        .filter(|e| e.tasks.iter().any(|t| t == task))
        .flat_map(|e| &e.files)
        .map(|f| f.trim_end_matches('/'))
        .filter(|f| !within(f) && !procedure::is_conversion_record(o.name, f))
        .filter(|f| !scope.iter().any(|s| s == f))
    {
        if !once_held(o.clone, base, id, f)? {
            return Err(format!("its queue entry's files= path {f} is outside {dir}/, cites no `PROCESS: {id}` and is no test file of one that does, now or when it was listed, and is none of the conversion's own records ({})", procedure::conversion_records(&super::home_in(o.clone, o.name)).join(", ")));
        }
        let _ = writeln!(notes, "builder-brief: {} {task}'s queue entry lists {f}, in `{id}`'s scope when it was listed and no longer: a change there is not this conversion's", o.key);
    }
    Ok(format!(
        " for `{id}`, its scope built now - {dir}/ and the comments of {} (what cites it, their tests) - so read docs/process/process-format.md whole before the first edit",
        counted(scope.len(), "file")
    ))
}

// Whether `file` was in `id`'s scope when a queue entry listed it: at any commit of `base`'s history that wrote or took out the
// path in a feature's queue file (a task moved to another feature keeps its first listing's). Such a path went stale; any other was
// put there as a wider scope, which the opening check refuses. The search is bounded ([`Search`]); one that gives no answer is said, and
// never read as a path that was not held.
// PROCESS: PROCEDURE_BY_TASK_KIND.one_decision_in_scope
fn once_held(clone: &Path, base: &str, id: &str, file: &str) -> Result<bool, String> {
    let pick = format!("-S{file}");
    let queues = lookup::pathspecs(l7r_base::names::QUEUE_FILE);
    let mut args = vec!["--format=%H", &pick, base, "--"];
    args.extend(queues.iter().map(String::as_str));
    let listed = Search::of(clone)
        .and_then(|search| search.log(&args))
        .map_err(|why| format!("whether its queue entry's files= path {file} was once in `{id}`'s scope is not known: {why}"))?;
    Ok(listed
        .lines()
        .any(|c| ident_scope::files(clone, c, id).iter().any(|s| s == file)))
}

// The round arbiter's rulings, any of which binds on the format trigger as the process-format verdict (`make procedure-close`'s
// `close.rs`).
const RULINGS: [&str; 3] = ["continue", "accept", "process-fault"];

// PROCESS: DECISION_FILES_HELD_TO_FORMAT.format_before_citations
// THE FORMAT FIRST (the procedure's "Before the brief"): a first brief of a task on an ident already converted - its directory at
// the tree's base holding `CLAUDE.md` and `why.md` and no `decision.md`, so a citation run or a re-conversion - whose ident has no
// passing process-format verdict, why it is refused. Without a passed run, its close-out would judge the earlier conversion's text
// beside the citations. None where one has passed, the ident is in the old layout (its conversion's close-out runs process-format),
// or the brief is a later one (a fix round or a lane repair, whose close-out has not yet run).
//
// A verdict passes as `make procedure-close` takes it (`close.rs`): the agent's reply counting `0 finding(s)` for the ident with no
// rule ruled BROKEN, a third run's whose every finding is new ground, its fix committed ([`new_ground_stands`]), or a round
// arbiter's ruling on the format trigger, saved as `<IDENT>-verdict.md` beside that ident's bundle in a run directory under
// `l7r-process-format/`.
fn unformatted(o: &Of, line: &str) -> Option<String> {
    // the one ident `conversion` has already held the line to
    let id = *backticked(line).first()?;
    let dir = format!("docs/process/{id}");
    let at = |f: &str| text_at(o.clone, o.staged, &format!("{dir}/{f}")).is_some();
    if !o.first || !at("CLAUDE.md") || !at("why.md") || at("decision.md") {
        return None;
    }
    let runs = o.common.join("l7r-process-format");
    let passed = std::fs::read_dir(&runs)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|run| run.join(format!("{id}.md")).is_file())
        .filter_map(|run| std::fs::read_to_string(run.join(format!("{id}-verdict.md"))).ok())
        .any(|text| passes(&text, id) || new_ground_stands(o, &text, id))
        || closed_out(o, id);
    (!passed).then(|| format!("`{id}` is converted ({dir}/ holds CLAUDE.md and why.md) and no process-format run on it has passed, so its close-out would judge the earlier conversion's text with the citations (485 T44). Run process-format first: make process-format-bundle IDENTS={id}, one process-format dispatch on its bundle, its BROKEN findings fixed and the run repeated under its stopping rule; save the passing reply (or a third run's whose every finding is new ground, its fix committed, or the round arbiter's ruling on the format trigger) beside that bundle as {}/{id}-verdict.md", runs.join("<run>").display()))
}

// Where the close-out cycle saves each run's reply, `<FEATURE>-<TASK>-format<run>.md` (`.claude/workflows/close-out.js`), not
// beside the bundle.
const CLOSE_OUT: &str = "l7r-close-out";

// Whether a file of the close-out's replies ([`CLOSE_OUT`]) is a process-format reply passing for `id`: its count line names the
// ident with no finding and no rule is ruled BROKEN, or its new-ground findings' fix stands ([`new_ground_stands`]). A round
// arbiter's ruling saved there names no ident, so it is none here; a ruling counts beside its bundle under `l7r-process-format/`.
fn closed_out(o: &Of, id: &str) -> bool {
    std::fs::read_dir(o.common.join(CLOSE_OUT))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| std::fs::read_to_string(e.path()).ok())
        .filter(|text| serde_json::from_str::<serde_json::Value>(text).is_err())
        .any(|text| passes(&text, id) || new_ground_stands(o, &text, id))
}

// Whether `text` is a process-format reply on `id` that the stopping rule ends by `new_ground_fixed` with its fix standing: a third
// run or later on the ident's newest bundle, every finding new ground (`l7r_gate_plan_procedure::procedure::new_ground_run`, the class `make
// procedure-close` passes), and each finding's file changed at the tree's base by a commit authored after that bundle was written.
// That ending has no further run, so no 0-finding reply is ever written for it. The author's time is read, which a cherry-pick or a
// merge keeps, so an earlier round's fix filed late is none. A commit is held to its file, never to the words found: a fix that
// adds a missing bullet leaves them standing.
fn new_ground_stands(o: &Of, text: &str, id: &str) -> bool {
    let Some((run, files)) =
        l7r_gate_plan_procedure::procedure::new_ground_run(o.common, o.projects, id, text)
    else {
        return false;
    };
    let Some(bundled) = run_seconds(&run) else {
        return false;
    };
    let base = if o.staged { STAGING } else { "HEAD" };
    files.iter().all(|file| {
        let args = ["log", "--format=%aI", base, "--", file];
        crate::git_out(o.clone, &args).is_ok_and(|out| {
            String::from_utf8_lossy(&out.stdout)
                .lines()
                .filter_map(iso_seconds)
                .any(|at| at > bundled)
        })
    })
}

// A run directory's UTC time, `20261218T130415Z`, as epoch seconds; None where its name is none.
fn run_seconds(run: &str) -> Option<f64> {
    let part = |from: usize, to: usize| run.get(from..to);
    iso_seconds(&format!(
        "{}-{}-{}T{}:{}:{}+00:00",
        part(0, 4)?,
        part(4, 6)?,
        part(6, 8)?,
        part(9, 11)?,
        part(11, 13)?,
        part(13, 15)?
    ))
}

// Whether the saved verdict `text` passes for `id`: a round arbiter's ruling, or the agent's reply counting no finding and
// ruling no rule BROKEN.
fn passes(text: &str, id: &str) -> bool {
    if serde_json::from_str::<serde_json::Value>(text)
        .is_ok_and(|v| RULINGS.iter().any(|r| v["ruling"] == *r))
    {
        return true;
    }
    let mut lines = text.lines().map(str::trim);
    let zero = format!("process-format: {id} - 0 finding(s)");
    lines.clone().any(|l| l == zero) && !lines.any(|l| l.ends_with(": BROKEN"))
}

// `count` of `word`, its plural an `s` past one.
fn counted(count: usize, word: &str) -> String {
    if count == 1 {
        format!("1 {word}")
    } else {
        format!("{count} {word}s")
    }
}

// A BATCH'S FIX-UP OF TAGGED TASKS: one line a procedure with a file that any of the batch's `tasks` (`<feature>:<task>` or this
// feature's bare id, their lines read at the tree's base) runs - `PROCEDURE <name>: <tasks>.` - so its builder fixes those tasks'
// reds by the file's checklist; none where no task runs one. What the line asks is said once in `common.md`'s THE PROCEDURE, since
// the fix-up's block is near its 2,000 characters. No opening check runs: a fix-up mends the batch's reds in the files its tasks
// already changed, so it declares no scope of its own, and refusing it would stall the batch the lane owes; the procedures'
// close-outs stay the session's. Its block already asks none of the steps a procedure replaces.
// PROCESS: PROCEDURE_BY_TASK_KIND.opening_check_first
pub(super) fn fixup_line(clone: &Path, staged: bool, key: &str, tasks: &[String]) -> String {
    let mut runs: Vec<(String, Vec<String>)> = Vec::new();
    for t in tasks {
        let (f, id) = l7r_base::names::own(key, t.as_str());
        let Ok((_, text)) = super::spec_of(clone, f, false, staged) else {
            continue;
        };
        let line = super::task_line(&text, id).unwrap_or_default();
        let Some(Ok(name)) = procedure::of(&line) else {
            continue;
        };
        if text_at(clone, staged, &format!("{}/{name}.md", procedure::DIR)).is_none() {
            continue;
        }
        match runs.iter_mut().find(|(n, _)| *n == name) {
            Some((_, ts)) => ts.push(t.clone()),
            None => runs.push((name, vec![t.clone()])),
        }
    }
    runs.iter().fold(String::new(), |mut out, (name, ts)| {
        let _ = writeln!(out, "PROCEDURE {name}: {}.", ts.join(","));
        out
    })
}
