# Claude Code — Implementation Instructions

This file gives Claude Code the context it needs to implement the scheduler correctly.  
Read `SPEC.md` for the full input/output format. Read `RUBRIC.md` for grading criteria.

---

## Task

Implement a CPU process scheduler simulator in **Rust** as a single binary named `scheduler-gpt`.

---

## Functional Requirements

### CLI
```
scheduler-gpt <input_file.in>
```
- Reads `<input_file.in>`
- Writes output to `<input_file.out>` (same directory, same base name, `.out` extension)
- If no argument is provided, print `Usage: scheduler-gpt <input file>` and exit

### Algorithms to implement

| `use` value | Algorithm |
|---|---|
| `fcfs` | First Come First Served (non-preemptive) |
| `sjf` | Preemptive Shortest Job First |
| `rr` | Round Robin with `quantum` time slice |

### Data structures needed
- A `Process` struct with at minimum: `name`, `arrival`, `burst`, `remaining`, `start_time` (Option), `finish_time` (Option)
- A ready queue appropriate to each algorithm (VecDeque for RR/FCFS, BinaryHeap or sorted Vec for SJF)

### Tick-by-tick simulation
The simulation runs from tick `0` to tick `runfor - 1` (inclusive), then prints `Finished at time <runfor>`.

At each tick:
1. Check for newly arrived processes → log `arrived`
2. Apply preemption logic if needed (SJF, RR quantum expiry)
3. Select next process if CPU is idle → log `selected`
4. Advance the running process by 1 tick
5. If process finishes → log `finished`, record finish time
6. If CPU is idle → log `Idle`

### Tie-breaking
- **FCFS / RR arrivals:** preserve input order
- **SJF:** shortest remaining burst; break ties by earliest arrival, then input order

---

## Output Format

See `SPEC.md` for the exact format. Key points:

```
<n> processes
Using <algorithm name>
[Quantum <q>]           ← RR only
Time  <t> : <name> arrived
Time  <t> : <name> selected (burst  <remaining>)
Time  <t> : <name> finished
Time  <t> : Idle
Finished at time  <runfor>

<name> wait <w> turnaround <tt> response <r>
<name> did not finish     ← if process never completed
```

Algorithm display names:
- `fcfs` → `Using First Come First Served`
- `sjf`  → `Using preemptive Shortest Job First`
- `rr`   → `Using Round-Robin`

---

## Error Messages (print to stdout, then exit)

```
Usage: scheduler-gpt <input file>
Error: Missing parameter processcount.
Error: Missing parameter runfor.
Error: Missing parameter use.
Error: Missing quantum parameter when use is 'rr'
```

---

## Test Cases

All test cases are in `./testcases/`. Each `.in` file has a matching `.out` file with the expected output.

Run your binary against each `.in` and diff against the corresponding `.out`:

```bash
cargo build --release
for f in testcases/*.in; do
    ./target/release/scheduler-gpt "$f"
    diff "${f%.in}.out" "expected_${f##*/}"
done
```

---

## Suggested Cargo.toml

```toml
[package]
name = "scheduler-gpt"
version = "0.1.0"
edition = "2021"

[[bin]]
name = "scheduler-gpt"
path = "src/main.rs"
```

No external crates are required. The standard library (`std::collections::VecDeque`, `BinaryHeap`, file I/O) is sufficient.

---

## Implementation Order

1. Argument parsing + file I/O skeleton
2. Input parser (read all directives, validate, error on missing params)
3. FCFS scheduler
4. SJF preemptive scheduler
5. Round Robin scheduler
6. Metrics calculation (wait, turnaround, response)
7. Output formatting
8. Test against all files in `./testcases/`
