// `karo-gate-checks`: the gate's program for the checks - `lib::dispatch` decides; `karo_gate_program::main` prints its reply.

fn main() {
    karo_gate_program::main(
        karo_gate_program_checks::NAME,
        &karo_gate_program_checks::dispatch,
    );
}
