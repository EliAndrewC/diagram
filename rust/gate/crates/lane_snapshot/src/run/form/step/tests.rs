// What a step with no batch open does, on descriptions (491 T08, plan D1, D4): no git, no `make`.

use super::*;

fn end(ran: bool, declined: Option<&str>) -> Action<Do, Fin> {
    Action::End(Fin {
        ran,
        declined: declined.map(str::to_owned),
    })
}

#[test]
fn a_batch_picked_runs_once_the_runner_is_its_tree_s_build_and_else_declines() {
    for staged in [false, true] {
        let d = Desc {
            staged,
            picked: true,
            ..Desc::default()
        };
        assert_eq!(next(&d, &[]), Action::Do(Do::Outrun));
        assert_eq!(next(&d, &[(Do::Outrun, false)]), Action::Do(Do::Run));
        assert_eq!(next(&d, &[(Do::Outrun, true)]), end(false, Some(MOVED)));
        assert_eq!(
            next(&d, &[(Do::Outrun, false), (Do::Run, true)]),
            end(true, None)
        );
    }
}

#[test]
fn the_staged_setting_snapshots_develop_once_no_batch_of_its_own_is_picked() {
    let d = Desc {
        staged: true,
        held: true,
        ..Desc::default()
    };
    assert_eq!(next(&d, &[]), Action::Do(Do::Snapshot));
    assert_eq!(next(&d, &[(Do::Snapshot, true)]), end(true, None));
    assert_eq!(next(&d, &[(Do::Snapshot, false)]), end(false, None));
    let filed = Desc { filed: true, ..d };
    assert_eq!(next(&filed, &[(Do::Snapshot, false)]), end(true, None));
}

#[test]
fn a_step_that_picks_nothing_says_the_wait_or_the_hold_that_declined_it() {
    assert_eq!(next(&Desc::default(), &[]), end(false, None));
    let held = Desc {
        held: true,
        filed: true,
        ..Desc::default()
    };
    let why = "every waiting hand-in is held and put off until origin/main moves or its recheck is due (461 T123)";
    assert_eq!(next(&held, &[]), end(true, Some(why)));
    let waits = Desc {
        wait: Some(("a".repeat(40), "b1".to_owned())),
        ..held
    };
    let why = "hand-in aaaaaaaaaa waits on b1, the change it is built on (477 T175)";
    assert_eq!(next(&waits, &[]), end(true, Some(why)));
}
