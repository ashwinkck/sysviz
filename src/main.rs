use std::{
    io,
    time::{Duration, Instant},
};

use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};

use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Cell, Gauge, Paragraph, Row, Table},
    Terminal,
};

use sysinfo::{ProcessesToUpdate, System};

// Neon palette
const NEON_CYAN: Color = Color::Rgb(0, 255, 255);
const NEON_MAGENTA: Color = Color::Rgb(255, 0, 200);
const NEON_PINK: Color = Color::Rgb(255, 110, 220);
const NEON_GREEN: Color = Color::Rgb(57, 255, 20);
const NEON_YELLOW: Color = Color::Rgb(255, 230, 0);
const NEON_RED: Color = Color::Rgb(255, 49, 49);
const NEON_PURPLE: Color = Color::Rgb(180, 70, 255);
const ICE_WHITE: Color = Color::Rgb(230, 240, 255);
const MUTED_GRAY: Color = Color::Rgb(140, 150, 175);
const BAR_BG: Color = Color::Rgb(30, 25, 45);

fn usage_color(pct: f32) -> Color {
    if pct < 40.0 {
        NEON_GREEN
    } else if pct < 75.0 {
        NEON_YELLOW
    } else {
        NEON_RED
    }
}

struct App {
    system: System,
}

impl App {
    fn new() -> Self {
        let mut system = System::new_all();

        system.refresh_all();

        Self { system }
    }

    fn refresh(&mut self) {
        self.system.refresh_cpu_all();
        self.system.refresh_memory();
        self.system.refresh_processes(ProcessesToUpdate::All, true);
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize terminal
    enable_raw_mode()?;

    let mut stdout = io::stdout();

    execute!(stdout, EnterAlternateScreen)?;

    let backend = CrosstermBackend::new(stdout);

    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new();

    // Give CPU measurement a sampling interval
    std::thread::sleep(Duration::from_millis(1000));

    let result = run_app(&mut terminal, &mut app);

    // Restore terminal even if the application returns an error
    disable_raw_mode()?;

    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;

    terminal.show_cursor()?;

    result
}

fn run_app(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut App,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut last_refresh = Instant::now();

    loop {
        // Refresh system metrics every second
        if last_refresh.elapsed() >= Duration::from_secs(1) {
            app.refresh();
            last_refresh = Instant::now();
        }

        // Draw dashboard
        terminal.draw(|frame| {
            let area = frame.area();

            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(3),
                    Constraint::Length(6),
                    Constraint::Min(5),
                    Constraint::Length(1),
                ])
                .split(area);

            // Header
            let header = Paragraph::new(Line::from(vec![
                Span::styled(
                    "SYSVIZ ",
                    Style::default().fg(NEON_CYAN).add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    "LIVE",
                    Style::default().fg(NEON_GREEN).add_modifier(Modifier::BOLD),
                ),
                Span::styled(" | ", Style::default().fg(MUTED_GRAY)),
                Span::styled("System Monitor", Style::default().fg(NEON_MAGENTA)),
            ]))
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .border_style(Style::default().fg(NEON_CYAN))
                    .title(Span::styled(
                        " Dashboard ",
                        Style::default().fg(NEON_CYAN).add_modifier(Modifier::BOLD),
                    )),
            );

            frame.render_widget(header, chunks[0]);

            // CPU and memory information
            let cpu = app.system.global_cpu_usage();
            let cpu_ratio = (cpu / 100.0).clamp(0.0, 1.0) as f64;
            let cpu_col = usage_color(cpu);

            let used = app.system.used_memory() / 1024 / 1024;
            let total = app.system.total_memory() / 1024 / 1024;
            let mem_ratio = if total > 0 {
                (used as f64 / total as f64).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let mem_pct = (mem_ratio * 100.0) as f32;
            let mem_col = usage_color(mem_pct);

            let metrics_block = Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(NEON_MAGENTA))
                .title(Span::styled(
                    " System Metrics ",
                    Style::default()
                        .fg(NEON_MAGENTA)
                        .add_modifier(Modifier::BOLD),
                ));

            let metrics_inner = metrics_block.inner(chunks[1]);
            frame.render_widget(metrics_block, chunks[1]);

            let metric_rows = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(1),
                    Constraint::Length(1),
                    Constraint::Length(1),
                    Constraint::Length(1),
                ])
                .split(metrics_inner);

            let cpu_line = Paragraph::new(Line::from(vec![
                Span::styled("CPU Usage: ", Style::default().fg(ICE_WHITE)),
                Span::styled(
                    format!("{:.1}%", cpu),
                    Style::default().fg(cpu_col).add_modifier(Modifier::BOLD),
                ),
                Span::styled(" | Cores: ", Style::default().fg(MUTED_GRAY)),
                Span::styled(
                    format!("{}", app.system.cpus().len()),
                    Style::default().fg(NEON_CYAN).add_modifier(Modifier::BOLD),
                ),
            ]));

            let cpu_gauge = Gauge::default()
                .gauge_style(Style::default().fg(cpu_col).bg(BAR_BG))
                .ratio(cpu_ratio)
                .label("");

            let mem_line = Paragraph::new(Line::from(vec![
                Span::styled("Memory:    ", Style::default().fg(ICE_WHITE)),
                Span::styled(
                    format!("{} MB", used),
                    Style::default().fg(mem_col).add_modifier(Modifier::BOLD),
                ),
                Span::styled(" / ", Style::default().fg(MUTED_GRAY)),
                Span::styled(format!("{} MB", total), Style::default().fg(NEON_PINK)),
                Span::styled(
                    format!(" ({:.1}%)", mem_pct),
                    Style::default().fg(MUTED_GRAY),
                ),
            ]));

            let mem_gauge = Gauge::default()
                .gauge_style(Style::default().fg(NEON_MAGENTA).bg(BAR_BG))
                .ratio(mem_ratio)
                .label("");

            frame.render_widget(cpu_line, metric_rows[0]);
            frame.render_widget(cpu_gauge, metric_rows[1]);
            frame.render_widget(mem_line, metric_rows[2]);
            frame.render_widget(mem_gauge, metric_rows[3]);

            // Process table
            let mut processes: Vec<_> = app.system.processes().iter().collect();

            processes.sort_by(|a, b| b.1.cpu_usage().total_cmp(&a.1.cpu_usage()));

            let rows = processes.iter().take(10).map(|(pid, process)| {
                let proc_cpu = process.cpu_usage();
                Row::new(vec![
                    Cell::from(pid.to_string()).style(Style::default().fg(NEON_CYAN)),
                    Cell::from(process.name().to_string_lossy().into_owned())
                        .style(Style::default().fg(ICE_WHITE)),
                    Cell::from(format!("{:.1}%", proc_cpu)).style(
                        Style::default()
                            .fg(usage_color(proc_cpu))
                            .add_modifier(Modifier::BOLD),
                    ),
                    Cell::from(format!("{} MB", process.memory() / 1024 / 1024))
                        .style(Style::default().fg(NEON_PINK)),
                ])
            });

            let table = Table::new(
                rows,
                [
                    Constraint::Length(10),
                    Constraint::Percentage(45),
                    Constraint::Percentage(20),
                    Constraint::Percentage(25),
                ],
            )
            .header(
                Row::new(["PID", "PROCESS", "CPU", "MEMORY"]).style(
                    Style::default()
                        .fg(NEON_YELLOW)
                        .add_modifier(Modifier::BOLD),
                ),
            )
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .border_style(Style::default().fg(NEON_PURPLE))
                    .title(Span::styled(
                        " Top Processes ",
                        Style::default()
                            .fg(NEON_PURPLE)
                            .add_modifier(Modifier::BOLD),
                    )),
            );

            frame.render_widget(table, chunks[2]);

            let footer = Paragraph::new(Line::from(vec![
                Span::styled("Press ", Style::default().fg(MUTED_GRAY)),
                Span::styled(
                    "Q",
                    Style::default()
                        .fg(NEON_YELLOW)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(" or ", Style::default().fg(MUTED_GRAY)),
                Span::styled(
                    "ESC",
                    Style::default()
                        .fg(NEON_YELLOW)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(" to exit | Refresh: ", Style::default().fg(MUTED_GRAY)),
                Span::styled("1s", Style::default().fg(NEON_GREEN)),
            ]));

            frame.render_widget(footer, chunks[3]);
        })?;

        // Keyboard handling
        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Esc => {
                        break;
                    }
                    _ => {}
                }
            }
        }
    }

    Ok(())
}
