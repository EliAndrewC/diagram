// A HOLD THAT ENDS BY ITSELF: `make pool-hold TASKS= ON=` and the words `make queue-add WAITS=` gives of the GM, the lane and the session,
// both written here to the pool's hold file and to nothing git tracks (`l7r_lane::pool_hold::on` holds the forms).

use std::path::Path;

use l7r_gate_core::Reply;
use l7r_lane::pool_hold;
use l7r_queue::builder_queue::hold_on;

use crate::builder_tree::{pool, refused, Pool};
use crate::reply;

// `make pool-hold` with `ON=`: the tasks, the conditions and the reason as given.
pub(super) fn cli(cwd: &Path, (tasks, on, reason): (&str, &str, &str), utc: &str) -> Reply {
    if !l7r_base::escape::enough(reason.trim()) {
        return refused(
            "pool-hold: a hold states why - REASON=\"<why it waits, two words or more>\"\n"
                .to_owned(),
        );
    }
    // PROCESS: POOL_TREES_KEPT_BUSY.decision_clears
    let done = pool(cwd).map_err(|no| no.to_string()).and_then(|p| {
        let names = pool_hold::parse(tasks)?;
        let words = pool_hold::on::parse(on)?;
        // `session` is lifted by a command alone, so it may name the end of a hold that has none
        let over = words.iter().any(|w| w == pool_hold::on::SESSION);
        let said = put(&p, &names, &words, (reason.trim(), utc), over)?;
        Ok(said + &super::in_tree::said(&p, &names))
    });
    match done {
        Ok(said) => reply(format!("pool-hold: {said}"), String::new(), 0),
        Err(why) => refused(format!("pool-hold: {why}\n")),
    }
}

// `names` held until each condition of `words` is met, beside the conditions a name is held on already; what was done, a line.
//
// # Errors
// A condition met already or naming nothing, which would hold nothing; a name held for a go no event gives, which the conditions would
// lift by themselves; the write's error.
pub fn set(
    p: &Pool,
    names: &[String],
    words: &[String],
    by: (&str, &str),
) -> Result<String, String> {
    put(p, names, words, by, false)
}

// [`set`], a hold with no condition taken too where `over`.
fn put(
    p: &Pool,
    names: &[String],
    words: &[String],
    (reason, utc): (&str, &str),
    over: bool,
) -> Result<String, String> {
    standing((&p.clone, &p.common), words)?;
    let held = pool_hold::read(&p.common);
    let own = |n: &String| held.iter().find(|h| h.name == *n);
    let unnamed = |h: &&pool_hold::Held| !over && h.on.is_empty();
    if let Some(h) = names.iter().filter_map(own).find(unnamed) {
        return Err(format!(
            "{0} is held already ({1}), and a condition would lift that hold by itself - nothing changed; where its go is given, make pool-hold CLEAR=1 TASKS=\"{0}\" first",
            h.name, h.reason
        ));
    }
    for n in names {
        let mut on = own(n).map_or_else(Vec::new, |h| h.on.clone());
        on.extend(
            words
                .iter()
                .filter(|w| !on.contains(w))
                .cloned()
                .collect::<Vec<_>>(),
        );
        pool_hold::set_as(
            &p.common,
            std::slice::from_ref(n),
            (reason, utc),
            (None, &on),
        )?;
    }
    Ok(format!(
        "held {} on {} - the scheduling policy passes it over until then; make pool-hold CLEAR=1 lifts it before\n",
        names.join(", "),
        words.join(", ")
    ))
}

// Refuses `words` where one holds nothing in the clone at `clone` with the git common directory `common`.
//
// # Errors
// The first condition met already or naming nothing.
pub(super) fn standing((clone, common): (&Path, &Path), words: &[String]) -> Result<(), String> {
    words
        .iter()
        .find(|w| hold_on::unmet(clone, common, w).is_none())
        .map_or(Ok(()), |w| Err(format!("{w} is met already or names nothing (make gm-review lists the GM's open questions, make lane the batches and repairs, make open-features the features): it would hold nothing")))
}

#[cfg(test)]
mod tests;
