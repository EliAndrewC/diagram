//! A sampler on code its tools' build has moved past (470 T32): the shared tools' build lives at `good.<commit>/l7r-gate` beside a
//! `good` link that each build moves, and a sampler's own path (`current_exe`, the kernel's link resolved) named the versioned file
//! no build writes again - so pid 19106, started 2026-12-02T02:02:57Z from `good.93f514a8c3`, never ran 470 T25's build and wrote no
//! `mem_use` in any of its samples. The loop follows the `good` link; a start finding a sampler whose program is deleted replaces it.

use std::path::Path;

use super::super::{stable, verb, PID};
use super::{lines, looped, put, real, words, world};

/// The tools' directory under `dir`: `good.<sha>/l7r-gate` built and `good` linked to it.
fn build(tools: &Path, sha: &str) -> std::path::PathBuf {
    let bin = tools.join(format!("good.{sha}/l7r-gate"));
    put(&bin, &format!("the build of {sha}"));
    let link = tools.join("good");
    let _ = std::fs::remove_file(&link);
    std::os::unix::fs::symlink(format!("good.{sha}"), &link).unwrap();
    bin
}

#[test]
fn a_sampler_on_a_versioned_tools_build_runs_the_next_build_the_good_link_names() {
    let (dir, mut env) = world("stale-good");
    let tools = dir.join("tools");
    let old = build(&tools, "aaa");
    std::fs::hard_link(&old, env.proc.join("self/exe")).unwrap();
    // what `current_exe` gives: the versioned file, the link resolved
    env.exe = Some(old.clone());
    env.max_s = 30;
    let mut naps = 0;
    looped(&env, &mut |_| {
        naps += 1;
        if naps == 1 {
            build(&tools, "bbb");
        }
    });
    let argv = format!(
        "{} measure sampler run --common {} --first 1795694400",
        tools.join("good/l7r-gate").display(),
        env.common.display()
    );
    assert_eq!(lines(&env.common.join("exec-argv")), [argv]);
    // the path the loop watches: the link's where the program sits under it, else the program's own
    assert_eq!(stable(&old), tools.join("good/l7r-gate"));
    let elsewhere = dir.join("bin/l7r-gate");
    assert_eq!(stable(&elsewhere), elsewhere);
    let unlinked = dir.join("lone/good.ccc/l7r-gate");
    assert_eq!(stable(&unlinked), unlinked);
}

#[test]
fn a_start_replaces_a_running_sampler_whose_program_was_deleted() {
    let (dir, mut env) = real("stale-start");
    // its stand-in copies `sleep` before it names itself: under a coverage run's load that `cp` outlasted the 3 s default (lane-257,
    // its `cp` still running at the run's end), so this world waits up to 30 s - a poll, ended at the pid file's write
    env.wait_tenths = 300;
    // a stand-in that names itself, then runs a copy of `sleep` that is deleted under it. The copy is made by `cp` inside the
    // stand-in, never by this test process: a file this process holds open for writing is inherited by whatever child a parallel
    // test forks in that moment, and the stand-in's exec of it then fails `Text file busy` (ETXTBSY) - the stand-in exits, its
    // pid file names a zombie and the first start reads not written (r134: 3 of 53 full runs of the crate under load)
    let copy = dir.join("old/sleep");
    std::fs::create_dir_all(copy.parent().unwrap()).unwrap();
    let script =
        "p=$1; cp /bin/sleep \"$p\"; set -- $(sed 's/.*) //' /proc/$$/stat); echo \"$$ ${20}\" > \"$0\"; exec \"$p\" 60";
    let pidfile = env.common.join(PID).to_string_lossy().into_owned();
    let old_worker = std::mem::replace(
        &mut env.worker,
        words(&["sh", "-c", script, &pidfile, &copy.to_string_lossy()]),
    );
    let first = verb(&words(&["start"]), &env);
    assert_eq!(first.code, 0, "{}", first.stderr);
    let old = super::super::running(&env).unwrap();
    // its own program, until the exec lands
    let on_copy = (0..250).any(|_| {
        std::thread::sleep(std::time::Duration::from_millis(20));
        std::fs::read_link(format!("/proc/{old}/exe")).is_ok_and(|p| p == copy)
    });
    assert!(on_copy);
    // its program still there: one is running
    let again = verb(&words(&["start"]), &env);
    assert!(
        again.stderr.starts_with("sampler: one is running"),
        "{}",
        again.stderr
    );
    std::fs::remove_file(&copy).unwrap();
    env.worker = old_worker;
    let r = verb(&words(&["start"]), &env);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        r.stderr.starts_with(&format!("sampler: the one running (pid {old}) runs a program since deleted - a build replaced it: stopped, a new one started\nsampler: started (pid ")),
        "{}",
        r.stderr
    );
    let new = super::super::running(&env).unwrap();
    assert_ne!(new, old);
    // 468 T189: the old one ended, not left running beside the new (its TERM by kill(2), never a `kill` program that cannot start
    // at the container's process limit); gone, or a zombie until reaped (one look every 20 ms, for 5 s at most)
    let ended = (0..250).any(|_| {
        std::thread::sleep(std::time::Duration::from_millis(20));
        super::super::began(&env.proc, old).is_none()
    });
    assert!(ended);
    let log = lines(&env.common.join(super::super::DIR).join("sampler.log"));
    assert!(
        log.iter().any(|l| l.ends_with(&format!(
            "pid {old} stopped: its program was deleted (a build replaced it; 470 T32)"
        ))),
        "{log:?}"
    );
    assert_eq!(verb(&words(&["stop"]), &env).code, 0);
}
