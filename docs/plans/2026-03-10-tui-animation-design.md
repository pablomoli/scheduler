# TUI Animation Design

## Overview

Add an animated terminal UI to the scheduler using ratatui + crossterm.
Activated with `--tui` flag. The `.out` file is always written regardless.

## Layout

```
+----------------------------------------------+
|  [Algorithm: SJF]    Tick: 12/60    Speed: 1x |
+-------------------+--------------------------+
|                   |                          |
|   Gantt Chart     |    Process Table         |
|                   |                          |
+-------------------+--------------------------+
|  Ready Queue      |   Event Log              |
+-------------------+--------------------------+
|  [Space] Pause  [Arrows] Speed  [Q] Quit     |
+----------------------------------------------+
```

## Panels

1. Header: algorithm name, tick counter, speed indicator
2. Gantt chart: horizontal bars per process, colored, scrolls right
3. Process table: Name, State, Remaining, Wait, Turnaround, Response
4. Ready queue: visual queue of process names in order
5. Event log: scrolling, most recent at top
6. Controls bar: keybinding hints

## Controls

- Space: pause/resume
- Up/Down arrows: speed up/slow down (100ms steps, 50ms-2000ms)
- Right arrow: step forward one tick (when paused)
- Q: quit

## Architecture

- Simulation runs first, collects per-tick state snapshots
- TUI replays snapshots with configurable delay
- Existing scheduler code unchanged
- New module: src/tui.rs
- Dependencies: ratatui, crossterm

## Binary behavior

- `scheduler-gpt input.in` -- writes .out only
- `scheduler-gpt input.in --tui` -- writes .out then launches TUI
