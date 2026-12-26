// THE PROCEDURE TAG: `PROCEDURE=<name>` (`TASK_PROCEDURE`), written on the line as `[procedure: <name>]` after its leading tags, names the
// procedure that the task's builder runs in place of the default. A name is accepted where it has a procedure file, or is one of the
// known kinds with none yet, whose task runs the default. A name with neither, or one given beside a title that carries its own tag, is
// refused and nothing is written; a title's own tag is held to the same names.
//
// A CONVERSION'S IDENT IS CHECKED AT FILING. The opening check of `process-decision-conversion` asks that the line name one ident in
// backticks, and the brief would refuse one that does not, long after its filer has gone. So the brief's own reading
// (`builder_brief::procedure::backticked`) is asked here. A line with one ident in backticks that has its `docs/process/<IDENT>/`
// directory is kept as given. Where none is in backticks and one bare ident has such a directory, that one is put in backticks, which
// is said on stderr. Any other line is refused with what it needs. A bare ident is searched for outside code spans alone, since a
// span's text is a command's.

use std::fmt::Write as _;
use std::path::Path;

use l7r_records::procedure::{find, of, tagged, OPEN};
use l7r_text::py_text::strip;

use crate::builder_brief::procedure::{apply_is_no_task, backticked, ident, APPLY, CONVERSION};
use crate::tick::Env;
use crate::{reply, Reply};

fn refusal(why: &str) -> Reply {
    reply(
        String::new(),
        format!("task-add: refused, nothing written - {why}\n"),
        2,
    )
}

// `title` with its procedure tag, the names read under the tree `root`, and the note that a conversion's ident was put in backticks.
// PROCESS: PROCEDURE_BY_TASK_KIND.own_procedure_named
pub(super) fn written(title: &str, root: &Path, env: Env) -> Result<(String, String), Reply> {
    let given = env("TASK_PROCEDURE")
        .map(|w| strip(&w).to_owned())
        .unwrap_or_default();
    let line = if given.is_empty() {
        if let Some(Err(why)) = of(title).map(|t| t.and_then(|name| find(root, &name))) {
            return Err(refusal(&format!("the title's procedure tag: {why}")));
        }
        title.to_owned()
    } else {
        if title.contains(OPEN) {
            return Err(refusal(&format!(
                "PROCEDURE= given, and the title carries its own {OPEN}...]: give one"
            )));
        }
        if let Err(why) = find(root, &given) {
            return Err(refusal(&format!("PROCEDURE=: {why}")));
        }
        tagged(title, &given)
    };
    match of(&line) {
        // the apply step is run by the close-out cycle on a format verdict and is never a task
        Some(Ok(name)) if name == APPLY => Err(refusal(&format!(
            "{}; file a fix the step sets aside without the tag",
            apply_is_no_task()
        ))),
        Some(Ok(name)) if name == CONVERSION => idented(&line, root).map_err(|why| {
            refusal(&format!(
                "procedure {CONVERSION}'s opening check: its line {why}"
            ))
        }),
        _ => Ok((line, String::new())),
    }
}

// `title` with the tag of the procedure it gives, where [`written`] refused it: what its procedure frees it from is then not asked of it.
pub(super) fn stand_in(title: &str, env: Env) -> String {
    let given = env("TASK_PROCEDURE").unwrap_or_default();
    let given = strip(&given);
    if given.is_empty() || title.contains(OPEN) {
        title.to_owned()
    } else {
        tagged(title, given)
    }
}

// A conversion's `line` naming its one ident in backticks, with the note where a bare one was put in them; or what the line lacks.
// PROCESS: PROCEDURE_BY_TASK_KIND.ident_held_at_filing
fn idented(line: &str, root: &Path) -> Result<(String, String), String> {
    let dir = |id: &str| root.join("docs/process").join(id).is_dir();
    match backticked(line)[..] {
        [id] if dir(id) => return Ok((line.to_owned(), String::new())),
        [id] => return Err(format!("names `{id}`, but docs/process/{id}/ is no directory at the tree's root: name the decision it converts")),
        [] => {}
        ref ids => {
            let named: Vec<String> = ids.iter().map(|i| format!("`{i}`")).collect();
            return Err(format!(
                "names {} idents in backticks ({}), not exactly one: name the one decision it converts",
                ids.len(),
                named.join(", ")
            ));
        }
    }
    let mut bare: Vec<&str> = outside(line)
        .flat_map(|seg| seg.split(|c: char| !word_char(c)))
        .filter(|w| ident(w) && dir(w))
        .collect();
    bare.sort_unstable();
    bare.dedup();
    match bare[..] {
        [] => Err("names no ident of a docs/process/<IDENT>/ directory: name the decision it converts in backticks, as `IDENT`".to_owned()),
        [id] => Ok((
            wrapped(line, id),
            format!("task-add: `{id}` put in backticks - the conversion's opening check (make builder-brief) reads the one ident its line names in backticks\n"),
        )),
        ref ids => Err(format!(
            "names {} idents of docs/process/ directories ({}), none in backticks: name the one decision it converts in backticks",
            ids.len(),
            ids.join(", ")
        )),
    }
}

// The parts of `line` outside its code spans.
fn outside(line: &str) -> impl Iterator<Item = &str> {
    line.split('`').step_by(2)
}

fn word_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

// `line` with each whole word `id` outside its code spans put in backticks.
fn wrapped(line: &str, id: &str) -> String {
    let mut out = String::new();
    for (i, seg) in line.split('`').enumerate() {
        if i > 0 {
            out.push('`');
        }
        if i % 2 == 1 {
            out.push_str(seg);
            continue;
        }
        let mut word = String::new();
        for c in seg.chars().map(Some).chain([None]) {
            if let Some(c) = c.filter(|c| word_char(*c)) {
                word.push(c);
                continue;
            }
            if word == id {
                out.push('`');
                out.push_str(&word);
                out.push('`');
            } else {
                out.push_str(&word);
            }
            word.clear();
            out.extend(c);
        }
    }
    out
}

// The directory of the ident that a conversion's `line` names, none for any other task: what its queue entry names, or its own file's
// `touches`.
// PROCESS: PROCEDURE_BY_TASK_KIND.queued_at_filing
pub(super) fn touched(line: &str) -> Option<String> {
    let conversion = matches!(of(line), Some(Ok(name)) if name == CONVERSION);
    match &backticked(line)[..] {
        [id] if conversion => Some(format!("docs/process/{id}")),
        _ => None,
    }
}

// A CONVERSION IS QUEUED AS IT IS FILED: `said`, a kept filing of box `tid` with `line`, with the conversion's queue entry written by
// `make queue-add`'s own code. The entry names the ident's directory alone. The files that cite the ident are left for the brief to
// list, since a list made here is stale by then and would hold the conversion behind every task that touches one of them. Only the
// queue in the coordinator's tree is read, so from any other tree the entry is not written, and the command that writes it is said.
//
// The text put into the queue goes into `wrote`, so that the coordinator's commit of the box takes it too: left uncommitted, it would
// keep that tree from taking `staging`'s changes. `waits` (`make task-add WAITS=`) is the entry's `waits=`.
// PROCESS: PROCEDURE_BY_TASK_KIND.queued_at_filing
pub(super) fn queued(
    (root, d, feature): (&Path, &Path, &str),
    (tid, waits): (&str, &str),
    line: &str,
    (mut said, wrote): (Reply, &mut super::wrote::Wrote),
) -> Reply {
    let (Some(dir), 0) = (touched(line), said.code) else {
        // a filing that queues nothing says that its `WAITS=` went unused, and how to queue the task waiting
        if said.code == 0 && !waits.trim().is_empty() {
            let _ = writeln!(said.stderr, "task-add: WAITS={waits} unused - {tid} is no conversion, the one filing task-add queues: make queue-add F={feature} T={tid} KIND=<kind> WAITS=\"{waits}\" queues it waiting");
        }
        return said;
    };
    let args: Vec<String> = [tid, feature, "fix", "", "", "", &dir, waits, "", ""]
        .map(str::to_owned)
        .into();
    let queue = d.join(l7r_text::names::QUEUE_FILE);
    let before = std::fs::read_to_string(&queue).unwrap_or_default();
    let r = crate::builder_queue::run("queue-add", &args, root, "", 0);
    let after = std::fs::read_to_string(&queue).unwrap_or_default();
    if after != before {
        let put = after.strip_prefix(before.as_str()).unwrap_or(&after);
        wrote.inserted.push((queue, put.to_owned()));
    }
    if r.code == 0 {
        let _ = write!(said.stdout, "task-add: {tid} queued - {}", r.stdout);
    } else {
        let why = r.stderr.lines().next().unwrap_or_default();
        let _ = writeln!(said.stderr, "task-add: {tid} not queued - {why}\n  make queue-add F={feature} T={tid} KIND=fix FILES=\"{dir}\"{}", if waits.trim().is_empty() { String::new() } else { format!(" WAITS=\"{waits}\"") });
    }
    said
}
