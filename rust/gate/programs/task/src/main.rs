// `karo-gate-task`: the gate's task verbs - `lib::dispatch` decides; `karo_gate_program::main` prints its reply.

fn main() {
    karo_gate_program::main(
        karo_gate_program_task::NAME,
        &karo_gate_program_task::dispatch,
    );
}
