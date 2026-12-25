// WHAT RESEARCH A TASK'S OWN WORK DOES (`TASK_RESEARCH`, `make task-add RESEARCH=`), written as the task's `research:` field, by which one
// switch holds every task that searches (`l7r_lane::pool_hold::category`). Every filing made by hand says it. A close-out's fix round, a
// note under another task and a tool's own filing are asked nothing: theirs search nothing.
//
// PROCESS: RESEARCH_WAITS_ON_SWITCH.asked_at_filing

use l7r_base::py_text::strip;
use l7r_gate_core::Reply;
use l7r_records::features::open_work::SOURCES;

use crate::reply;
use crate::tick::Env;

// The other words of the field.
pub(super) const PHYSICAL: &str = "physical";
pub(super) const RENDERING: &str = "rendering";

const ASKS: &str = "say what research the task's own work does: RESEARCH=sources (it searches the internet for new sources, and waits while research is put off), RESEARCH=physical (it decides something drawn, and owes the research boxes; with a search of its own RESEARCH=\"physical, sources\") or RESEARCH=rendering (neither: work on the record, its archive and the sources cited there is documentation)";

fn refusal(why: &str) -> Reply {
    let said = format!("task-add: refused, nothing written - {why}\n");
    reply(String::new(), said, 2)
}

// The `research:` field of a filing: `RESEARCH=`'s words, `physical` where its flag is given; or the refusal of one that says
// nothing, where the filing is asked (`need`) and its text's header does not say it (`own`).
pub(super) fn asked(
    (env, need): (Env, bool),
    (own, physical): (bool, bool),
) -> Result<String, Reply> {
    let var = |name: &str| strip(&env(name).unwrap_or_default()).to_owned();
    let said = var("TASK_RESEARCH");
    let given: Vec<&str> = said.split([' ', ',']).filter(|w| !w.is_empty()).collect();
    let known = [PHYSICAL, SOURCES, RENDERING];
    if let Some(w) = given.iter().find(|w| !known.contains(w)) {
        return Err(refusal(&format!("RESEARCH={w} is no word of it - {ASKS}")));
    }
    let has = |w: &str| given.contains(&w) || (physical && w == PHYSICAL);
    let words: Vec<&str> = known.into_iter().filter(|w| has(w)).collect();
    if words.len() > 1 && has(RENDERING) {
        return Err(refusal(&format!(
            "RESEARCH=rendering stands alone - {ASKS}"
        )));
    }
    if !words.is_empty() {
        return Ok(words.join(", "));
    }
    let asks = need
        && !own
        && ["TASK_CLOSE_OUT", "TASK_FOLD_INTO"]
            .iter()
            .all(|v| var(v).is_empty());
    if asks {
        return Err(refusal(ASKS));
    }
    Ok(RENDERING.to_owned())
}
