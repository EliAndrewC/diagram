// The seam that lets a step of the lane's run be tested with no git and no `make`. A step is a loop of three parts. The reader
// reads the repository once into the step's description, a plain struct. The decider, `next(&Desc, &[Outcome]) -> Action`, says
// what to do. The actor does it, one call of git, `make` or the log, and its outcome is pushed onto the list that the decider
// reads next. The loop ends at an [`Action::End`], or at once where a call of the actor failed.
//
// The actor takes no decision on the repository's state, so every decision is in the decider, which a test drives on descriptions
// held in memory. Only a few tests of a step then need a real repository.

// What the decider says: do `A` and come back with its outcome, or end the step with `F`.
#[derive(Debug, PartialEq, Eq)]
pub enum Action<A, F> {
    Do(A),
    End(F),
}

// The loop: `next` is asked over `desc` and the outcomes so far, and `act` does each `Do` and has its outcome pushed, until an
// `End`.
//
// # Errors
//
// The error of the first call of `act` that failed.
pub fn drive<D, A, O, F>(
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
