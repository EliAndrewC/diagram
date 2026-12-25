// THE FLAGS ON A QUEUE ENTRY: a fix entry its brief would refuse ([`flag`]), and every flag of an open entry ([`flagged`]) - that
// one, an unasked GM wait's ([`super::gm::flag`]) and a lane wait naming no batch ([`super::lane::flag`]).

use std::collections::BTreeSet;

use super::{gm, lane, Board, Entry, State};

// THE FLAG ON A FIX ENTRY ITS BRIEF WOULD REFUSE: `make builder-brief` refuses `KIND=fix` for a task whose line names a new
// mechanism, so without the flag such an entry reads READY and the commands name a brief that is refused. Each of `e`'s tasks' lines
// (`line_of`: its open box, whole) is asked the brief's own test, [`l7r_lane_facts::builder_brief::mechanism`], and the first that names
// one is said, `pad` before each line: what the test read, the `KIND=build-half` command for the feature keyed `key`, and the route
// a misread line takes. Nothing for another kind, or where no line names one. Here, not in the gate, so the pool-idle Stop block
// says the same flag under the command it names.
//
// WHY A NOTICE AND NEVER A SKIP: the test misfires, for one on a quoted refusal phrase. A flag that hid or retyped the entry would
// hold back a task the brief takes with `SIZING_OK=`; this one leaves the state and the pick alone and quotes what it read, so a
// misread is told at a glance and costs a line, and a true one names the command that runs.
// PROCESS: BUILDER_BRIEF_FROM_TOOLING.mechanism_split
#[must_use]
pub fn flag(
    e: &Entry,
    key: &str,
    line_of: &dyn Fn(&String) -> Option<String>,
    known: &BTreeSet<String>,
    pad: &str,
) -> String {
    let read = |t: &String| {
        Some((
            t.clone(),
            l7r_lane_facts::builder_brief::mechanism(&line_of(t)?, known)?,
        ))
    };
    let Some((t, what)) = e.tasks.iter().find_map(read).filter(|_| e.kind == "fix") else {
        return String::new();
    };
    let half = Entry {
        kind: "build-half".to_owned(),
        ..e.clone()
    };
    format!("{pad}FLAG: {t} is typed fix but names a new mechanism ({what}), which KIND=fix refuses. Retype its line in queue.txt build-half (its closing half is offered once that is handed in), then\n{pad}  {}\n{pad}  or, where the test misreads the line (a quoted refusal phrase, `make -C`):\n{pad}  {} SIZING_OK=\"<why, two words or more>\"\n", half.command(key), e.command(key))
}

// [`flag`] for entry `i` of `b`, read from its open boxes; only an entry not yet in flight, built or landed is flagged.
#[must_use]
pub fn flagged(b: &Board, i: usize, known: &BTreeSet<String>, pad: &str) -> String {
    let line_of = |t: &String| Some(format!("- [ ] {t} {}", b.facts.open.get(t)?));
    let open = matches!(b.states[i], State::Ready | State::Waiting(_));
    let e = &b.entries[i];
    if open {
        flag(e, &b.key, &line_of, known, pad)
            + &gm::flag(e, b.facts.gm_asked.get(&e.line) == Some(&None), pad)
            + &lane::flag(e, &b.facts, pad)
    } else {
        String::new()
    }
}
