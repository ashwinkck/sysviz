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
    widgets::{Block, Borders, Cell, Paragraph, Row, Table},
    Terminal,
};

use sysinfo::{ProcessesToUpdate, System};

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
                    Constraint::Length(5),
                    Constraint::Min(5),
                    Constraint::Length(1),
                ])
                .split(area);

            // Header
            let header = Paragraph::new("SYStool LIVE | Linux System Monitor")
                .style(
                    Style::default()
                        .fg(Color::Green)
                        .add_modifier(Modifier::BOLD),
                )
                .block(Block::default().borders(Borders::ALL).title(" Dashboard "));

            frame.render_widget(header, chunks[0]);

            // CPU and memory information
            let cpu = app.system.global_cpu_usage();

            let used = app.system.used_memory() / 1024 / 1024;
            let total = app.system.total_memory() / 1024 / 1024;

            let cpu_text = format!(
                "CPU Usage: {:.1}% | Cores: {}",
                cpu,
                app.system.cpus().len()
            );

            let memory_text = format!("Memory: {} MB / {} MB", used, total);

            let metrics = Paragraph::new(vec![cpu_text.into(), memory_text.into()]).block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(" System Metrics "),
            );

            frame.render_widget(metrics, chunks[1]);

            // Process table
            let mut processes: Vec<_> = app.system.processes().iter().collect();

            processes.sort_by(|a, b| b.1.cpu_usage().total_cmp(&a.1.cpu_usage()));

            let rows = processes.iter().take(10).map(|(pid, process)| {
                Row::new(vec![
                    Cell::from(pid.to_string()),
                    Cell::from(process.name().to_string_lossy().into_owned()),
                    Cell::from(format!("{:.1}%", process.cpu_usage())),
                    Cell::from(format!("{} MB", process.memory() / 1024 / 1024)),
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
                        .fg(Color::Yellow)
                        .add_modifier(Modifier::BOLD),
                ),
            )
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(" Top Processes "),
            );

            frame.render_widget(table, chunks[2]);

            let footer = Paragraph::new("Press Q or ESC to exit | Refresh: 1 second")
                .style(Style::default().fg(Color::Gray));

            frame.render_widget(footer, chunks[3]);
        })?;

        // Keyboard handling
        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') | KeyCode::Esc => {
                        break;
                    }
                    _ => {}
                }
            }
        }
    }

    Ok(())
}
