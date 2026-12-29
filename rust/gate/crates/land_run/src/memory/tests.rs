// The cohort's workers from the processors and the memory the gate leaves.

use karo_gate_core::ci::fixtures::{put, scratch};

use super::super::tests::fx;
use super::{cpus_online, py_int, second};
use karo_gate_memory::mem_limit::{write, FILE, USED};

#[test]
fn the_processors_online_are_counted_from_the_kernel_s_list() {
    let dir = scratch("mem-cpus");
    put(&dir, "a", "0-11\n");
    put(&dir, "b", "0,2-5\n");
    put(&dir, "c", "x\n");
    assert_eq!(cpus_online(&dir.join("a")), Some(12));
    assert_eq!(cpus_online(&dir.join("b")), Some(5));
    assert_eq!(cpus_online(&dir.join("c")), None);
    assert_eq!(cpus_online(&dir.join("none")), None);
}

#[test]
fn an_int_is_read_as_python_reads_one() {
    assert_eq!(py_int(" 12\n"), Ok(12));
    assert_eq!(py_int("1_000"), Ok(1000));
    assert_eq!(py_int("-3"), Ok(-3));
    for bad in ["", "_1", "1_", "1__0", "x", "99999999999999999999"] {
        assert!(py_int(bad).is_err());
    }
    assert_eq!(second("a b"), Ok("b"));
    assert!(second("a").is_err());
}

#[test]
fn the_memory_free_is_the_least_of_the_host_the_cgroup_and_the_shared_cap() {
    let mut fx = fx("mem-free");
    let cg = fx.land.cgroup.clone();
    assert_eq!(fx.land.memory_free_mb(), Ok(5500));
    std::fs::write(
        &fx.land.meminfo,
        "MemTotal: 1 kB\nMemAvailable: 10240000 kB\n",
    )
    .unwrap();
    assert_eq!(fx.land.memory_free_mb(), Ok(10000));
    std::fs::write(&fx.land.meminfo, "MemAvailable: lots kB\n").unwrap();
    assert_eq!(fx.land.memory_free_mb(), Ok(5500));
    std::fs::write(&fx.land.meminfo, "MemAvailable:\n").unwrap();
    assert!(fx.land.memory_free_mb().is_err());
    std::fs::write(&fx.land.meminfo, [0xff]).unwrap();
    assert_eq!(fx.land.memory_free_mb(), Ok(5500));
    std::fs::write(&fx.land.meminfo, "MemAvailable: 10240000 kB\n").unwrap();
    put(&cg, "memory.max", "max\n");
    assert_eq!(fx.land.memory_free_mb(), Ok(10000));
    // the file cache, active too, is free: what S2044 found counted as in use
    put(&cg, "memory.max", "8589934592\n");
    let stat = "anon 1073741824\nactive_file 5368709120\ninactive_file 1\n";
    put(&cg, "memory.stat", stat);
    put(&cg, "memory.current", "6442450945\n");
    assert_eq!(fx.land.memory_free_mb(), Ok(7168));
    assert_eq!(fx.land.cohort_jobs(), Ok((7, 7168)));
    // the shared limit and the containers' use of it, as the sampler wrote them
    std::fs::create_dir_all(&fx.land.slots).unwrap();
    write(&fx.land.slots, FILE, 8 << 30);
    write(&fx.land.slots, USED, 7 << 30);
    assert_eq!(fx.land.cohort_jobs(), Ok((2, 1024)));
    fx.land.cpus = None;
    std::fs::remove_dir_all(&fx.land.slots).unwrap();
    assert_eq!(fx.land.cohort_jobs(), Ok((2, 7168)));
    std::fs::write(&fx.land.meminfo, "MemAvailable:\n").unwrap();
    assert!(fx.land.cohort_jobs().is_err());
}
