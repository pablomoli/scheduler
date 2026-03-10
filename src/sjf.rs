// ============================================================
// SJF -- Preemptive Shortest Job First
// Agent: implement simulate() below. Do NOT modify other files.
// ============================================================

use crate::Process;

pub fn simulate(processes: &mut Vec<Process>, run_for: u32) -> Vec<String> {
    let mut log: Vec<String> = Vec::new();
    // Index of the currently running process (None if CPU is idle)
    let mut running: Option<usize> = None;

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
    }

    log
}
