use crate::{ProcStatus, TickSnapshot};

use ratatui::crossterm::event::{self, Event, KeyCode};
use ratatui::layout::{Constraint, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Cell, Paragraph, Row, Table, Wrap};
use ratatui::Frame;
use std::time::{Duration, Instant};

const PROCESS_COLORS: [Color; 8] = [
    Color::Cyan,
    Color::Yellow,
    Color::Green,
    Color::Magenta,
    Color::Red,
    Color::Blue,
    Color::LightCyan,
    Color::LightYellow,
];

fn process_color(index: usize) -> Color {
    PROCESS_COLORS[index % PROCESS_COLORS.len()]
}

struct App {
    tick: usize,
    paused: bool,
    speed_ms: u64,
    last_advance: Instant,
    finished: bool,
}

pub fn run(
    algo_name: &str,
    run_for: u32,
    quantum: Option<u32>,
    events: &[String],
    snapshots: &[TickSnapshot],
) -> Result<(), Box<dyn std::error::Error>> {
    if snapshots.is_empty() {
        eprintln!("No snapshots to display.");
        return Ok(());
    }

    let mut terminal = ratatui::init();

    let result = run_loop(&mut terminal, algo_name, run_for, quantum, events, snapshots);

    ratatui::restore();

    result
}

fn run_loop(
    terminal: &mut ratatui::DefaultTerminal,
    algo_name: &str,
    run_for: u32,
    quantum: Option<u32>,
    events: &[String],
    snapshots: &[TickSnapshot],
) -> Result<(), Box<dyn std::error::Error>> {
    // Collect all unique process names in their input order from the first snapshot
    // that has process_states populated, or from all snapshots.
    let process_names: Vec<String> = if let Some(snap) = snapshots.first() {
        snap.process_states.iter().map(|p| p.name.clone()).collect()
    } else {
        vec![]
    };

    let mut app = App {
        tick: 0,
        paused: false,
        speed_ms: 500,
        last_advance: Instant::now(),
        finished: false,
    };

    loop {
        terminal.draw(|frame| {
            render(
                frame,
                &app,
                algo_name,
                run_for,
                quantum,
                events,
                snapshots,
                &process_names,
            );
        })?;

        if event::poll(Duration::from_millis(16))? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') | KeyCode::Char('Q') => break,
                    KeyCode::Char(' ') => app.paused = !app.paused,
                    KeyCode::Up => {
                        app.speed_ms = app.speed_ms.saturating_sub(100).max(50);
                    }
                    KeyCode::Down => {
                        app.speed_ms = (app.speed_ms + 100).min(2000);
                    }
                    KeyCode::Right => {
                        if app.paused && app.tick < snapshots.len() - 1 {
                            app.tick += 1;
                        }
                    }
                    KeyCode::Left => {
                        if app.paused && app.tick > 0 {
                            app.tick -= 1;
                        }
                    }
                    _ => {}
                }
            }
        }

        // Auto-advance when not paused
        if !app.paused
            && !app.finished
            && app.last_advance.elapsed() >= Duration::from_millis(app.speed_ms)
        {
            app.tick += 1;
            if app.tick >= snapshots.len() {
                app.tick = snapshots.len() - 1;
                app.finished = true;
            }
            app.last_advance = Instant::now();
        }
    }

    Ok(())
}

fn render(
    frame: &mut Frame,
    app: &App,
    algo_name: &str,
    run_for: u32,
    quantum: Option<u32>,
    events: &[String],
    snapshots: &[TickSnapshot],
    process_names: &[String],
) {
    let area = frame.area();

    // Vertical layout: Header(3), Main(fill), Bottom(8), Footer(1)
    let vertical = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(10),
        Constraint::Length(8),
        Constraint::Length(1),
    ])
    .split(area);

    let header_area = vertical[0];
    let main_area = vertical[1];
    let bottom_area = vertical[2];
    let footer_area = vertical[3];

    // Split main area horizontally: Gantt(40%), Process Table(60%)
    let main_split = Layout::horizontal([Constraint::Percentage(40), Constraint::Percentage(60)])
        .split(main_area);

    let gantt_area = main_split[0];
    let table_area = main_split[1];

    // Split bottom area horizontally: Ready Queue(40%), Event Log(60%)
    let bottom_split =
        Layout::horizontal([Constraint::Percentage(40), Constraint::Percentage(60)])
            .split(bottom_area);

    let ready_area = bottom_split[0];
    let log_area = bottom_split[1];

    // 1. Header
    render_header(frame, header_area, app, algo_name, run_for, quantum);

    // 2. Gantt Chart
    render_gantt(frame, gantt_area, app, snapshots, process_names);

    // 3. Process Table
    render_process_table(frame, table_area, app, snapshots, process_names);

    // 4. Ready Queue
    render_ready_queue(frame, ready_area, app, snapshots);

    // 5. Event Log
    render_event_log(frame, log_area, app, events);

    // 6. Footer
    render_footer(frame, footer_area, app);
}

fn render_header(
    frame: &mut Frame,
    area: ratatui::layout::Rect,
    app: &App,
    algo_name: &str,
    run_for: u32,
    quantum: Option<u32>,
) {
    let speed = 500.0 / app.speed_ms as f64;
    let mut header_text = format!(
        "  Algorithm: {}    Tick: {}/{}    Speed: {:.1}x",
        algo_name, app.tick, run_for, speed
    );
    if let Some(q) = quantum {
        header_text.push_str(&format!("    Quantum: {}", q));
    }

    let block = Block::bordered().title(" Scheduler TUI ");
    let paragraph = Paragraph::new(Line::from(header_text))
        .block(block)
        .style(Style::default().fg(Color::White));

    frame.render_widget(paragraph, area);
}

fn render_gantt(
    frame: &mut Frame,
    area: ratatui::layout::Rect,
    app: &App,
    snapshots: &[TickSnapshot],
    process_names: &[String],
) {
    let block = Block::bordered().title(" Gantt Chart ");
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.width < 2 || inner.height < 1 {
        return;
    }

    // Determine how many ticks we can show. Reserve space for process name label.
    let label_width = process_names
        .iter()
        .map(|n| n.len())
        .max()
        .unwrap_or(1)
        .max(1) as u16
        + 1; // +1 for separator space

    let chart_width = if inner.width > label_width {
        (inner.width - label_width) as usize
    } else {
        0
    };

    // Determine the range of ticks to display
    let current_tick = app.tick;
    let start_tick = if current_tick + 1 > chart_width {
        current_tick + 1 - chart_width
    } else {
        0
    };

    let mut lines: Vec<Line> = Vec::new();

    for (idx, name) in process_names.iter().enumerate() {
        let color = process_color(idx);
        let padded_name = format!("{:>width$} ", name, width = label_width as usize - 1);
        let mut spans = vec![Span::styled(padded_name, Style::default().fg(Color::White))];

        for t in start_tick..=current_tick {
            if t < snapshots.len() {
                let running = snapshots[t].running.as_deref();
                if running == Some(name.as_str()) {
                    spans.push(Span::styled(
                        "\u{2588}",
                        Style::default().fg(color),
                    ));
                } else {
                    spans.push(Span::styled(
                        "\u{00B7}",
                        Style::default().fg(Color::DarkGray),
                    ));
                }
            }
        }

        lines.push(Line::from(spans));
    }

    let paragraph = Paragraph::new(lines);
    frame.render_widget(paragraph, inner);
}

fn render_process_table(
    frame: &mut Frame,
    area: ratatui::layout::Rect,
    app: &App,
    snapshots: &[TickSnapshot],
    _process_names: &[String],
) {
    let block = Block::bordered().title(" Process Table ");

    let current_snap = &snapshots[app.tick.min(snapshots.len() - 1)];

    let header = Row::new(vec![
        Cell::from("Name"),
        Cell::from("State"),
        Cell::from("Remain"),
        Cell::from("Wait"),
        Cell::from("Turn"),
        Cell::from("Response"),
    ])
    .style(
        Style::default()
            .fg(Color::White)
            .add_modifier(Modifier::BOLD),
    );

    let rows: Vec<Row> = current_snap
        .process_states
        .iter()
        .enumerate()
        .map(|(idx, ps)| {
            let state_str = match ps.state {
                ProcStatus::Running => "Running",
                ProcStatus::Ready => "Ready",
                ProcStatus::Waiting => "Waiting",
                ProcStatus::Finished => "Finished",
            };
            let state_color = match ps.state {
                ProcStatus::Running => Color::Green,
                ProcStatus::Ready => Color::Yellow,
                ProcStatus::Waiting => Color::DarkGray,
                ProcStatus::Finished => Color::Cyan,
            };

            // Turnaround: if finished, compute it; otherwise "-"
            let turnaround = if matches!(ps.state, ProcStatus::Finished) {
                // Find finish tick by scanning snapshots
                let finish_tick = find_finish_tick(snapshots, &ps.name, app.tick);
                match finish_tick {
                    Some(ft) => format!("{}", ft as u32 - ps.arrival),
                    None => "-".to_string(),
                }
            } else {
                "-".to_string()
            };

            // Response: first tick this process was Running
            let response = find_first_run_tick(snapshots, &ps.name, app.tick);
            let response_str = match response {
                Some(rt) => format!("{}", rt as u32 - ps.arrival),
                None => "-".to_string(),
            };

            let color = process_color(idx);

            Row::new(vec![
                Cell::from(ps.name.clone()).style(Style::default().fg(color)),
                Cell::from(state_str).style(Style::default().fg(state_color)),
                Cell::from(format!("{}", ps.remaining)),
                Cell::from(format!("{}", ps.wait)),
                Cell::from(turnaround),
                Cell::from(response_str),
            ])
        })
        .collect();

    let widths = [
        Constraint::Length(8),
        Constraint::Length(8),
        Constraint::Length(7),
        Constraint::Length(5),
        Constraint::Length(5),
        Constraint::Length(8),
    ];

    let table = Table::new(rows, widths)
        .header(header)
        .block(block)
        .style(Style::default().fg(Color::White));

    frame.render_widget(table, area);
}

/// Find the tick at which a process finished (its state first becomes Finished),
/// scanning up to max_tick.
fn find_finish_tick(snapshots: &[TickSnapshot], name: &str, max_tick: usize) -> Option<usize> {
    for t in 0..=max_tick.min(snapshots.len() - 1) {
        for ps in &snapshots[t].process_states {
            if ps.name == name && matches!(ps.state, ProcStatus::Finished) {
                return Some(t);
            }
        }
    }
    None
}

/// Find the first tick at which a process was Running, up to max_tick.
fn find_first_run_tick(snapshots: &[TickSnapshot], name: &str, max_tick: usize) -> Option<usize> {
    for t in 0..=max_tick.min(snapshots.len() - 1) {
        if snapshots[t].running.as_deref() == Some(name) {
            return Some(t);
        }
    }
    None
}

fn render_ready_queue(
    frame: &mut Frame,
    area: ratatui::layout::Rect,
    app: &App,
    snapshots: &[TickSnapshot],
) {
    let block = Block::bordered().title(" Ready Queue ");
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let snap = &snapshots[app.tick.min(snapshots.len() - 1)];

    // Build colored boxes for each process in the ready queue
    let mut spans: Vec<Span> = Vec::new();
    for (i, name) in snap.ready_queue.iter().enumerate() {
        // Find process index for color
        let color_idx = snapshots[0]
            .process_states
            .iter()
            .position(|p| p.name == *name)
            .unwrap_or(i);
        let color = process_color(color_idx);

        if i > 0 {
            spans.push(Span::raw(" "));
        }
        spans.push(Span::styled(
            format!("[{}]", name),
            Style::default().fg(color).add_modifier(Modifier::BOLD),
        ));
    }

    if spans.is_empty() {
        spans.push(Span::styled(
            "(empty)",
            Style::default().fg(Color::DarkGray),
        ));
    }

    let paragraph = Paragraph::new(Line::from(spans)).wrap(Wrap { trim: false });
    frame.render_widget(paragraph, inner);
}

fn render_event_log(
    frame: &mut Frame,
    area: ratatui::layout::Rect,
    app: &App,
    events: &[String],
) {
    let block = Block::bordered().title(" Event Log ");
    let inner = block.inner(area);
    frame.render_widget(block, area);

    // Filter events where the tick number <= current tick
    let filtered: Vec<&String> = events
        .iter()
        .filter(|e| {
            if let Some(tick) = parse_event_tick(e) {
                tick <= app.tick as u32
            } else {
                false
            }
        })
        .collect();

    // Show most recent at top, limited by available height
    let max_lines = inner.height as usize;
    let start = if filtered.len() > max_lines {
        filtered.len() - max_lines
    } else {
        0
    };

    let lines: Vec<Line> = filtered[start..]
        .iter()
        .rev()
        .map(|e| {
            let color = if e.contains("arrived") {
                Color::Cyan
            } else if e.contains("selected") {
                Color::Green
            } else if e.contains("finished") {
                Color::Yellow
            } else if e.contains("Idle") {
                Color::DarkGray
            } else {
                Color::White
            };
            Line::from(Span::styled(e.as_str(), Style::default().fg(color)))
        })
        .collect();

    let paragraph = Paragraph::new(lines);
    frame.render_widget(paragraph, inner);
}

/// Parse the tick number from an event string like "Time  5 : P1 arrived"
fn parse_event_tick(event: &str) -> Option<u32> {
    let s = event.strip_prefix("Time")?;
    let s = s.trim_start();
    let end = s.find(|c: char| !c.is_ascii_digit())?;
    s[..end].parse().ok()
}

fn render_footer(frame: &mut Frame, area: ratatui::layout::Rect, app: &App) {
    let mut spans = vec![
        Span::styled(
            " [Space] Pause/Resume  [Up/Down] Speed  [Left/Right] Step  [Q] Quit ",
            Style::default().fg(Color::White),
        ),
    ];

    if app.finished {
        spans.push(Span::styled(
            "  SIMULATION COMPLETE",
            Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
        ));
    } else if app.paused {
        spans.push(Span::styled(
            "  PAUSED",
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        ));
    }

    let paragraph = Paragraph::new(Line::from(spans))
        .style(Style::default().bg(Color::DarkGray));

    frame.render_widget(paragraph, area);
}
