// ============================================================
// SJF -- Preemptive Shortest Job First
// Agent: implement simulate() below. Do NOT modify other files.
// ============================================================

use crate::{Process, TickSnapshot, ProcessSnapshot, ProcStatus};

pub fn simulate(processes: &mut Vec<Process>, run_for: u32) -> (Vec<String>, Vec<TickSnapshot>) {
    let mut log: Vec<String> = Vec::new();
    let mut snapshots: Vec<TickSnapshot> = Vec::new();
    // Index of the currently running process (None if CPU is idle)
    let mut running: Option<usize> = None;
    // Accumulated wait ticks per process
    let mut wait_accumulated: Vec<u32> = vec![0; processes.len()];

    for tick in 0..run_for {
        // 1. Check for newly arrived processes, in input_order
        let mut arrivals: Vec<usize> = (0..processes.len())
            .filter(|&i| processes[i].arrival == tick)
            .collect();
        arrivals.sort_by_key(|&i| processes[i].input_order);
        for &i in &arrivals {
            log.push(format!("Time {:>3} : {} arrived", tick, processes[i].name));
        }

        // 2. Find the ready process with shortest remaining burst
        let mut best: Option<usize> = None;
        for i in 0..processes.len() {
            if processes[i].arrival <= tick
                && processes[i].remaining > 0
                && processes[i].finish_time.is_none()
            {
                best = Some(match best {
                    None => i,
                    Some(b) => {
                        if (processes[i].remaining, processes[i].arrival, processes[i].input_order)
                            < (processes[b].remaining, processes[b].arrival, processes[b].input_order)
                        {
                            i
                        } else {
                            b
                        }
                    }
                });
            }
        }

        // 3. If selected process differs from currently running, log "selected"
        if let Some(idx) = best {
            if running != Some(idx) {
                if processes[idx].start_time.is_none() {
                    processes[idx].start_time = Some(tick);
                }
                log.push(format!(
                    "Time {:>3} : {} selected (burst {:>3})",
                    tick, processes[idx].name, processes[idx].remaining
                ));
                running = Some(idx);
            }

            // 4. Run for 1 tick
            processes[idx].remaining -= 1;

            // 5. If finished, log it and record finish_time
            if processes[idx].remaining == 0 {
                processes[idx].finish_time = Some(tick + 1);
                log.push(format!(
                    "Time {:>3} : {} finished",
                    tick + 1, processes[idx].name
                ));
                running = None;
            }
        } else {
            // 6. No process ready -- CPU is idle
            log.push(format!("Time {:>3} : Idle", tick));
            running = None;
        }

        // Accumulate wait: for each process that has arrived, is not running,
        // and is not finished, increment its wait counter.
        for i in 0..processes.len() {
            if processes[i].arrival <= tick
                && running != Some(i)
                && processes[i].remaining > 0
                && processes[i].finish_time.is_none()
            {
                wait_accumulated[i] += 1;
            }
        }

        // Build the TickSnapshot for this tick
        let running_name = running.map(|idx| processes[idx].name.clone());

        // Ready queue: all processes that have arrived, are not finished,
        // are not the running process, and have remaining > 0,
        // sorted by (remaining, arrival, input_order).
        let mut ready_indices: Vec<usize> = (0..processes.len())
            .filter(|&i| {
                processes[i].arrival <= tick
                    && processes[i].remaining > 0
                    && processes[i].finish_time.is_none()
                    && running != Some(i)
            })
            .collect();
        ready_indices.sort_by_key(|&i| {
            (processes[i].remaining, processes[i].arrival, processes[i].input_order)
        });
        let ready_queue: Vec<String> = ready_indices
            .iter()
            .map(|&i| processes[i].name.clone())
            .collect();

        // Process states for every process
        let process_states: Vec<ProcessSnapshot> = (0..processes.len())
            .map(|i| {
                let state = if tick < processes[i].arrival {
                    ProcStatus::Waiting
                } else if running == Some(i) {
                    ProcStatus::Running
                } else if processes[i].remaining == 0 {
                    ProcStatus::Finished
                } else if processes[i].arrival <= tick && processes[i].remaining > 0 {
                    ProcStatus::Ready
                } else {
                    ProcStatus::Waiting
                };

                ProcessSnapshot {
                    name: processes[i].name.clone(),
                    state,
                    remaining: processes[i].remaining,
                    burst: processes[i].burst,
                    arrival: processes[i].arrival,
                    wait: wait_accumulated[i],
                }
            })
            .collect();

        snapshots.push(TickSnapshot {
            running: running_name,
            ready_queue,
            process_states,
        });
    }

    (log, snapshots)
}
