# Process Scheduler — Rust Implementation

## Project Overview

Implement a process scheduling simulator in Rust that supports three algorithms:
- **FCFS** — First Come, First Served (also called FIFO)
- **SJF** — Preemptive Shortest Job First
- **RR** — Round Robin (with configurable quantum)

The program reads a `.in` input file, simulates CPU scheduling tick-by-tick, and writes a `.out` output file.

---

## Project Structure

```
.
├── README.md          ← This file (setup & overview)
├── SPEC.md            ← Input/output format specification
├── RUBRIC.md          ← Grading rubric
├── testcases/         ← All provided test input/output files
│   ├── *.in
│   └── *.out
└── src/
    └── main.rs        ← Your Rust implementation
```

---

## Setup & Build

### Prerequisites
- Rust toolchain installed (`rustup`, `cargo`)
- If not installed: https://rustup.rs

### Initialize the project
```bash
cargo new scheduler-gpt
cd scheduler-gpt
```

### Build
```bash
cargo build --release
```

### Run
```bash
cargo run -- testcases/some_test.in
# or after building:
./target/release/scheduler-gpt testcases/some_test.in
```

The program reads `<input>.in` and writes `<input>.out` in the same directory as the input file.

---

## Implementation Requirements

### Binary name
The compiled binary should be named `scheduler-gpt`.

### Command-line usage
```
scheduler-gpt <input_file>
```
- The input filename must have the `.in` extension.
- Output is written to the same base name with `.out`.

### Error handling (must exit with a message)
| Condition | Message |
|---|---|
| No input file provided | `Usage: scheduler-gpt <input file>` |
| Missing `processcount` | `Error: Missing parameter processcount.` |
| Missing `runfor` | `Error: Missing parameter runfor.` |
| Missing `use` | `Error: Missing parameter use.` |
| `use rr` but no `quantum` | `Error: Missing quantum parameter when use is 'rr'` |

---

## Metrics to Compute (per process)

| Metric | Definition |
|---|---|
| **Turnaround time** | Finish time − Arrival time |
| **Wait time** | Turnaround time − Burst time |
| **Response time** | First time selected − Arrival time |

---

## Testing

Compare your `.out` files against the expected outputs in `testcases/`:

```bash
diff testcases/expected.out testcases/expected_your.out
```

A helper script approach:
```bash
for f in testcases/*.in; do
    cargo run -- "$f"
    diff "${f%.in}.out" "expected/${f##*/%.in}.out"
done
```
