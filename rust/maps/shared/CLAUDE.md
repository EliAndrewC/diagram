# `rust/maps/shared/` - what several of the map project's programs read alike

A library, which `rust/maps/tasks`, `checks` and `guards` are built on. No crate of the factory's is. Paths are under `src/`.

| file | look here when |
|---|---|
| `parked.rs`, `parked/` | the hamlet stages that wait for the GM: which are held, what a command, an edit or a task resumes, and the refusal |
| `switches.rs`, `switches/` | the research switch read: `open` or `deferred`, and what a missing or malformed record reads as. The lane's hold of the category `research` reads the entry's state itself (`rust/guard/shared/lane/src/pool_hold/category.rs`) |
| `research_boxes.rs` | the answers an open research box may carry: `deferred: UNRESEARCHED`, `none owed: <why>` |
