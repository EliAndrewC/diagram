// The list of a builder's steps: its rows, and what is wrong with them against what the tree runs and what `develop` holds.

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::{json, Value};

use super::ran::{Pointed, Ran, Told};
use super::LIST;

// How far a file a builder reads may grow past its row before the growth is weighed as a step is: a rule added in prose names no
// command, and the length is what shows it.
// PROCESS: BUILDER_STEP_WEIGHED.row_judged
// PROCESS: GUESS
const GROWN: u64 = 1_000;

// How many letters the source of a file written for builders may gain past its row: such a file is short, and one ask of all who are sent
// it was about this long (529 T01's, 2026-12-26).
// PROCESS: BUILDER_STEP_WEIGHED.row_judged
// PROCESS: GUESS
const ASKED: u64 = 200;

// What every row says, each in words.
const SAID: [&str; 6] = ["does", "catches", "seen", "measured", "later", "approved"];

// Whether a builder waits on the step, does other work beside it, or nobody has measured which. Time is a reason against a step only
// where a builder waits, so the two kinds are never added together.
// PROCESS: BUILDER_STEP_WEIGHED.waits_apart
const WAITED: [&str; 3] = ["blocking", "parallel", "not measured"];

// The rows, in the file's order.
//
// # Errors
//
// A file that is missing or is no list of objects each naming its `step`.
pub(super) fn read(root: &Path) -> Result<Vec<Value>, String> {
    let text = std::fs::read_to_string(l7r_text::settings_dir::at(root, LIST))
        .map_err(|e| format!("check-builder-steps: {LIST}: {e}\n"))?;
    parsed(&text).ok_or_else(|| {
        format!("check-builder-steps: {LIST} is not {{\"steps\": [{{\"step\": \"...\"}}, ...]}}\n")
    })
}

pub(super) fn parsed(text: &str) -> Option<Vec<Value>> {
    let whole: Value = serde_json::from_str(text).ok()?;
    let rows = whole["steps"].as_array()?.clone();
    rows.iter().all(|r| r["step"].is_string()).then_some(rows)
}

pub(super) fn name(row: &Value) -> &str {
    row["step"].as_str().unwrap_or_default()
}

// A step the GM has had taken out.
pub(super) fn out(row: &Value) -> bool {
    row["state"] == "out"
}

pub(super) fn waited(row: &Value) -> &str {
    row["waited"].as_str().unwrap_or_default()
}

// A step that runs beside a builder's other work.
pub(super) fn beside(row: &Value) -> bool {
    waited(row) == "parallel"
}

// The gigabyte-minutes a day its row states: the memory of the builders' trees while the step ran.
pub(super) fn memory_stated(row: &Value) -> f64 {
    row["gb_min_day"].as_f64().unwrap_or_default()
}

pub(super) fn minutes(row: &Value) -> f64 {
    row["minutes_day"].as_f64().unwrap_or_default()
}

// The runs its stated minutes were counted over; 0 where it says none.
pub(super) fn runs(row: &Value) -> f64 {
    row["runs_day"].as_f64().unwrap_or_default()
}

// Whether `r` states more minutes a run than `before` did, where both say over how many runs.
fn dearer_a_run(r: &Value, before: &Value) -> bool {
    let both = runs(r) > 0.0 && runs(before) > 0.0;
    both && minutes(r) / runs(r) > minutes(before) / runs(before)
}

pub(super) fn words(row: &Value, field: &str) -> BTreeSet<String> {
    let each = row[field].as_array().into_iter().flatten();
    each.filter_map(Value::as_str).map(str::to_owned).collect()
}

// The commands the files a builder follows name, but for the two whose own steps are listed.
pub(super) fn commands(rows: &[Value]) -> BTreeSet<String> {
    let all = rows.iter().flat_map(|r| words(r, "commands"));
    all.filter(|c| !l7r_lane_facts::call_time::MAKES.contains(&c.as_str()))
        .collect()
}

// What a step is known by: a file a builder reads by its own name, whatever folder holds it, so that a file moved with its text is no new
// step. A moved file's row may name the old place or the new: promotion asks `develop`'s tools of a tree whose files have moved, and
// they would take a row naming the new place for a step nobody has judged (check-4134, 2026-12-26).
// PROCESS: BUILDER_STEP_WEIGHED.row_judged
fn known(step: &str) -> &str {
    match step.strip_prefix("read: ") {
        Some(path) => path.rsplit('/').next().unwrap_or(path),
        None => step,
    }
}

pub(super) fn row<'a>(rows: &'a [Value], step: &str) -> Option<&'a Value> {
    rows.iter().find(|r| known(name(r)) == known(step))
}

// The listed steps that nothing runs any more, whose rows are to be taken out. A step the GM had taken out keeps its row, and one marked
// `logged_only` is known by the log's lines alone, so neither is among them.
pub(super) fn idle(rows: &[Value], ran: &Ran) -> Vec<String> {
    let logged = |r: &Value| r["logged_only"] == true;
    let told: BTreeSet<&str> = ran.told.keys().map(|k| known(k)).collect();
    let gone = |r: &&Value| {
        !out(r) && !logged(r) && !ran.steps.contains(name(r)) && !told.contains(known(name(r)))
    };
    rows.iter()
        .filter(gone)
        .map(|r| name(r).to_owned())
        .collect()
}

// The answers a verdict was given on: a changed answer is a verdict not given. The task that goes on with a step is no answer.
pub(super) fn key(row: &Value) -> String {
    let mut asked = row.clone();
    if let Some(fields) = asked.as_object_mut() {
        fields.shift_remove("judged");
        fields.shift_remove("task");
    }
    l7r_gate_core::record::units::digest(&[&asked.to_string()])
}

// What a page tells past its row: the commands the row lacks, and the bytes it states where the page has outgrown them.
fn past<'a>(r: &Value, told: &'a Told) -> (Vec<&'a str>, Option<u64>) {
    let listed = words(r, "commands");
    let all = told.commands.iter().map(String::as_str);
    let stated = r["bytes"].as_u64().unwrap_or_default();
    let outgrown = told.bytes.unwrap_or_default() > stated + GROWN;
    (
        all.filter(|c| !listed.contains(*c)).collect(),
        outgrown.then_some(stated),
    )
}

// What one change took a page every builder reads past its row by, or that it added one with no row, `was` the page before it: none where it added neither a byte nor a
// command, so that a builder is told of nothing another left.
// PROCESS: BUILDER_STEP_WEIGHED.own_page_told
pub(super) fn told_of(rows: &[Value], page: &str, was: &Told, now: &Told) -> Option<String> {
    let Some(r) = row(rows, &format!("read: {page}")) else {
        // one that stood without a row is another's
        return (was.bytes == Some(0)).then(|| {
            format!("md-size: note - {page} is a new page every builder reads, with no row in {LIST}, and promotion files a task for it: take it out, or have its row judged\n")
        });
    };
    let (new, stated) = past(r, now);
    let new: Vec<&str> = new
        .into_iter()
        .filter(|c| !was.commands.contains(*c))
        .collect();
    let mut said = Vec::new();
    if let Some(stated) = stated.filter(|_| now.bytes > was.bytes) {
        let over = now.bytes.unwrap_or_default() - stated - GROWN;
        said.push(format!("cut {over} bytes"));
    }
    if !new.is_empty() {
        said.push(format!("name no `make {}`", new.join("`, `make ")));
    }
    (!said.is_empty()).then(|| {
        format!(
            "md-size: note - {page} asks more of every builder than its row in {LIST} says, and promotion files a task for it: {}, or have the row judged\n",
            said.join(", and ")
        )
    })
}

// What one change asks anew of every builder with no row for it, `new` being what it adds to the two commands and to the brief: none
// where the rows cover it all.
// PROCESS: BUILDER_STEP_WEIGHED.own_page_told
pub(super) fn told_anew(rows: &[Value], new: &Ran) -> Option<String> {
    let mut said: Vec<String> = Vec::new();
    for step in &new.steps {
        match row(rows, step) {
            None => said.push(format!("{step:?} has no row")),
            Some(r) if out(r) => said.push(format!("{step:?} was taken out on the GM's word")),
            Some(_) => {}
        }
    }
    for (step, told) in &new.told {
        let Some(r) = row(rows, step) else { continue };
        let named = past(r, told).0.into_iter();
        said.extend(named.map(|c| format!("the {step} names `make {c}`, which its row lacks")));
        said.extend(pointed(r, told));
    }
    (!said.is_empty()).then(|| {
        format!(
            "md-size: note - this change asks more of every builder than {LIST} says, and promotion files a task for it, or refuses a step taken out: {}. Take each out, or have its row judged: docs/process/builder-step-checklist.md\n",
            said.join("; ")
        )
    })
}

// What is wrong with each file `told` points a builder to: one its row's `points_to` lacks, or one grown past what stands there.
// PROCESS: BUILDER_STEP_WEIGHED.row_judged
fn pointed(r: &Value, told: &Told) -> Vec<String> {
    let mut found = Vec::new();
    for (file, now) in &told.points {
        let (size, grows, unit) = match now {
            Pointed::Document(n) => (*n, GROWN, "bytes"),
            Pointed::Written(n) => (*n, ASKED, "letters"),
        };
        let step = name(r);
        match r["points_to"][file].as_u64() {
            None => found.push(format!("{step:?} sends builders to a file its row's points_to lacks, {file:?} ({size} {unit}): what it asks is a step, whether or not it names a command")),
            Some(stated) if size > stated + grows => found.push(format!("{step:?} sends builders to {file:?}, now {size} {unit}, and its row says {stated}: they read what was added")),
            Some(_) => {}
        }
    }
    found
}

// Whether `r` points builders to a file `before` did not, or to a longer one. A row from before the field was says nothing of either.
fn points_further(r: &Value, before: &Value) -> bool {
    let now = r["points_to"].as_object().into_iter().flatten();
    before["points_to"].as_object().is_some_and(|was| {
        now.into_iter()
            .any(|(f, n)| n.as_u64() > was.get(f).and_then(Value::as_u64))
    })
}

// What is wrong with the list and the steps, each with what mends it.
#[derive(Default)]
pub(super) struct Found {
    // What stops promotion: a step the GM had taken out.
    // PROCESS: BUILDER_STEP_WEIGHED.asked_at_promotion
    pub(super) holds: Vec<String>,
    // What stops nobody and is filed as a task: the step, and what is wrong.
    // PROCESS: RED_CHARGED_TO_ITS_CAUSE.no_test_red_filed
    pub(super) filed: Vec<(String, String)>,
    // What asks nothing: a row whose verdict comes by itself.
    pub(super) noted: Vec<String>,
}

impl Found {
    fn file(&mut self, step: &str, what: String) {
        self.filed.push((step.to_owned(), what));
    }
}

// Every problem, and what is noted. `moves` gives the lane's word of the readers, asked only where a row wants one.
pub(super) fn problems(
    root: &Path,
    rows: &[Value],
    ran: &Ran,
    moves: &dyn Fn() -> Vec<Value>,
) -> Found {
    let mut found = Found::default();
    let mut seen = BTreeSet::new();
    for r in rows {
        if let Some(what) = unwhole(r) {
            found.file(name(r), what);
        }
        if !seen.insert(known(name(r))) {
            found.file(name(r), format!("{:?} has two rows", name(r)));
        }
    }
    asked_of(rows, ran, &mut found);
    let base =
        l7r_gate_core::record::repo::git_out(root, &["merge-base", "HEAD", "refs/heads/develop"]);
    let before =
        l7r_gate_core::record::repo::git_show(root, base.trim(), LIST).and_then(|t| parsed(&t));
    // with no list at the base there is nothing a row was added to
    if let Some(before) = before {
        verdicts(root, rows, &before, moves, &mut found);
        for r in rows {
            if let Some(what) = super::should::problem(root, r, row(&before, name(r))) {
                found.file(name(r), what);
            }
        }
    }
    found
}

// What the steps of the tree, `ran`, ask of builders past the `rows`.
fn asked_of(rows: &[Value], ran: &Ran, found: &mut Found) {
    for step in ran.steps.iter().chain(ran.told.keys()) {
        match row(rows, step) {
            None => found.file(step, format!("{step:?} is a step every builder pays for and has no row: take it out, or answer the checklist in a row of its own and have it judged (make builder-step-judged)")),
            Some(r) if out(r) => found.holds.push(format!("{step:?} runs again, and the GM had it taken out ({}): take it out, or give the row his new words", r["approved"].as_str().unwrap_or_default())),
            Some(_) => {}
        }
    }
    // one row speaks for one file: a second of its name is read on top of it
    let mut read = BTreeSet::new();
    for step in ran.told.keys().filter(|step| !read.insert(known(step))) {
        found.file(step, format!("{step:?} is a second file of its name that builders read, and one row cannot speak for both: give it a name of its own, and a row"));
    }
    for (step, told) in &ran.told {
        let Some(r) = row(rows, step) else { continue };
        for what in pointed(r, told) {
            found.file(step, what);
        }
        let (new, stated) = past(r, told);
        if !new.is_empty() {
            let new = new.join(", make ");
            found.file(
                step,
                format!(
                    "{step:?} tells every builder of make {new}, which its row's commands lack"
                ),
            );
        }
        if let Some(stated) = stated {
            let bytes = told.bytes.unwrap_or_default();
            found.file(step, format!("{step:?} is {bytes} bytes, and its row says {stated}: every builder reads what was added"));
        }
    }
}

// What the figures, the readers and the GM's word say of the `rows` that ask more than those of `before`. His word alone holds promotion: one
// reading of a row is one opinion, and a refused step is taken out by a task of its own.
// PROCESS: BUILDER_STEP_WEIGHED.asked_at_promotion
fn verdicts(
    root: &Path,
    rows: &[Value],
    before: &[Value],
    moves: &dyn Fn() -> Vec<Value>,
    found: &mut Found,
) {
    let read = |f: &str| std::fs::read_to_string(root.join(f)).ok();
    let more = |r: &&Value| asks_more(r, row(before, name(r)));
    let more: Vec<&Value> = rows.iter().filter(more).collect();
    let asked = if more.is_empty() { Vec::new() } else { moves() };
    for r in more {
        let was = row(before, name(r));
        let what = if let Some(refused) = refused(r, was) {
            refused
        } else if owes_a_reader(r, was) {
            // figures that do not pay are filed with no reader's word
            if let Some(poor) = super::worth::refusal(r, &read) {
                found.file(name(r), poor);
                continue;
            }
            unjudged(r)
        } else {
            continue;
        };
        match super::readers::said(&asked, r) {
            Some(note) => found.noted.push(note),
            None => found.file(name(r), what),
        }
    }
    let gone = before.iter().filter(|b| out(b));
    found
        .holds
        .extend(gone.filter_map(|b| back(name(b), row(rows, name(b)))));
}

// What a row does not say of all it must. A refused row put back to older words lands here too, where those words lack what is asked since.
// PROCESS: BUILDER_STEP_WEIGHED.row_judged
fn unwhole(r: &Value) -> Option<String> {
    let blank = |f: &str| r[f].as_str().is_none_or(|t| t.trim().is_empty());
    let mut lacks: Vec<&str> = SAID.into_iter().filter(|f| blank(f)).collect();
    if !r["minutes_day"].is_number() {
        lacks.push("minutes_day (a number)");
    }
    if !r["gb_min_day"].is_number() {
        lacks.push("gb_min_day (a number)");
    }
    // without them the day's telling could only compare sums, and a busier day would be told of every day
    let logs = !words(r, "logged").is_empty() && minutes(r) > 0.0;
    if logs && !out(r) && runs(r) <= 0.0 {
        lacks.push(
            "runs_day (the runs its minutes_day were counted over, by its first name in logged)",
        );
    }
    if !WAITED.contains(&waited(r)) {
        lacks.push("waited (blocking, parallel or not measured)");
    }
    if beside(r) && blank("shown") {
        lacks.push("shown (what in the logs shows that it runs beside the builder's other work)");
    }
    (!lacks.is_empty()).then(|| format!("{:?} does not say its {}", name(r), lacks.join(", ")))
}

// Whether `r` is a row added or brought back since `before`, one that now asks more of a builder, or one whose `waited` changed.
fn asks_more(r: &Value, before: Option<&Value>) -> bool {
    let more = before.is_none_or(|b| {
        let grown = !words(r, "commands").is_subset(&words(b, "commands"));
        out(b)
            || grown
            || points_further(r, b)
            || r["bytes"].as_u64() > b["bytes"].as_u64()
            || minutes(r) > minutes(b)
            || dearer_a_run(r, b)
            || memory_stated(r) > memory_stated(b)
            || waited(r) != waited(b)
            || r["faults"] != b["faults"]
            || super::should::raised(r, b)
    });
    more && !out(r)
}

// Whether `r` asks more than `before` did with no reader's verdict on the answers it holds. A refusal stands whatever its row says since.
pub(super) fn owes_a_reader(r: &Value, before: Option<&Value>) -> bool {
    let judged = &r["judged"];
    let stands = judged["verdict"] == "adopt" && judged["key"] == key(r).as_str();
    asks_more(r, before) && judged["verdict"] != "refuse" && !stands
}

// The refusal of a row that asks more than `before` did and that its reader refused.
fn refused(r: &Value, before: Option<&Value>) -> Option<String> {
    let judged = &r["judged"];
    (asks_more(r, before) && judged["verdict"] == "refuse").then(|| {
        format!(
            "{:?} was refused by its reader ({}): take the step out",
            name(r),
            judged["by"].as_str().unwrap_or_default()
        )
    })
}

// A line for each of `rows` that promotion will file so, or for its figures, against those of `before`.
// PROCESS: BUILDER_STEP_WEIGHED.own_page_told
pub(super) fn told_refused(
    rows: &[Value],
    before: &[Value],
    read: &dyn Fn(&str) -> Option<String>,
) -> Vec<String> {
    let owes = |r: &&Value| owes_a_reader(r, row(before, name(r)));
    let poor = rows.iter().filter(owes);
    let poor = poor.filter_map(|r| super::worth::refusal(r, read));
    let poor = poor.map(|what| format!("md-size: note - {what}. Promotion files a task for it\n"));
    let now = rows
        .iter()
        .filter(|r| refused(r, row(before, name(r))).is_some());
    now.map(|r| {
        format!(
            "md-size: note - {:?} was refused by its reader, and its row in {LIST} now asks more than it did, of which promotion files a task: take the step out, or have the row name no command, byte or minute it did not\n",
            name(r)
        )
    })
    .chain(poor)
    .collect()
}

// What is said of a row that wants a reader and that nobody was asked of.
fn unjudged(r: &Value) -> String {
    format!("{:?} is new or asks more than it did, and no reader has adopted the answers its row holds, nor was one asked: the coordinating session dispatches builder-step-check on it, then make builder-step-judged STEP={:?} VERDICT=adopt|refuse BY=<the reader>", name(r), name(r))
}

// PROCESS: BUILDER_STEP_WEIGHED.taken_out_stays_out
// A step taken out on the GM's word, back with none of his.
fn back(step: &str, now: Option<&Value>) -> Option<String> {
    let his = l7r_text::regex::build(r#"(?i)the GM,? 20\d\d-\d\d-\d\d.*".+""#)
        .expect("a pattern of this file");
    let returned = now.map_or("", |r| r["returned"].as_str().unwrap_or_default());
    let stands = now.is_some_and(out) || his.is_match(returned).unwrap_or(false);
    (!stands).then(|| format!("{step:?} was taken out on the GM's word and its row no longer says so: put the row back, or give it \"returned\" with his words, dated (the GM 2026-01-31: \"...\")"))
}

// A reader's verdict written on its row in the tree `root`.
//
// # Errors
//
// A list that cannot be read or written, or a step it lacks.
pub(super) fn judge(
    root: &Path,
    step: &str,
    verdict: &str,
    by: &str,
    on: &str,
) -> Result<String, String> {
    let mut rows = read(root)?;
    if !mark(&mut rows, step, (verdict, by, on)) {
        return Err(format!(
            "check-builder-steps: {step:?} has no row in {LIST}\n"
        ));
    }
    std::fs::write(l7r_text::settings_dir::at(root, LIST), written(&rows))
        .map_err(|e| format!("check-builder-steps: {LIST}: {e}\n"))?;
    Ok(format!(
        "check-builder-steps: {step:?} - {verdict}, by {by}\n"
    ))
}

// `verdict` by `by` on the day `on`, put on the row of `step` for the answers it holds; false where no row is `step`'s.
pub(super) fn mark(rows: &mut [Value], step: &str, (verdict, by, on): (&str, &str, &str)) -> bool {
    let Some(r) = rows.iter_mut().find(|r| name(r) == step) else {
        return false;
    };
    let on_what = key(r);
    r["judged"] = json!({"verdict": verdict, "by": by, "on": on, "key": on_what});
    true
}

// The list's file of `rows`.
pub(super) fn written(rows: &[Value]) -> String {
    serde_json::to_string_pretty(&json!({ "steps": rows })).unwrap_or_default() + "\n"
}
