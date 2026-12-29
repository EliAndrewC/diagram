// `karo-gate-land`: the gate's landing verbs. `lib.rs`'s `dispatch` decides, and `karo_gate_program::main` prints its reply.

fn main() {
    karo_gate_program::main(
        karo_gate_program_land::NAME,
        &karo_gate_program_land::dispatch,
    );
}
