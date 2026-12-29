// `make builders-start ACCOUNT=`.

use karo_lane::tiers::{set, BUILDER_ACCOUNT};

use super::{moves_named, Clone, BY, DISPATCHED};
use crate::dispatch::account::{FIELD, FILE};

// Catches a start on the setting's account where another is named, and one whose resume would lose it.
// Asserts BUILDER_ACCOUNT_BY_KNOB.named_start_own_account.
// Asserts POOL_TREES_KEPT_BUSY.named_started_together.
// Asserts BUILDER_SCHEDULING_POLICY.departure_refused.
#[test]
fn the_account_named_is_the_start_s_whatever_the_setting_says() {
    let c = Clone::new("s2203-account");
    set(c.dir.path(), BUILDER_ACCOUNT, "julie", BY).unwrap();
    let keys = c.dir.path().join(FILE);
    std::fs::create_dir_all(keys.parent().unwrap()).unwrap();
    std::fs::write(
        &keys,
        "KARO_KEY_ELI=k\nKARO_WORKSPACE_ELI=w\nKARO_BUDGET_ELI=200\n",
    )
    .unwrap();
    let r = c.ask(&[("TASKS", "standalone S1"), ("ACCOUNT", "eli")]);
    assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
    assert_eq!(moves_named(&c.common, DISPATCHED)[0][FIELD], "eli");
    let launched = karo_lane_facts::launched::path(&c.common);
    let launched = std::fs::read_to_string(launched).unwrap();
    assert!(launched.contains("\"account\":\"eli\""), "{launched}");
    // with none named the setting stands, and its key is not in the file
    let r = c.ask(&[("TASKS", "standalone S2")]);
    assert_eq!(r.code, 1);
    assert!(
        r.stdout.contains("builder-account is julie"),
        "{}",
        r.stdout
    );
}
