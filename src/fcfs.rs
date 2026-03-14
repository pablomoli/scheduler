// ============================================================
// FCFS -- First Come First Served (non-preemptive)
// Agent: implement simulate() below. Do NOT modify other files.
// ============================================================

use crate::{Process, TickSnapshot, ProcessSnapshot, ProcStatus};

pub fn simulate(processes: &mut Vec<Process>, run_for: u32) -> (Vec<String>, Vec<TickSnapshot>) {
    use std::collections::VecDeque;

    let mut log: Vec<String> = Vec::new();
    let mut snapshots: Vec<TickSnapshot> = Vec::new();
    let mut ready_queue: VecDeque<usize> = VecDeque::new();
    let mut running: Option<usize> = None;

    // Sort process indices by arrival time, breaking ties by input_order.
    let mut sorted_indices: Vec<usize> = (0..processes.len()).collect();
    sorted_indices.sort_by(|&a, &b| {
        processes[a]
            .arrival
            .cmp(&processes[b].arrival)
            .then(processes[a].input_order.cmp(&processes[b].input_order))
    });

    // Track cumulative wait ticks per process.
    let mut wait_ticks: Vec<u32> = vec![0; processes.len()];

    for tick in 0..run_for {
        // 1. Check for newly arrived processes in input_order.
        for &idx in &sorted_indices {
            if processes[idx].arrival == tick {
                log.push(format!("Time {:>3} : {} arrived", tick, processes[idx].name));
                ready_queue.push_back(idx);
            }
        }

        // 2. If CPU is idle, select the next process from the ready queue.
        if running.is_none() {
            if let Some(idx) = ready_queue.pop_front() {
                running = Some(idx);
                if processes[idx].start_time.is_none() {
                    processes[idx].start_time = Some(tick);
                }
                log.push(format!(
                    "Time {:>3} : {} selected (burst {:>3})",
                    tick, processes[idx].name, processes[idx].remaining
                ));
            }
        }

        // 3. Run the current process for 1 tick.
        if let Some(idx) = running {
            processes[idx].remaining -= 1;

            // 4. If the process finishes, log it and free the CPU.
            if processes[idx].remaining == 0 {
                processes[idx].finish_time = Some(tick + 1);
                log.push(format!(
                    "Time {:>3} : {} finished",
                    tick + 1,
                    processes[idx].name
                ));
                running = None;
            }
        } else {
            // 5. CPU is idle this tick.
            log.push(format!("Time {:>3} : Idle", tick));
        }

        // Accumulate wait ticks for processes that have arrived, are not
        // running, and are not finished.
        for i in 0..processes.len() {
            if tick >= processes[i].arrival
                && processes[i].remaining > 0
                && running != Some(i)
            {
                wait_ticks[i] += 1;
            }
        }

        // Build the snapshot for this tick.
        let running_name = running.map(|idx| processes[idx].name.clone());

        let ready_names: Vec<String> = ready_queue
            .iter()
            .map(|&idx| processes[idx].name.clone())
            .collect();

        let process_states: Vec<ProcessSnapshot> = processes
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let state = if p.remaining == 0 {
                    ProcStatus::Finished
                } else if running == Some(i) {
                    ProcStatus::Running
                } else if tick >= p.arrival {
                    ProcStatus::Ready
                } else {
                    ProcStatus::Waiting
                };

                ProcessSnapshot {
                    name: p.name.clone(),
                    state,
                    remaining: p.remaining,
                    burst: p.burst,
                    arrival: p.arrival,
                    wait: wait_ticks[i],
                }
            })
            .collect();

        snapshots.push(TickSnapshot {
            running: running_name,
            ready_queue: ready_names,
            process_states,
        });
    }

    (log, snapshots)
}
