// A WHOLE CATEGORY HELD: `make pool-hold CATEGORY="type:Lane /map F417" REASON="<why>" [RUNNING=goes-on]`, lifted by `CLEAR=1 CATEGORY=`
// (`karo_lane::pool_hold::category` holds what a category is and which tasks it takes); and `make open-tasks`, the open tasks counted with
// what waits by category.
//
// PROCESS: BUILDER_SCHEDULING_POLICY.category_held

use std::path::Path;

use karo_gate_core::Reply;
use karo_lane::pool_hold::category::{self, Category};

use crate::builder_tree::{pool, refused, Pool};
use crate::reply;

// `make pool-hold` with `CATEGORY=`, its words read from `var`; lifted where `clear`.
pub(super) fn cli(cwd: &Path, var: &dyn Fn(&str) -> String, (clear, utc): (bool, &str)) -> Reply {
    let done = pool(cwd)
        .map_err(|no| no.to_string())
        .and_then(|p| done(&p, var, (clear, utc)));
    match done {
        Ok(said) => reply(said, String::new(), 0),
        Err(why) => refused(format!("pool-hold: {why}\n")),
    }
}

// What was done, said; or why nothing was.
fn done(
    p: &Pool,
    var: &dyn Fn(&str) -> String,
    (clear, utc): (bool, &str),
) -> Result<String, String> {
    if ["TASKS", "UNTIL", "ON"]
        .iter()
        .any(|k| !var(k).trim().is_empty())
    {
        return Err(
            "CATEGORY= holds till make pool-hold CLEAR=1 CATEGORY=, with no TASKS=, UNTIL= or ON="
                .to_owned(),
        );
    }
    let names = category::parse(&var("CATEGORY"))?;
    if clear {
        let gone = category::clear(&p.common, &names)?;
        return Ok(if gone.is_empty() {
            "pool-hold: nothing lifted - no such category is held\n".to_owned()
        } else {
            format!(
                "pool-hold: lifted {} - its tasks are offered again\n",
                gone.join(", ")
            )
        });
    }
    let reason = var("REASON");
    if !karo_base::escape::enough(reason.trim()) {
        return Err("a hold states why - REASON=\"<why it waits, two words or more>\"".to_owned());
    }
    let running = var("RUNNING");
    let goes_on = match running.trim() {
        "" | "ends" => false,
        "goes-on" => true,
        w => return Err(format!("RUNNING={w} is neither ends (a builder at work hands in and is not started again, the default) nor goes-on (it is started again till it hands in)")),
    };
    let of = |name: &String| Category {
        name: name.clone(),
        reason: reason.trim().to_owned(),
        utc: utc.to_owned(),
        goes_on,
    };
    category::set(&p.common, &names.iter().map(of).collect::<Vec<_>>())?;
    let mut held = category::held(&p.common);
    held.retain(|h| names.contains(&h.name));
    Ok(category::lines(&p.common, &held))
}

// `karo-gate open-tasks` (`make open-tasks`).
#[must_use]
pub fn open(cwd: &Path) -> Reply {
    let p = match pool(cwd) {
        Ok(p) => p,
        Err(no) => return refused(format!("open-tasks: {no}\n")),
    };
    let held = category::held(&p.common);
    let open = category::open_tasks(&p.common);
    // a task two categories cover waits once
    let waits = |name: &String| {
        let mut covers = held.iter().filter_map(|h| h.covers.as_ref());
        covers.any(|c| c.tasks.contains(name))
    };
    let on_hold = open.iter().filter(|w| waits(&w.name)).count();
    let out = format!(
        "open tasks: {}, {on_hold} of them in a category on hold\n{}",
        open.len(),
        category::lines(&p.common, &held)
    );
    reply(out, String::new(), 0)
}

#[cfg(test)]
mod tests;
