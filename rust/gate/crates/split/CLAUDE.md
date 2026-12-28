# `split` - the factory told apart from the map project

`make split-count` (F532): which side each tracked file is on, by the lists of `.settings/split/`. Under `src/`:

| file | look here when |
|---|---|
| `sides.rs` | how a side is found from the lists, and what a list is refused for |
| `count.rs` | what `make split-count` counts and prints |
