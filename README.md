# scheduler-gpt

A CPU process scheduler simulator in Rust supporting three algorithms:
- **FCFS** -- First Come, First Served (non-preemptive)
- **SJF** -- Preemptive Shortest Job First
- **RR** -- Round Robin (with configurable quantum)

Reads a `.in` input file, simulates CPU scheduling tick-by-tick, and writes a `.out` output file. Optionally launches an animated terminal UI for visualization.

## Build

```bash
cargo build --release
```

## Usage

```bash
# Standard mode: writes output to <input>.out
scheduler-gpt testcases/c5-rr.in

# TUI mode: writes output then launches animated visualization
scheduler-gpt testcases/c5-rr.in --tui
```

## TUI Controls

| Key | Action |
|---|---|
| Space | Pause / resume |
| Up / Down | Speed up / slow down |
| Right / Left | Step forward / back (when paused) |
| Q | Quit |

The TUI displays a Gantt chart, process table with live metrics, ready queue visualization, and a scrolling event log.

## Project Structure

```
src/
  main.rs    -- CLI, parser, output formatting
  fcfs.rs    -- First Come First Served scheduler
  sjf.rs     -- Preemptive Shortest Job First scheduler
  rr.rs      -- Round Robin scheduler
  tui.rs     -- Animated terminal UI (ratatui)
testcases/   -- .in files and expected .out files
docs/plans/  -- Design documents
```

## Error Handling

| Condition | Message |
|---|---|
| No input file provided | `Usage: scheduler-gpt <input file>` |
| Missing `processcount` | `Error: Missing parameter processcount.` |
| Missing `runfor` | `Error: Missing parameter runfor.` |
| Missing `use` | `Error: Missing parameter use.` |
| `use rr` but no `quantum` | `Error: Missing quantum parameter when use is 'rr'` |

## Metrics (per process)

| Metric | Definition |
|---|---|
| Turnaround | Finish time - Arrival time |
| Wait | Turnaround - Burst time |
| Response | First time selected - Arrival time |

## Testing

```bash
for f in testcases/*.in; do
    cargo run --quiet -- "$f"
    diff "${f%.in}.out" "expected_output/${f##*/}"
done
```

See `SPEC.md` for the full input/output format and `RUBRIC.md` for grading criteria.
