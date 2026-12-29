// `karo-gate-lane`, the gate's lane verbs: `lib::dispatch` decides and `karo_gate_program::main` prints its reply.

fn main() {
    karo_gate_program::main(
        karo_gate_program_lane::NAME,
        &karo_gate_program_lane::dispatch,
    );
}
