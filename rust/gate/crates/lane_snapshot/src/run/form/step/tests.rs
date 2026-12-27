// What a step with no batch open does, on descriptions: no git, no `make`.

use super::*;

fn end(ran: bool, declined: Option<&str>) -> Action<Do, Fin> {
    Action::End(Fin {
        ran,
        declined: declined.map(str::to_owned),
    })
}

#[test]
fn a_batch_picked_runs_once_the_runner_is_its_tree_s_build_and_else_declines() {
    let d = Desc {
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

#[test]
fn develop_s_snapshot_is_taken_once_no_batch_of_its_own_is_picked() {
    let d = Desc::default();
    assert_eq!(next(&d, &[]), Action::Do(Do::Snapshot));
    assert_eq!(next(&d, &[(Do::Snapshot, true)]), end(true, None));
    assert_eq!(next(&d, &[(Do::Snapshot, false)]), end(false, None));
    let filed = Desc { filed: true, ..d };
    assert_eq!(next(&filed, &[(Do::Snapshot, false)]), end(true, None));
}
