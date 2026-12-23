// THE FLAGS ON A QUEUE ENTRY (moved out of `builder_queue.rs` by 468 T94 under the file-scale bar): a fix entry its brief would
// refuse ([`flag`], 451 T412), and every flag of an open entry ([`flagged`]) - that one, an unasked GM wait's ([`super::gm::flag`])
// and a lane wait naming no batch ([`super::lane::flag`]).
// GUARD_EDIT_OK: feature 468 T94 - moved here from builder_queue.rs

use std::collections::BTreeSet;

use super::{gm, lane, Board, Entry, State};

// THE FLAG ON A FIX ENTRY ITS BRIEF WOULD REFUSE (451 T412): `make builder-brief` refuses `KIND=fix` for a task whose line names a
// new mechanism, so such an entry read READY and the commands named a brief that is refused (T302 and T296, found by hand). Each
// of `e`'s tasks' lines (`line_of`: its open box, whole) is asked the brief's own test, [`l7r_lane::builder_brief::mechanism`], and
// the first that names one is said, `pad` before each line: what the test read, the `KIND=build-half` command for the feature keyed
// `key`, and the route a misread line takes. Nothing for another kind, or where no line names one. Here, not in the gate, so the
// pool-idle Stop block says the same flag under the command it names (451 T481).
//
// WHY A NOTICE AND NEVER A SKIP: the test misfires (it took T437, T412 and T431 on 2026-11-27 for a quoted refusal phrase and a
// `make -C`; 451 T431 mends the `make -` half). A flag that hid or retyped the entry would hold back a task the brief takes with
// `SIZING_OK=`; this one leaves the state and the pick alone and quotes what it read, so a misread is told at a glance and costs a
// line, and a true one names the command that runs. It goes quiet for a misread when T431's fix lands, since it asks the one test.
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
            l7r_lane::builder_brief::mechanism(&line_of(t)?, known)?,
        ))
    };
    let Some((t, what)) = e.tasks.iter().find_map(read).filter(|_| e.kind == "fix") else {
        return String::new();
    };
    let half = Entry {
        kind: "build-half".to_owned(),
        ..e.clone()
    };
    // GUARD_EDIT_OK: feature 461 T82 - reworded on message-check's brevity finding (its line number and repeated subject cut)
    format!("{pad}FLAG: {t} is typed fix but names a new mechanism ({what}), which KIND=fix refuses. Retype its line in queue.txt build-half and add a closing-half line after it, then\n{pad}  {}\n{pad}  or, where the test misreads the line (a quoted refusal phrase, `make -C`):\n{pad}  {} SIZING_OK=\"<why, two words or more>\"\n", half.command(key), e.command(key))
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
