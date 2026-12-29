// A tier review's CARRIED FINDINGS filed as tasks: the filing of the `fixed` and `record` arms. It holds each carried finding's feature
// (`home`), its title, `make task-add`'s own code ([`file_task`]), and the filing deferred in the tier review's log and committed
// alone on the tree's HEAD ([`super::own`]).

use std::fmt::Write as _;
use std::path::Path;

use karo_gate_reviews::reviews::tier_review::{self, Change, Class};

use super::{commits, own, shown, HOME};

// A carried finding filed as a task: the tree it is filed in, its feature, the task's title and its FOLLOW parents (the tasks of the
// commit it is on, so that a `make pool-run FOLLOW=1` list takes it as a listed task's follow-up). It gives the id it was filed under
// and the files it wrote ([`Filed`]), or why not, with each record it had changed whole all the same ([`Refused`]).
pub type FileTask<'a> = &'a dyn Fn(&Path, &str, &str, &[String]) -> Result<Filed, Refused>;

// A filing refused: the reply's words, and each record it had changed whole before the refusal (`wrote::Wrote`'s `moved`). [`own`]
// commits these as it does a kept filing's; dropped, they would stay uncommitted in the coordinator's tree.
#[derive(Debug)]
pub struct Refused {
    pub(crate) why: String,
    pub(crate) moved: Vec<karo_gate_task_add::task_add::wrote::Moved>,
}

impl From<&str> for Refused {
    // A refusal that changed no record.
    fn from(why: &str) -> Self {
        Self {
            why: why.to_owned(),
            moved: Vec::new(),
        }
    }
}

// A filing's id, and each file it made or changed, which [`own`] commits alone.
#[derive(Debug)]
pub struct Filed {
    pub(crate) id: String,
    pub(crate) wrote: karo_gate_task_add::task_add::wrote::Wrote,
}

// `make task-add F=<feature> TITLE=<title>`'s own code run in `tree` (the session's clone, where `make tier-review` runs): the id
// its reply names and the files it wrote, or the reply's words where it filed nothing, with each record it had changed whole.
pub(super) fn file_task(
    tree: &Path,
    feature: &str,
    title: &str,
    parents: &[String],
) -> Result<Filed, Refused> {
    let title = kinded(tree, title, parents)?;
    let (said, wrote) =
        karo_gate_task_add::task_add::cli_wrote_by(&[feature.to_owned()], tree, &title, parents);
    filing_of(&said, wrote)
}

// A carried finding's title with its kind tag, since a finding filed untagged would count as no kind once it lands: the tag is
// `karo_gate_core::change_kind::carried`'s, a local fix in the domain of the change it names, written after its leading tags. A title
// already tagged is kept as it is, and one whose domain nothing settles is refused, so that its tag is given by hand. No one answers this filing what of it needs a compiler, so the finding's files do: where it names some,
// each of them a document, its kind is `docs`, which a builder that compiles nothing takes.
// PROCESS: TASK_IS_ITS_OWN_FILE.compiler_asked
// PROCESS: TASK_APPROACH_ANSWERED.finding_takes_domain
pub(super) fn kinded(tree: &Path, title: &str, parents: &[String]) -> Result<String, Refused> {
    use karo_gate_core::change_kind::{carried, of, tagged, KINDS};
    if of(title).is_some() {
        return Ok(title.to_owned());
    }
    let mut tag = carried(tree, title, parents).ok_or("no task, file or `[domain: map|tooling]` of the finding says whether it is work on the maps or on the tooling, and neither is a default: file it by hand with KIND=local/map or KIND=local/tooling")?;
    if karo_gate_task_add::task_add::compiler::names_documents(title) {
        tag.kind = KINDS.iter().find(|k| k.word == "docs").unwrap_or(tag.kind);
    }
    Ok(tagged(title, &tag))
}

// The FOLLOW parents of the finding its log line `l` records: the tasks of the commit it is on, `<feature key> T<n>`. So a finding
// carried from a listed task's commit joins a `make pool-run FOLLOW=1` list as that task's follow-up.
fn parents_of(l: &serde_json::Value) -> Vec<String> {
    let feature = l["feature"].as_str().unwrap_or_default();
    let key = karo_text::names::key_of(feature);
    l["tasks"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(serde_json::Value::as_str)
        .filter(|_| !key.is_empty())
        .map(|t| format!("{key} {t}"))
        .collect()
}

// A `task-add` reply read as a filing: the id it names with the text it `wrote`, or the reply's words where it names none, with the
// records `wrote` says it had changed whole.
pub(super) fn filing_of(
    said: &karo_gate_core::Reply,
    wrote: karo_gate_task_add::task_add::wrote::Wrote,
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

// The feature a carried finding of `batch` is filed under: the one feature the findings `answered` name in `log`, else [`HOME`].
pub(super) fn home(log: &[serde_json::Value], batch: &str, answered: &[String]) -> String {
    let mut features: Vec<&str> = log
        .iter()
        .filter(|l| l["event"] == "finding" && l["batch"] == batch)
        .filter(|l| answered.iter().any(|a| l["id"] == a.as_str()))
        .filter_map(|l| l["feature"].as_str())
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
    // The `fixed` line answers its `stops: no` findings whether the check is red or green, so they are filed here too, or lost.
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

// A fix-up check's carried findings (`stops: no`) each filed as a task, `said` the check's line, which gets each one's task, or where a
// filing failed the `make task-add` to run by hand, with exit 1. The findings it left open that stop nothing are filed after its own,
// each under its change's feature (else [`HOME`]) with the check's words on it. It is asked on a red check too, because the `fixed` line
// answers these findings either way, and filed on a green one alone they would vanish from the record; the check's own `stops: yes`
// findings stay the batch's red and are not filed. How each is filed, deferred, named or folded is [`file_each`]'s.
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
    // A fix-up's own finding is on the work of the tasks whose findings it answered, so it names them as its FOLLOW parents.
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

// Each carried finding of `batch` (its id, the feature it is filed under, its task's title and its FOLLOW parents) filed as a task and
// DEFERRED to it (`tier_review::defer`), the answer a later void of the fix-up leaves standing. One that a task line already carries is
// named and deferred to that line. One whose title `task_add::trivial::class` reads as trivial (a prose finding, a lint) is FOLDED, with
// no task: the next fix-up is handed it to mend (`tier_review::fold`). The filings are committed alone on the tree's HEAD ([`own`])
// under `message` of the tasks filed, the records a refused filing had changed with them, or alone where none was filed. `said` gets a
// line each. Exit 1 where a filing, a deferral, a fold or the commit failed. A finding that `record` marked as being carried is then red
// again ([`uncarry`]). One that a `fixed` line carries stays answered by that line, so the batch stays green and only the printed line
// says that the finding has no task.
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
    // What the carry wrote is committed alone on the tree's HEAD, which the tier-cycle's `make file-staged COMMITTED=1` files. With no
    // task filed, the records a refused filing had changed go alone, and nothing written commits nothing (`own::commit`).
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

// Where a finding on a change of `feature` is filed: `feature` itself while it takes a task, else [`HOME`]. It is asked of the specs in
// `tree` at each filing, since a feature named here would close in its turn and `make task-add` would refuse the finding.
// PROCESS: EDGE_FINDING_CARRIED_AS_TASK.closed_to_standalone
fn filed_into<'a>(tree: &Path, feature: &'a str) -> &'a str {
    if karo_gate_task_add::task_add::takes(tree, feature) {
        feature
    } else {
        HOME
    }
}

// One carried finding of `batch` (an item of [`file_each`]): named where a task line already carries it, folded where trivial, else filed,
// the files it wrote kept in `wrote`, and deferred. Returns the task filed, if any, and 1 where any step failed. It is a function of its
// own for the coverage: a test unwinds out of the filing, as when a record is killed mid-carry, and coverage counts no unwinding, so in
// the loop of [`file_each`] the arms before the filing would read as never reached.
fn file_one(
    (common, now): (&Path, &str),
    batch: &str,
    (id, feature, title, parents): (String, String, String, Vec<String>),
    (tree, file): (&Path, FileTask),
    wrote: &mut own::Wrote,
    said: &mut String,
) -> (Option<String>, i32) {
    // A finding already carried as a task is named, not filed again.
    if let Some(task) = karo_gate_task_add::task_add::carried::line(Some(common), tree, batch, &id)
    {
        let _ = writeln!(
            said,
            "  carried: {id} already carried as {task} - named, not filed again (468 T117)"
        );
        return (None, deferred((common, now), batch, &id, &task, said));
    }
    if let Some(word) = karo_gate_task_add::task_add::trivial::class(&title) {
        // A trivial one (a prose finding, a lint) is no task: it is folded into the next fix-up's list to mend.
        let Err(why) = tier_review::fold::fold(common, now, batch, &id) else {
            let _ = writeln!(said, "  folded: {id} (trivial: `{word}`) into the next fix-up's list to mend - no task (468 T152)");
            return (None, 0);
        };
        let _ = writeln!(said, "  folded: {id} NOT recorded - {why}");
        uncarry((common, now), batch, &id, said);
        return (None, 1);
    }
    let feature = filed_into(tree, &feature).to_owned();
    match file(tree, &feature, &title, &parents).map(|f| {
        // The filing's own change of each file alone is committed, never another writer's edit made meanwhile.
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
            // Those of a refused filing are committed too: no later filing names them again.
            for m in moved {
                wrote.moved(tree, m);
            }
            let _ = writeln!(said, "  carried: {id} NOT filed ({why}) - file it by hand: make task-add F={feature} KIND=<kind>/<domain> TITLE=\"{}\"", title.replace('"', "'"));
            uncarry((common, now), batch, &id, said);
            (None, 1)
        }
    }
}

// Finding `id` of `batch` DEFERRED to `task` (`tier_review::defer`): 0, or 1 where the deferral failed, the finding then uncarried
// ([`uncarry`]) and `said` given its line.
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

// A carry of finding `id` that failed: where the record marked the finding as being carried it is made red again
// (`tier_review::carrying::uncarry`), for the fix-up to mend, since it would otherwise read as answered with no task. `said` gets a line
// where that write failed.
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

// Batch `batch`'s reply `reply` recorded and its findings of a carried class each filed by `file`: the words and the exit.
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
    // The batch's lock is held to the end of the carry, so its marks answer its findings only while this record lives.
    let (ids, _hold) = tier_review::record_carrying(common, now, batch, &changes, &text)?;
    if ids.is_empty() {
        return Ok((format!("tier review: {batch} CLEAR - recorded\n"), 0));
    }
    let log = tier_review::read(common);
    let line = |id: &str| {
        log.iter()
            .find(|l| l["event"] == "finding" && l["batch"] == batch && l["id"] == id)
    };
    // A finding of a class `tier_review::CARRIED` names is carried as a task tied to its commit, holding nothing; the rest stay red.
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
    // A filing of `id` that names no file it wrote: a stand-in filer's, for a test that does not look at the commit.
    #[must_use]
    pub fn bare(id: &str) -> Self {
        Self {
            id: id.to_owned(),
            wrote: karo_gate_task_add::task_add::wrote::Wrote::default(),
        }
    }
}

#[cfg(test)]
mod tests;
