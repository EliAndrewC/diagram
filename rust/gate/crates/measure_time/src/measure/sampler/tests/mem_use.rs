// The handout's memory reading on each sample (470 T25): `mem_use` from the row's `shared` where it has one, else from this
// container's own anon + kernel, with the refusal's line under the runners' reserve (470 T38); nothing where neither reads.

use serde_json::json;

use super::super::{mem_use, slots_dir, work};
use super::{put, world};
use l7r_base::tempdir::TempDir;

#[test]
fn a_sample_records_the_shared_reading_else_the_own_and_none_unread() {
    let t = TempDir::new("sampler-mem-use");
    let cg = t.path();
    let mut row = json!({"anon": 1});
    mem_use(&mut row, cg, 0);
    assert_eq!(row.get("mem_use"), None);
    put(&cg.join("memory.stat"), "anon 600\nfile 9000\nkernel 100\n");
    put(&cg.join("memory.max"), "1000\n");
    mem_use(&mut row, cg, 0);
    assert_eq!(
        row["mem_use"],
        json!({"used": 700, "max": 1000, "from": "own", "line": 700, "reserve": 0})
    );
    let mut shared = json!({"shared": {"used": 900, "max": 2000}});
    // the lane gate's and the tier's unheld peaks lower the line (470 T38)
    mem_use(&mut shared, cg, 300);
    assert_eq!(
        shared["mem_use"],
        json!({"used": 900, "max": 2000, "from": "shared", "line": 1100, "reserve": 300})
    );
}

// 489 T76: the live limit written beside the build slots each sample, where the slots' readers look.
#[test]
fn the_sampler_writes_the_live_limit_beside_the_build_slots() {
    let (_dir, mut env) = world("limit-file");
    std::fs::create_dir_all(&env.slots).unwrap();
    env.max_s = 30;
    let mut at = 1_795_694_390;
    let mut clock = || {
        at += 10;
        at
    };
    work(&env, (77, 4242), &mut clock, &mut |_| ());
    assert_eq!(
        std::fs::read_to_string(env.slots.join(l7r_base::mem_limit::FILE)).unwrap(),
        "10737418240\n"
    );
    // no shared slice read: no memory in use written, so the ninth compiler token stays untaken (497 T96)
    assert!(!env.slots.join(l7r_base::mem_limit::USED).exists());
    assert_eq!(
        slots_dir(" ", "/h"),
        std::path::Path::new("/h/.cache/l7r-build-slots")
    );
    assert_eq!(slots_dir("/s", "/h"), std::path::Path::new("/s"));
}

// 497 T96: the shared slice's memory in use, anon and kernel, written beside the limit. Catches: the ninth compiler token never taken,
// its reading never written
#[test]
fn the_sampler_writes_the_shared_memory_in_use_beside_the_build_slots() {
    let (_dir, mut env) = world("used-file");
    std::fs::create_dir_all(&env.slots).unwrap();
    let says = "printf 'scope aaaaaaaaaaaaaaaaaaaa\\nmem 8589934592\\nslice max 9000\\nslice anon 600\\nslice kernel 100\\n'";
    env.host_diag = ["sh", "-c", says].map(str::to_owned).to_vec();
    env.max_s = 20;
    let mut at = 1_795_694_390;
    let mut clock = || {
        at += 10;
        at
    };
    work(&env, (77, 4242), &mut clock, &mut |_| ());
    assert_eq!(
        std::fs::read_to_string(env.slots.join(l7r_base::mem_limit::USED)).unwrap(),
        "700\n"
    );
}
