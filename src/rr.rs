// ============================================================
// RR -- Round Robin
// ============================================================

use std::collections::VecDeque;
use crate::{Process, TickSnapshot, ProcessSnapshot, ProcStatus};

pub fn simulate(processes: &mut Vec<Process>, run_for: u32, quantum: u32) -> (Vec<String>, Vec<TickSnapshot>) {
    let mut log: Vec<String> = Vec::new();
    let mut snapshots: Vec<TickSnapshot> = Vec::new();
    let mut ready_queue: VecDeque<usize> = VecDeque::new();
    let mut current: Option<usize> = None;
    let mut quantum_counter: u32 = 0;

    // Sort processes by arrival time, then by input_order for stable ordering
    // We work with indices into the processes vec
    let n = processes.len();
    let mut wait_accumulated: Vec<u32> = vec![0; n];

    for tick in 0..run_for {
        // Step 1: Check for newly arrived processes, add to back of ready queue in input_order
        let mut arrivals: Vec<usize> = Vec::new();
        for i in 0..n {
            if processes[i].arrival == tick {
                arrivals.push(i);
            }
        }
        arrivals.sort_by_key(|&i| processes[i].input_order);
        for &i in &arrivals {
            log.push(format!("Time {:>3} : {} arrived", tick, processes[i].name));
            ready_queue.push_back(i);
        }

        // Step 2: Check quantum expiry for current process
        if let Some(idx) = current {
            if quantum_counter >= quantum {
                // Quantum expired -- preempt if process still has remaining work
                if processes[idx].remaining > 0 {
                    ready_queue.push_back(idx);
                }
                current = None;
                quantum_counter = 0;
            }
        }

        // Step 3: If CPU is idle, select next process from front of ready queue
        if current.is_none() {
            if let Some(idx) = ready_queue.pop_front() {
                current = Some(idx);
                quantum_counter = 0;
                if processes[idx].start_time.is_none() {
                    processes[idx].start_time = Some(tick);
                }
                log.push(format!(
                    "Time {:>3} : {} selected (burst {:>3})",
                    tick, processes[idx].name, processes[idx].remaining
                ));
            }
        }

        // Step 4: Run current process for 1 tick
        if let Some(idx) = current {
            processes[idx].remaining -= 1;
            quantum_counter += 1;

            // Step 5: If process finished
            if processes[idx].remaining == 0 {
                log.push(format!("Time {:>3} : {} finished", tick + 1, processes[idx].name));
                processes[idx].finish_time = Some(tick + 1);
                current = None;
                quantum_counter = 0;
            }
        } else {
            // Step 6: CPU is idle
            log.push(format!("Time {:>3} : Idle", tick));
        }

        // Accumulate wait: for each process that has arrived, is not running, and is not finished
        for i in 0..n {
            if tick >= processes[i].arrival
                && Some(i) != current
                && (processes[i].remaining > 0 || processes[i].finish_time.is_none())
            {
                wait_accumulated[i] += 1;
            }
        }

        // Build snapshot at end of tick
        let running = current.map(|idx| processes[idx].name.clone());
        let rq_names: Vec<String> = ready_queue.iter().map(|&idx| processes[idx].name.clone()).collect();
        let mut process_states: Vec<ProcessSnapshot> = Vec::with_capacity(n);
        for i in 0..n {
            let state = if processes[i].remaining == 0 && processes[i].finish_time.is_some() {
                ProcStatus::Finished
            } else if Some(i) == current {
                ProcStatus::Running
            } else if tick >= processes[i].arrival && processes[i].remaining > 0 {
                ProcStatus::Ready
            } else {
                ProcStatus::Waiting
            };
            process_states.push(ProcessSnapshot {
                name: processes[i].name.clone(),
                state,
                remaining: processes[i].remaining,
                burst: processes[i].burst,
                arrival: processes[i].arrival,
                wait: wait_accumulated[i],
            });
        }
        snapshots.push(TickSnapshot {
            running,
            ready_queue: rq_names,
            process_states,
        });
    }

    (log, snapshots)
}
