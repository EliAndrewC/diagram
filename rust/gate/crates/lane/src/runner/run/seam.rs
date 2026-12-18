// THE SEAM (feature 491 T03; plan D1, D6, `specs/491-fast-tests/plan/m1-runner-run.md`'s "The seam"): a step of the lane's run as a
// loop - the READER reads the repository once into the step's description, a plain struct; the DECIDER, `next(&Desc, &[Outcome])
// -> Action`, says what to do; the ACTOR does it - one call of the git, `make` or log work the step already had - and pushes its
// outcome onto the list, so what each call returned is the list. The loop ends at an [`Action::End`]. The actor holds no `if` over
// the repository's state but whether its own call failed, an `Err` that ends the loop at once. WHY: a step's decisions are tested
// on descriptions held in memory, no git and no `make` (the GM's 491 request: the slowest modules first), and its real-git tests
// shrink to the few kept end to end (D4).

// What the decider says: do `A` and come back with its outcome, or end the step with `F`.
#[derive(Debug, PartialEq, Eq)]
pub(in crate::runner::run) enum Action<A, F> {
    Do(A),
    End(F),
}

// The actor loop: `next` asked over `desc` and the outcomes so far, each `Do` done by `act` and its outcome pushed, until an `End`.
//
// # Errors
//
// The first call of `act` that failed, as it said.
pub(in crate::runner::run) fn drive<D, A, O, F>(
    desc: &D,
    next: impl Fn(&D, &[O]) -> Action<A, F>,
    mut act: impl FnMut(A) -> Result<O, String>,
) -> Result<F, String> {
    let mut outcomes = Vec::new();
    loop {
        match next(desc, &outcomes) {
            Action::Do(a) => outcomes.push(act(a)?),
            Action::End(f) => return Ok(f),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // a decider that counts its outcomes up to the description's bound
    fn upto(n: usize, outs: &[usize]) -> Action<usize, usize> {
        if outs.len() < n {
            Action::Do(outs.len())
        } else {
            Action::End(outs.iter().sum())
        }
    }

    #[test]
    fn the_loop_does_each_action_and_ends_at_the_decider_s_end() {
        let mut done = Vec::new();
        let end = drive(
            &3,
            |n, outs| upto(*n, outs),
            |a| {
                done.push(a);
                Ok(a * 10)
            },
        );
        assert_eq!(end, Ok(30));
        assert_eq!(done, vec![0, 1, 2]);
    }

    #[test]
    fn an_actor_s_failed_call_ends_the_loop_at_once() {
        let mut calls = 0;
        let end = drive(
            &3,
            |n, outs| upto(*n, outs),
            |a| {
                calls += 1;
                if a == 1 {
                    Err("no".to_owned())
                } else {
                    Ok(a)
                }
            },
        );
        assert_eq!(end, Err("no".to_owned()));
        assert_eq!(calls, 2);
    }
}
