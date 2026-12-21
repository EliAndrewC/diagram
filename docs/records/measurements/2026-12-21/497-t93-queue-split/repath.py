# 497 T93: every .rs under rust/ re-pathed for the event log's move; each Cargo.toml then given the crates its sources name
import os, re, sys
R = sys.argv[1]
AG = "agent_builder|page_session_brief|page_session_listed|builder_brief|session_dispatched"
changed = []
for b, ds, fs in os.walk(f"{R}/rust"):
    if "/target" in b:
        continue
    for f in fs:
        if not f.endswith(".rs"):
            continue
        p = os.path.join(b, f)
        s = open(p).read()
        t = s.replace("l7r_queue::guards::event_log_hooks", "l7r_event_log::guards::event_log_hooks")
        t = re.sub(rf"l7r_queue::guards::set_down_hooks::({AG})\b", r"l7r_event_log::agents::\1", t)
        t = t.replace("use l7r_queue::guards::set_down_hooks::{builder_brief, page_session_brief};",
                      "use l7r_event_log::agents::{builder_brief, page_session_brief};")
        t = t.replace("pub use l7r_queue::guards::{event_log_hooks, set_down_hooks};",
                      "pub use l7r_event_log::guards::event_log_hooks;\npub use l7r_queue::guards::set_down_hooks;")
        if t != s:
            open(p, "w").write(t)
            changed.append(os.path.relpath(p, R))
print("\n".join(changed))
