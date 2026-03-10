use std::env;
use std::fs;
use std::path::Path;

mod fcfs;
mod sjf;
mod rr;

#[derive(Debug, Clone)]
struct Process {
    name: String,
    arrival: u32,
    burst: u32,
    remaining: u32,
    start_time: Option<u32>,
    finish_time: Option<u32>,
    input_order: usize,
}

#[derive(Debug)]
enum Algorithm {
    Fcfs,
    Sjf,
    Rr,
}

#[derive(Debug)]
struct SimConfig {
    process_count: u32,
    run_for: u32,
    algorithm: Algorithm,
    quantum: Option<u32>,
    processes: Vec<Process>,
}

fn parse_input(input: &str) -> SimConfig {
    let mut process_count: Option<u32> = None;
    let mut run_for: Option<u32> = None;
    let mut algorithm: Option<Algorithm> = None;
    let mut quantum: Option<u32> = None;
    let mut processes: Vec<Process> = Vec::new();

    for line in input.lines() {
        let line = line.split('#').next().unwrap().trim();
        if line.is_empty() {
            continue;
        }

        let tokens: Vec<&str> = line.split_whitespace().collect();
        if tokens.is_empty() {
            continue;
        }

        match tokens[0] {
            "processcount" => {
                process_count = Some(tokens[1].parse().expect("Invalid processcount"));
            }
            "runfor" => {
                run_for = Some(tokens[1].parse().expect("Invalid runfor"));
            }
            "use" => {
                algorithm = Some(match tokens[1] {
                    "fcfs" => Algorithm::Fcfs,
                    "sjf" => Algorithm::Sjf,
                    "rr" => Algorithm::Rr,
                    other => panic!("Unknown algorithm: {}", other),
                });
            }
            "quantum" => {
                quantum = Some(tokens[1].parse().expect("Invalid quantum"));
            }
            "process" => {
                let mut name = None;
                let mut arrival = None;
                let mut burst = None;

                let mut i = 1;
                while i < tokens.len() {
                    match tokens[i] {
                        "name" => { name = Some(tokens[i + 1].to_string()); i += 2; }
                        "arrival" => { arrival = Some(tokens[i + 1].parse().expect("Invalid arrival")); i += 2; }
                        "burst" => { burst = Some(tokens[i + 1].parse().expect("Invalid burst")); i += 2; }
                        _ => { i += 1; }
                    }
                }

                let burst_val = burst.expect("Missing burst for process");
                processes.push(Process {
                    name: name.expect("Missing name for process"),
                    arrival: arrival.expect("Missing arrival for process"),
                    burst: burst_val,
                    remaining: burst_val,
                    start_time: None,
                    finish_time: None,
                    input_order: processes.len(),
                });
            }
            "end" => break,
            _ => {}
        }
    }

    if process_count.is_none() {
        println!("Error: Missing parameter processcount.");
        std::process::exit(1);
    }
    if run_for.is_none() {
        println!("Error: Missing parameter runfor.");
        std::process::exit(1);
    }
    if algorithm.is_none() {
        println!("Error: Missing parameter use.");
        std::process::exit(1);
    }

    let algo = algorithm.unwrap();
    if matches!(algo, Algorithm::Rr) && quantum.is_none() {
        println!("Error: Missing quantum parameter when use is 'rr'");
        std::process::exit(1);
    }

    SimConfig {
        process_count: process_count.unwrap(),
        run_for: run_for.unwrap(),
        algorithm: algo,
        quantum,
        processes,
    }
}

fn format_output(config: &SimConfig, events: &[String]) -> String {
    let mut lines: Vec<String> = Vec::new();

    // Header: process count + algorithm name
    lines.push(format!("{:>3} processes", config.process_count));
    lines.push(match config.algorithm {
        Algorithm::Fcfs => "Using First-Come First-Served".to_string(),
        Algorithm::Sjf => "Using preemptive Shortest Job First".to_string(),
        Algorithm::Rr => "Using Round-Robin".to_string(),
    });

    // Quantum line (RR only), followed by a blank line
    if let Some(q) = config.quantum {
        lines.push(format!("Quantum {:>3}", q));
        lines.push(String::new());
    }

    // Event log from the simulation
    for event in events {
        lines.push(event.clone());
    }

    // Finished line
    lines.push(format!("Finished at time {:>3}", config.run_for));

    // Blank line before per-process metrics
    lines.push(String::new());

    // Per-process summary sorted alphabetically by name
    let mut sorted: Vec<&Process> = config.processes.iter().collect();
    sorted.sort_by(|a, b| a.name.cmp(&b.name));

    for p in &sorted {
        if let Some(finish) = p.finish_time {
            let turnaround = finish - p.arrival;
            let wait = turnaround - p.burst;
            let response = p.start_time.unwrap() - p.arrival;
            lines.push(format!(
                "{} wait {:>3} turnaround {:>3} response {:>3}",
                p.name, wait, turnaround, response
            ));
        } else {
            lines.push(format!("{} did not finish", p.name));
        }
    }

    // Join with newlines and add trailing newline
    lines.join("\n") + "\n"
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        println!("Usage: scheduler-gpt <input file>");
        return;
    }

    let input_path = Path::new(&args[1]);
    let input_contents = fs::read_to_string(input_path)
        .unwrap_or_else(|e| {
            eprintln!("Error reading file '{}': {}", input_path.display(), e);
            std::process::exit(1);
        });

    let output_path = input_path.with_extension("out");

    let mut config = parse_input(&input_contents);

    let events = match config.algorithm {
        Algorithm::Fcfs => fcfs::simulate(&mut config.processes, config.run_for),
        Algorithm::Sjf => sjf::simulate(&mut config.processes, config.run_for),
        Algorithm::Rr => rr::simulate(&mut config.processes, config.run_for, config.quantum.unwrap()),
    };

    let output = format_output(&config, &events);

    fs::write(&output_path, output)
        .unwrap_or_else(|e| {
            eprintln!("Error writing file '{}': {}", output_path.display(), e);
            std::process::exit(1);
        });
}
