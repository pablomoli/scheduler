# Input / Output Specification

## Input File Format (`.in`)

### Example

```
processcount 3  # Read 3 processes
runfor 20       # Run for 20 time units
use sjf
process name A arrival 0 burst 5
process name B arrival 1 burst 4
process name C arrival 4 burst 2
end
```

### Directives

| Directive | Description |
|---|---|
| `processcount <n>` | Number of processes |
| `runfor <n>` | Total simulation time (ticks) |
| `use <algo>` | Algorithm: `fcfs`, `sjf`, or `rr` |
| `quantum <n>` | Time slice length — **required if and only if `use rr`** |
| `process name <N> arrival <t> burst <b>` | Define a process |
| `end` | End-of-file marker |

### Process Parameters

| Parameter | Description |
|---|---|
| `name` | Any valid string identifier |
| `arrival` | The tick at which the process enters the ready queue |
| `burst` | Total CPU time required |

### Validation Rules

- If `use` is `rr` and `quantum` is absent → print error and exit:
  ```
  Error: Missing quantum parameter when use is 'rr'
  ```
- If any required parameter is missing → print error and exit:
  ```
  Error: Missing parameter <parameter>.
  ```
- If no input file is given → print and exit:
  ```
  Usage: scheduler-gpt <input file>
  ```

---

## Output File Format (`.out`)

### Example (matches the example input above)

```
3 processes
Using preemptive Shortest Job First
Time   0 : A arrived
Time   0 : A selected (burst   5)
Time   1 : B arrived
Time   4 : C arrived
Time   5 : A finished
Time   5 : C selected (burst   2)
Time   7 : C finished
Time   7 : B selected (burst   4)
Time  11 : B finished
Time  11 : Idle
Time  12 : Idle
Time  13 : Idle
Time  14 : Idle
Time  15 : Idle
Time  16 : Idle
Time  17 : Idle
Time  18 : Idle
Time  19 : Idle
Finished at time  20

A wait   0 turnaround   5 response   0
B wait   6 turnaround  10 response   6
C wait   1 turnaround   3 response   1
```

### Output Rules

1. **Header line:** `<n> processes`
2. **Algorithm line:**
   - FCFS → `Using First Come First Served`
   - SJF  → `Using preemptive Shortest Job First`
   - RR   → `Using Round-Robin`
3. **Quantum line (RR only):** `Quantum <n>` immediately after the algorithm line
4. **Event lines** — emit one line per event at each tick:
   - Arrival: `Time <t> : <name> arrived`
   - Selected: `Time <t> : <name> selected (burst <remaining>)`
   - Finished: `Time <t> : <name> finished`
   - Idle CPU: `Time <t> : Idle`
   - Multiple events at the same tick are each printed on their own line
5. **Final tick line:** `Finished at time <runfor>`
6. **Blank line** between the tick log and the per-process summary
7. **Per-process summary** (one line each, alphabetical or arrival order):
   ```
   <name> wait <w> turnaround <t> response <r>
   ```
8. **Unfinished processes:** If a process did not complete within `runfor`, print:
   ```
   <name> did not finish
   ```
   instead of the normal wait/turnaround/response line.

### Alignment

Right-justification of numbers is **recommended but not required**. Simple space-separated output is acceptable.

---

## Algorithm Descriptions

### FCFS — First Come, First Served
- Non-preemptive.
- Processes are scheduled in arrival order.
- Ties in arrival time: schedule in order listed in the input.

### SJF — Preemptive Shortest Job First
- At every tick, the ready process with the **shortest remaining burst** is selected.
- If a new process arrives with a shorter remaining burst than the currently running process, the current process is preempted immediately.
- Ties in remaining burst: prefer the process that arrived first (or was listed first).

### RR — Round Robin
- Each process runs for up to `quantum` ticks before being preempted.
- Preempted processes re-enter the **back** of the ready queue.
- A newly arriving process that arrives exactly when a quantum expires joins the back of the queue **after** the preempted process (arrival before re-queue).
- Ties at arrival: schedule in input order.
