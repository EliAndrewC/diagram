// `karo-gate-rest`: `lib::dispatch` decides, and `karo_gate_program::main` prints its reply.

fn main() {
    karo_gate_program::main(
        karo_gate_program_rest::NAME,
        &karo_gate_program_rest::dispatch,
    );
}
