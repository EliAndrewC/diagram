// What the guards' hooks and the gate's crates read at the very bottom: text, JSON, regexes, the environment, the shell's shape, a word's braces, a variable's room, how a
// command names its program, the names the crates share, the repository's layout, the map data's two names, where a measurement stands, where the tools' logs stand and the builder pool's registry. It starts no process
// and builds on none of the other shared crates.

pub mod braces;
pub mod builder_pool;
pub mod env;
pub mod given_times;
pub mod kept_text;
pub mod layout;
pub mod logs_dir;
pub mod lossy;
pub mod makefile;
pub mod map_data;
pub mod measurements;
pub mod names;
pub mod py_text;
pub mod pyjson;
pub mod regex;
pub mod room;
pub mod session_claims;
pub mod settings_dir;
pub mod settings_file;
pub mod shape;
pub mod spelled;
