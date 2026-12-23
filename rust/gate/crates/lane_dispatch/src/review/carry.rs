// A tier review's CARRIED FINDINGS filed as tasks (464 T64, T124, T126; 468 T106, T117, T152, T165; split out of `review.rs` by
// 477 T06 at the 1,000-line bar): the `fixed` and `record` arms' filing - each carried finding's feature (`home`, the answered
// findings' one feature through [`super::follow_ups::filed_into`], else [`HOME`]), its title, `make task-add`'s own code
// ([`file_task`]), the filing deferred in the tier review's log and committed alone on the tree's HEAD ([`super::own`]).

use std::fmt::Write as _;
use std::path::Path;

use l7r_gate_reviews::reviews::tier_review::{self, Change, Class};

use super::{commits, follow_ups, own, shown, HOME};

// A carried finding filed as a task (464 T64): the tree it is filed in, `feature`, the task's `title` and its FOLLOW parents (477
// T344: the tasks of the commit it is on, which a `make pool-run FOLLOW=1` list takes as a listed task's follow-up); the id it was filed
// under and the text it wrote ([`Filed`]), or why not with what its archive step moved all the same ([`Refused`], 484 T64).
pub type FileTask<'a> = &'a dyn Fn(&Path, &str, &str, &[String]) -> Result<Filed, Refused>;

// A filing refused (484 T64; lane-348's tier review, finding f418): the reply's words, and each record its archive step moved
// before the refusal - the step's own work, kept by `task_add::cli_wrote` on a refusal too, which [`own`] commits as a kept
// filing's moves are; dropped, they stayed uncommitted in the coordinator's tree.
#[derive(Debug)]
pub struct Refused {
    pub(crate) why: String,
    pub(crate) moved: Vec<l7r_gate_task_add::task_add::wrote::Moved>,
}

impl From<&str> for Refused {
    // A refusal whose archive step moved nothing.
    fn from(why: &str) -> Self {
        Self {
            why: why.to_owned(),
            moved: Vec::new(),
        }
    }
}

// A filing's id and each file it wrote with the exact text it put there, and each record its archive step moved (484 T62), which
// [`own`] commits alone (477 T132).
#[derive(Debug)]
pub struct Filed {
    pub(crate) id: String,
    pub(crate) wrote: l7r_gate_task_add::task_add::wrote::Wrote,
}

// `make task-add F=<feature> TITLE=<title>`'s own code run in `tree` (the session's clone, where `make tier-review` runs): the id
// its reply names and the text it wrote, or the reply's words where it filed nothing, with what its archive step moved.
pub(super) fn file_task(
    tree: &Path,
    feature: &str,
    title: &str,
    parents: &[String],
) -> Result<Filed, Refused> {
    let title = kinded(tree, title);
    let (said, wrote) =
        l7r_gate_task_add::task_add::cli_wrote_by(&[feature.to_owned()], tree, &title, parents);
    filing_of(&said, wrote)
}

// A carried finding's title with its kind tag (477 T343, its plan review: a finding filed untagged counts as no kind once it
// lands): `l7r_gate_core::change_kind::carried`'s, a local fix in the domain of the change it names, written after its leading
// tags; a title already tagged kept as it is.
pub(super) fn kinded(tree: &Path, title: &str) -> String {
    use l7r_gate_core::change_kind::{carried, of, tagged};
    if of(title).is_some() {
        return title.to_owned();
    }
    tagged(title, &carried(tree, title))
}

// The FOLLOW parents of the finding its log line `l` records (477 T344): the tasks of the commit it is on, `<feature key> T<n>` -
// a finding carried from a listed task's commit joins a `make pool-run FOLLOW=1` list as that task's follow-up.
fn parents_of(l: &serde_json::Value) -> Vec<String> {
    let feature = l["feature"].as_str().unwrap_or_default();
    let key: String = feature.chars().take_while(char::is_ascii_digit).collect();
    l["tasks"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(serde_json::Value::as_str)
        .filter(|_| !key.is_empty())
        .map(|t| format!("{key} {t}"))
        .collect()
}

// A `task-add` reply read as a filing: the id it names with the text it `wrote`, or the reply's words where it names none, with
// the records `wrote` says its archive step moved (484 T64).
pub(super) fn filing_of(
    said: &l7r_gate_core::Reply,
    wrote: l7r_gate_task_add::task_add::wrote::Wrote,
) -> Result<Filed, Refused> {
    match filed_id(&said.stdout) {
        Some(id) => Ok(Filed { id, wrote }),
        None => Err(Refused {
            why: format!("{}{}", said.stdout, said.stderr).trim().to_owned(),
            moved: wrote.moved,
        }),
    }
}

// The id a `task-add` reply says it filed (`task-add: T<n> filed in ...`).
pub(super) fn filed_id(stdout: &str) -> Option<String> {
    stdout.lines().find_map(|l| {
        let (id, _) = l.strip_prefix("task-add: ")?.split_once(" filed in ")?;
        Some(id.to_owned())
    })
}

// The feature a carried finding of `batch` is filed under: the one feature the findings `answered` name in `log`, each read
// through [`follow_ups::filed_into`] first (477 T06: a 468 and 470 mix is 477 alone), else [`HOME`].
pub(super) fn home(log: &[serde_json::Value], batch: &str, answered: &[String]) -> String {
    let mut features: Vec<&str> = log
        .iter()
        .filter(|l| l["event"] == "finding" && l["batch"] == batch)
        .filter(|l| answered.iter().any(|a| l["id"] == a.as_str()))
        .filter_map(|l| l["feature"].as_str())
        .map(follow_ups::filed_into)
        .collect();
    features.sort_unstable();
    features.dedup();
    match features.as_slice() {
        [one] => (*one).to_owned(),
        _ => HOME.to_owned(),
    }
}

pub(super) fn fixed(
    (common, tree): (&Path, &Path),
    now: &str,
    batch: &str,
    commit: &str,
    reply: &Path,
    file: FileTask,
) -> Result<(String, i32), String> {
    let text = std::fs::read_to_string(reply)
        .map_err(|e| format!("tier review: {}: {e}\n", reply.display()))?;
    let (c, ids) = tier_review::fixed(common, now, batch, commit, &text)?;
    let mut said = format!(
        "tier review: {batch}'s fix-up {commit} checked - answered: {}",
        list(&c.answered)
    );
    let stops: Vec<&String> = ids
        .iter()
        .zip(&c.found)
        .filter(|(_, f)| f.stops != Some(false))
        .map(|(id, _)| id)
        .collect();
    if c.open.is_empty() && stops.is_empty() {
        said.push_str(" - the review green\n");
        return Ok(carry(
            (&tier_review::read(common), common, now),
            batch,
            commit,
            &c,
            &ids,
            (tree, file),
            said,
        ));
    }
    let _ = writeln!(
        said,
        "; still open: {}; filed on the fix-up: {} - red, the fix-up spent: an open finding is the red its gate repeats, which ejects its change (FR-004)",
        list(&c.open),
        list(&ids)
    );
    // 464 T126: the `fixed` line carries its `stops: no` findings red or green, which answers them - filed here too, or lost.
    let (said, _) = carry(
        (&tier_review::read(common), common, now),
        batch,
        commit,
        &c,
        &ids,
        (tree, file),
        said,
    );
    Ok((said, 1))
}

// A fix-up check's carried findings (`stops: no`, 464 T64) each filed as a task, `said` the check's line: each one's task named,
// and where a filing failed, the `make task-add` to run by hand - exit 1, a green batch still green. The open findings it left
// open stopping nothing (464 T124) are filed after its own, each under its change's feature (else [`HOME`]) with its first words.
// Asked on a red check too (464 T126): its `fixed` line carries them as well, which answers them, so filed only on green they
// vanished from the record; its own `stops: yes` findings stay the batch's red and are filed as nothing. Each one filed is
// recorded DEFERRED to its task (`tier_review::defer`, 468 T106), the answer a later void of the fix-up leaves standing. One already
// carried is named and deferred to its line, and the filings are committed alone on the tree's HEAD (468 T117, [`own`]). One whose
// title `task_add::trivial::class` reads as trivial (a prose finding, a lint) is FOLDED, no task: `tier_review::fold`, the next
// fix-up handed it to mend (468 T152).
fn carry(
    (log, common, now): (&[serde_json::Value], &Path, &str),
    batch: &str,
    commit: &str,
    c: &tier_review::Checked,
    ids: &[String],
    (tree, file): (&Path, FileTask),
    said: String,
) -> (String, i32) {
    let short = &commit[..commit.len().min(10)];
    let carried = ids
        .iter()
        .zip(&c.found)
        .filter(|(_, f)| f.stops == Some(false));
    // 477 T344 (a plan review's round 2): a fix-up's own finding is on the work of the tasks whose findings it answered, so it
    // names them as its FOLLOW parents
    let mended: Vec<String> = c
        .answered
        .iter()
        .filter_map(|a| {
            log.iter()
                .find(|l| l["event"] == "finding" && l["batch"] == batch && l["id"] == a.as_str())
        })
        .flat_map(parents_of)
        .fold(Vec::new(), |mut out, p| {
            if !out.contains(&p) {
                out.push(p);
            }
            out
        });
    let own = carried.map(|(id, f)| {
        let title = format!(
            "the tier review of batch {batch}: the fix-up {short}'s own finding {id} ({}, stops: no; carried as the round arbiter's ask:lane-24-fixup reads) - {}",
            f.class.word(),
            f.text
        );
        (id.clone(), home(log, batch, &c.answered), title, mended.clone())
    });
    let left = c.carried.iter().map(|(id, why)| {
        let line = log
            .iter()
            .find(|l| l["event"] == "finding" && l["batch"] == batch && l["id"] == id.as_str());
        let field = |k: &str| line.and_then(|l| l[k].as_str()).unwrap_or_default().to_owned();
        let feature = Some(field("feature")).filter(|f| !f.is_empty()).unwrap_or_else(|| HOME.to_owned());
        let title = format!(
            "the tier review of batch {batch}: finding {id} ({}, left open by the fix-up {short}, stops: no; carried, 464 T124) - {}; the check: {why}",
            field("class"),
            field("text")
        );
        (id.clone(), feature, title, line.map(parents_of).unwrap_or_default())
    });
    let message = |filed: &str| {
        format!("the tier review of {batch}: the fix-up {short}'s carried findings filed as {filed} (468 T117)")
    };
    file_each(
        (common, now),
        batch,
        own.chain(left).collect(),
        (tree, file),
        said,
        &message,
    )
}

// Each carried finding of `batch` - its id, the feature it is filed under and its task's title - filed as a task and DEFERRED to
// it (`tier_review::defer`, 468 T106), one already carried named and deferred to its line (468 T117), a trivial one FOLDED (468
// T152); the filings committed alone on the tree's HEAD under `message` of the tasks filed (468 T117, [`own`]), a refused filing's
// archive moves with them, or alone where none was filed (484 T64). `said` gets a line
// each; exit 1 where a filing, a deferral, a fold or the commit failed - the finding then red, uncarried where its record marked
// it carrying (468 T180, [`uncarry`]), else as the log read it.
fn file_each(
    (common, now): (&Path, &str),
    batch: &str,
    items: Vec<(String, String, String, Vec<String>)>,
    (tree, file): (&Path, FileTask),
    mut said: String,
    message: &dyn Fn(&str) -> String,
) -> (String, i32) {
    let mut code = 0;
    let mut wrote = own::Wrote::default();
    let mut filed = Vec::new();
    for item in items {
        let (task, red) = file_one(
            (common, now),
            batch,
            item,
            (tree, file),
            &mut wrote,
            &mut said,
        );
        code |= red;
        filed.extend(task);
    }
    // what the carry wrote committed alone on the tree's HEAD (468 T117), which the tier-cycle's make file-staged COMMITTED=1 files;
    // with no task filed, a refused filing's archive moves alone (484 T64), and nothing written commits nothing (`own::commit`)
    let message = if filed.is_empty() {
        message("none, a refused filing's archive moves alone (484 T64)")
    } else {
        message(&filed.join(", "))
    };
    match own::commit(tree, &wrote, &message) {
        Ok(Some(sha)) => {
            let _ = writeln!(said, "  committed alone on the tree's HEAD as {sha}: make file-staged COMMITTED=1 files it onto staging");
        }
        Ok(None) => {}
        Err(why) => {
            code = 1;
            let _ = writeln!(said, "  NOT committed ({why}) - the lines stay written in {}: make file-staged MSG=\"{message}\"", tree.display());
        }
    }
    (said, code)
}

// One carried finding of `batch` (an item of [`file_each`]): named where a task line already carries it, folded where trivial, else
// filed - the text it wrote kept in `wrote` - and deferred. The task filed, if any, and 1 where any step failed. Its own
// function, the arms before the filing: a filing that never returns (a record killed mid-carry, 468 T182's unwinding test) leaves
// those arms' counts whole under coverage, which counts no unwinding (repair r239: in the loop, that test read the named arm 0).
fn file_one(
    (common, now): (&Path, &str),
    batch: &str,
    (id, feature, title, parents): (String, String, String, Vec<String>),
    (tree, file): (&Path, FileTask),
    wrote: &mut own::Wrote,
    said: &mut String,
) -> (Option<String>, i32) {
    // a finding already carried as a task (468 T117: lane-125's f180, T114 beside repair r178's T116) is named, not filed again
    if let Some(task) = l7r_gate_task_add::task_add::carried::line(Some(common), tree, batch, &id) {
        let _ = writeln!(
            said,
            "  carried: {id} already carried as {task} - named, not filed again (468 T117)"
        );
        return (None, deferred((common, now), batch, &id, &task, said));
    }
    if let Some(word) = l7r_gate_task_add::task_add::trivial::class(&title) {
        // a trivial one (468 T152: a prose finding, a lint) is no task: folded into the next fix-up's list to mend
        let Err(why) = tier_review::fold::fold(common, now, batch, &id) else {
            let _ = writeln!(said, "  folded: {id} (trivial: `{word}`) into the next fix-up's list to mend - no task (468 T152)");
            return (None, 0);
        };
        let _ = writeln!(said, "  folded: {id} NOT recorded - {why}");
        uncarry((common, now), batch, &id, said);
        return (None, 1);
    }
    let feature = follow_ups::filed_into(&feature).to_owned(); // 477 T02: 468's and 470's findings filed into 477
    match file(tree, &feature, &title, &parents).map(|f| {
        // 477 T132: the filing's own text alone is committed, never another writer's edit made meanwhile
        for (path, text) in f.wrote.inserted {
            wrote.add(tree, &path, text);
        }
        // 484 T62: and what its archive step moved, which no other step of the carry commits
        for m in f.wrote.moved {
            wrote.moved(tree, m);
        }
        f.id
    }) {
        Ok(task) => {
            let _ = writeln!(said, "  carried: {id} filed as {feature} {task}");
            let task = format!("{feature} {task}");
            let code = deferred((common, now), batch, &id, &task, said);
            (Some(task), code)
        }
        Err(Refused { why, moved }) => {
            // 484 T64: a refused filing's archive moves are committed too - no later filing's records can name them again
            for m in moved {
                wrote.moved(tree, m);
            }
            let _ = writeln!(said, "  carried: {id} NOT filed ({why}) - file it by hand: make task-add F={feature} TITLE=\"{}\"", title.replace('"', "'"));
            uncarry((common, now), batch, &id, said);
            (None, 1)
        }
    }
}

// Finding `id` of `batch` DEFERRED to `task` (`tier_review::defer`, 468 T106): 0, or 1 where the deferral failed - the finding then
// uncarried ([`uncarry`]) and `said` given its line.
fn deferred(
    (common, now): (&Path, &str),
    batch: &str,
    id: &str,
    task: &str,
    said: &mut String,
) -> i32 {
    let Err(why) = tier_review::defer(common, now, batch, id, task) else {
        return 0;
    };
    let _ = writeln!(said, "  deferred: {id} NOT recorded - {why}");
    uncarry((common, now), batch, id, said);
    1
}

// A carry of finding `id` that failed: the finding red again (`tier_review::carrying::uncarry`, 468 T180), the fix-in-place route
// - a finding the record marked carrying would otherwise read answered with no task. `said` gets a line where that write failed.
fn uncarry((common, now): (&Path, &str), batch: &str, id: &str, said: &mut String) {
    if let Err(why) = tier_review::carrying::uncarry(common, now, batch, id) {
        let _ = writeln!(said, "  uncarried: {id} NOT recorded - {why}");
    }
}

fn list(ids: &[String]) -> String {
    if ids.is_empty() {
        "none".to_owned()
    } else {
        ids.join(", ")
    }
}

// Batch `batch`'s reply `reply` recorded and its findings carried, each filed by `file` (the module's doc): the words and the exit.
//
// # Errors
//
// The reply cannot be read, or the batch's commits cannot be told.
// PROCESS: EDGE_FINDING_CARRIED_AS_TASK.edge_carried
// PROCESS: EDGE_FINDING_CARRIED_AS_TASK.refused_filing_red
pub fn record(
    common: &Path,
    tree: &Path,
    now: &str,
    batch: &str,
    reply: &Path,
    named: &[String],
    file: FileTask,
) -> Result<(String, i32), String> {
    let text = std::fs::read_to_string(reply)
        .map_err(|e| format!("tier review: {}: {e}\n", reply.display()))?;
    let changes: Vec<Change> = shown(common, tree, &commits(common, batch, named)?)?
        .into_iter()
        .map(|s| s.change)
        .collect();
    // 468 T182: the batch's lock held to the end of the carry, so its marks answer its findings only while this record lives
    let (ids, _hold) = tier_review::record_carrying(common, now, batch, &changes, &text)?;
    if ids.is_empty() {
        return Ok((format!("tier review: {batch} CLEAR - recorded\n"), 0));
    }
    let log = tier_review::read(common);
    let line = |id: &str| {
        log.iter()
            .find(|l| l["event"] == "finding" && l["batch"] == batch && l["id"] == id)
    };
    // 468 T165: a finding of a class `tier_review::CARRIED` names (`edge`) is carried as a task tied to its commit, holding nothing; the rest stay red
    let (carried, red): (Vec<&String>, Vec<&String>) = ids.iter().partition(|id| {
        line(id)
            .and_then(|l| Class::of(l["class"].as_str()?))
            .is_some_and(|c| tier_review::CARRIED.contains(&c))
    });
    let words = tier_review::CARRIED.map(Class::word).join(" or ");
    let mut said = format!(
        "tier review: {batch} has {} finding(s), {}",
        ids.len(),
        ids.join(", ")
    );
    if red.is_empty() {
        let _ = writeln!(said, " - each carried, the review green (468 T165: {words} is carried as a task, not fixed in place)");
    } else {
        let _ = writeln!(said, " - {} a red of the tier, the batch's fix-up builder's to fix (FR-004); its commit then: make tier-review DO=fixed BATCH={batch} COMMIT=<sha>, which bundles the fix-up's check (464 T28){}",
            red.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", "),
            if carried.is_empty() { String::new() } else { format!("; carried ({words}, 468 T165): {}", carried.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", ")) });
    }
    let items = carried
        .iter()
        .filter_map(|id| {
            let l = line(id)?;
            let field = |k: &str| l[k].as_str().unwrap_or_default().to_owned();
            let on = field("commit");
            let tasks: Vec<&str> = l["tasks"].as_array().into_iter().flatten().filter_map(serde_json::Value::as_str).collect();
            let feature = Some(field("feature")).filter(|f| !f.is_empty()).unwrap_or_else(|| HOME.to_owned());
            let title = format!(
                "the tier review of batch {batch}: finding {id} ({}, on {}, {feature} {}; carried, not fixed in place, 468 T165) - {}",
                field("class"),
                &on[..on.len().min(10)],
                tasks.join(" "),
                field("text")
            );
            Some(((*id).clone(), feature, title, parents_of(l)))
        })
        .collect();
    let message = |filed: &str| {
        format!("the tier review of {batch}: its carried findings filed as {filed} (468 T165)")
    };
    Ok(file_each(
        (common, now),
        batch,
        items,
        (tree, file),
        said,
        &message,
    ))
}

impl Filed {
    // A filing of `id` that names no text it wrote: a stand-in filer's, whose commit is no test's concern.
    #[must_use]
    pub fn bare(id: &str) -> Self {
        Self {
            id: id.to_owned(),
            wrote: l7r_gate_task_add::task_add::wrote::Wrote::default(),
        }
    }
}

#[cfg(test)]
mod tests;
