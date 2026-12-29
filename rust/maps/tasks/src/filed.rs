// WHAT RESEARCH A TASK'S OWN WORK DOES, as its filing says it (`make task-add RESEARCH=`) and its `research:` field holds it, by which one
// switch holds every task that searches (`karo_lane::pool_hold::category`); and the boxes a `physical` task is filed with. It is told
// `{"words", "asked"}`, the words given and whether a filing that gives none is refused, and answers `{"field", "boxes"}`.
//
// PROCESS: RESEARCH_WAITS_ON_SWITCH.asked_at_filing

use std::io::Read;

use karo_records::features::open_work::SOURCES;
use serde_json::json;

use crate::{input, raised, reply, word, Reply};

// The other words of the field.
const PHYSICAL: &str = "physical";
const RENDERING: &str = "rendering";

// The research boxes a `research: physical` task is filed with.
const BOXES: &str = "      - [ ] research pass  - [ ] source-reader confirmed  - [ ] quote-check confirmed  - [ ] source-applicability confirmed  - [ ] recorded and cited\n";

const ASKS: &str = "say what research the task's own work does: RESEARCH=sources (it searches the internet for new sources, and waits while research is put off), RESEARCH=physical (it decides something drawn, and owes the research boxes; with a search of its own RESEARCH=\"physical, sources\") or RESEARCH=rendering (neither: work on the record, its archive and the sources cited there is documentation)";

// The field of a filing that gives the words `said`, or why it is refused.
fn field(said: &str, asked: bool) -> Result<String, String> {
    let given: Vec<&str> = said.split([' ', ',']).filter(|w| !w.is_empty()).collect();
    let known = [PHYSICAL, SOURCES, RENDERING];
    if let Some(w) = given.iter().find(|w| !known.contains(w)) {
        return Err(format!("RESEARCH={w} is no word of it - {ASKS}"));
    }
    let words: Vec<&str> = known.into_iter().filter(|w| given.contains(w)).collect();
    if words.len() > 1 && words.contains(&RENDERING) {
        return Err(format!("RESEARCH=rendering stands alone - {ASKS}"));
    }
    match words.as_slice() {
        [] if asked => Err(ASKS.to_owned()),
        [] => Ok(RENDERING.to_owned()),
        words => Ok(words.join(", ")),
    }
}

pub(crate) fn filed(stdin: &mut dyn Read) -> Reply {
    let told = input(stdin).and_then(|v| Ok((word(&v, "words")?, v["asked"] == json!(true))));
    let (words, asked) = match told {
        Ok(told) => told,
        Err(why) => return raised(crate::NAME, String::new(), "", &why),
    };
    match field(&words, asked) {
        Ok(field) => {
            let boxes = if field.starts_with(PHYSICAL) {
                BOXES
            } else {
                ""
            };
            let said = json!({"field": field, "boxes": boxes});
            reply(format!("{said}\n"), String::new(), 0)
        }
        Err(why) => reply(String::new(), format!("{why}\n"), 2),
    }
}

#[cfg(test)]
mod tests;
