// `l7r-gate-land`: the gate's landing verbs. `lib.rs`'s `dispatch` decides, and `l7r_gate_program::main` prints its reply.

fn main() {
    l7r_gate_program::main(
        l7r_gate_program_land::NAME,
        &l7r_gate_program_land::dispatch,
    );
}
