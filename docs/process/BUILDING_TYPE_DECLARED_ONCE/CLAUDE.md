What a type of building must have is declared once, and its table and checks read that

- `declared_once`: `map-data/buildings/types.json` alone says what each sheet of a type must hold, its sizes and its checks; `rust/building_maps/src/types.rs` refuses a malformed one.
- `table_written`: `make building-programs` writes each table into `map-data/buildings/programs/<tier>.md`. `CHECK=1`, in `make quick`, fails on a stale one, and the way out is to run it.
- `no_tier_in_code`: no type is named in the engine. The one list is the claims tools', which names each program as a document.

**Asked too**: `map-data/buildings/new-type.md` puts these to each new type.
