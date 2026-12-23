// A HAND BRIEF INTO A TREE WHOSE HOLDER IS ALIVE IS REFUSED (477 T489): at 14:26:53Z on 2026-12-13 the session briefed repair r497
// (477 T440) into b4 a second time while its first builder (`a10d640d6a839a86a`, briefed 14:01:04Z) still wrote its transcript, to
// 14:48Z - `make builder-status` had said nothing was live - so two builders worked one tree. A brief whose tasks a pool tree
// already holds is refused where a builder of the asking session (`CLAUDE_CODE_SESSION_ID`) whose brief names that tree moved its
// transcript within `l7r_lane::builder_brief::live::LIVE_SECS`; `HOLDER_OK` its escape. The lane's runner's own brief is no hand
// brief (477 T484 holds the session's brief over the runner's builder).

use std::path::Path;
use std::time::{Duration, SystemTime};

use l7r_base::builder_pool;
use l7r_lane::builder_brief::live::{live, session_dir, LIVE_SECS};

use crate::builder_tree::Env;

// The note a brief of `key`'s `tasks` carries, empty where no live builder of the session holds their tree, or the refusal.
// PROCESS: BUILDER_BRIEF_FROM_TOOLING.one_builder_a_tree
pub fn holder(key: &str, tasks: &[String], common: &Path, env: &Env) -> Result<String, String> {
    if env.lane_agent {
        return Ok(String::new());
    }
    let pool = builder_pool::read(common);
    let Some(held) = pool
        .iter()
        .find(|t| !t.free() && t.feature == key && tasks.iter().any(|x| t.tasks.contains(x)))
    else {
        return Ok(String::new());
    };
    let Some(dir) = session_dir(&env.config, &env.session) else {
        return Ok(String::new());
    };
    let found = live(&dir, Duration::from_secs(LIVE_SECS), SystemTime::now());
    let Some(b) = found.iter().find(|b| b.marker.tree == held.tree) else {
        return Ok(String::new());
    };
    if l7r_base::escape::enough(&env.holder_ok) {
        return Ok(format!(
            "builder-brief: {} is held by a live builder of this session, {}; briefed again on HOLDER_OK: {}\n",
            held.tree.display(),
            b.id,
            env.holder_ok
        ));
    }
    Err(format!(
        "builder-brief: refused - {} is held for {key} {} by a live builder of this session, {} (its transcript moved {} s ago): a second brief would start a second builder in its tree (r497, 2026-12-13). Wait for its report or SendMessage it; only where it is gone: HOLDER_OK=\"<why, two words or more>\"\n",
        held.tree.display(),
        held.tasks.join(","),
        b.id,
        b.silent.as_secs()
    ))
}
