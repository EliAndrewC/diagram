//! The handout's memory reading on each sample (470 T25): `mem_use` from the row's `shared` where it has one, else from this
//! container's own anon + kernel, with the refusal's line under the runners' reserve (470 T38); nothing where neither reads.

use serde_json::json;

use super::super::mem_use;
use super::put;
use l7r_shared::tempdir::TempDir;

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
