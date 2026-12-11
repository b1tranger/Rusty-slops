use crate::model::{TaskKind, TodontDoc};
use crate::storage;
use anyhow::Result;
use chrono::Utc;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph, Wrap};
use ratatui::{Frame, Terminal};
use std::io;
use std::path::Path;
use std::time::Duration;

/// Active UI mode for the TUI event loop.
#[derive(Debug, Clone, PartialEq, Eq)]
enum InputMode {
    Normal,
    AddingTask { buffer: String, kind: TaskKind },
    PointsModal,
    HelpModal,
}

struct App<'a> {
    doc: TodontDoc,
    file_path: &'a Path,
    selected: usize,
    mode: InputMode,
    status_message: String,
    should_quit: bool,
}

impl<'a> App<'a> {
    fn new(doc: TodontDoc, file_path: &'a Path) -> Self {
        Self {
            doc,
            file_path,
            selected: 0,
            mode: InputMode::Normal,
            status_message: "Press '?' for help, 'a' to add, Space/Enter to check, 'q' to quit."
                .to_string(),
            should_quit: false,
        }
    }

    fn clamp_selection(&mut self) {
        let len = self.doc.tasks().len();
        if len == 0 {
            self.selected = 0;
        } else if self.selected >= len {
            self.selected = len - 1;
        }
    }

    fn move_up(&mut self) {
        if self.selected > 0 {
            self.selected -= 1;
        }
    }

    fn move_down(&mut self) {
        let len = self.doc.tasks().len();
        if self.selected + 1 < len {
            self.selected += 1;
        }
    }

    fn check_selected(&mut self) {
        let now = Utc::now();
        self.doc.sync_time(now);
        let mut rng = rand::thread_rng();
        match self.doc.check_task(self.selected, now, &mut rng) {
            Ok(outcome) => {
                let streak_note = outcome
                    .new_streak
                    .map(|s| format!(" | Streak: {s}"))
                    .unwrap_or_default();
                self.status_message = format!(
                    "+{} Points!{} (Score: {:.2})",
                    outcome.points_earned, streak_note, outcome.new_score
                );
                let _ = storage::save(self.file_path, &self.doc);
            }
            Err(err) => {
                self.status_message = err.to_string();
            }
        }
    }

    fn delete_selected(&mut self) {
        if self.doc.delete_task(self.selected) {
            self.clamp_selection();
            self.status_message = "Constraint deleted.".to_string();
            let _ = storage::save(self.file_path, &self.doc);
        }
    }
}

/// Launches the interactive `ratatui` Terminal UI.
pub fn run_tui(doc: TodontDoc, file_path: &Path) -> Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new(doc, file_path);
    let res = event_loop(&mut terminal, &mut app);

    // Always restore the terminal even if an error occurred.
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    res?;
    storage::save(file_path, &app.doc)?;
    Ok(())
}

fn event_loop(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut App<'_>,
) -> Result<()> {
    while !app.should_quit {
        terminal.draw(|frame| draw_ui(frame, app))?;

        if event::poll(Duration::from_millis(250))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    handle_key(app, key);
                }
            }
        }
    }
    Ok(())
}

fn handle_key(app: &mut App<'_>, key: KeyEvent) {
    match &mut app.mode {
        InputMode::Normal => match key.code {
            KeyCode::Char('q') | KeyCode::Esc => app.should_quit = true,
            KeyCode::Up | KeyCode::Char('k') => app.move_up(),
            KeyCode::Down | KeyCode::Char('j') => app.move_down(),
            KeyCode::Char(' ') | KeyCode::Enter => app.check_selected(),
            KeyCode::Char('a') => {
                app.mode = InputMode::AddingTask {
                    buffer: String::new(),
                    kind: TaskKind::Standard,
                };
            }
            KeyCode::Char('d') | KeyCode::Delete => app.delete_selected(),
            KeyCode::Char('p') => app.mode = InputMode::PointsModal,
            KeyCode::Char('?') => app.mode = InputMode::HelpModal,
            KeyCode::Char('s') => {
                app.doc.sync_time(Utc::now());
                match storage::save(app.file_path, &app.doc) {
                    Ok(()) => app.status_message = format!("Saved to {}", app.file_path.display()),
                    Err(e) => app.status_message = format!("Save failed: {e}"),
                }
            }
            _ => {}
        },
        InputMode::AddingTask { buffer, kind } => match key.code {
            KeyCode::Esc => app.mode = InputMode::Normal,
            KeyCode::Tab => *kind = kind.next(),
            KeyCode::Backspace => {
                buffer.pop();
            }
            KeyCode::Enter => {
                let text = buffer.trim().to_string();
                let chosen_kind = *kind;
                if !text.is_empty() {
                    app.doc.add_task(chosen_kind, &text);
                    app.selected = app.doc.tasks().len().saturating_sub(1);
                    let _ = storage::save(app.file_path, &app.doc);
                    app.status_message = format!("Added {chosen_kind} constraint.");
                }
                app.mode = InputMode::Normal;
            }
            KeyCode::Char(c) => buffer.push(c),
            _ => {}
        },
        InputMode::PointsModal | InputMode::HelpModal => match key.code {
            KeyCode::Esc
            | KeyCode::Enter
            | KeyCode::Char('q')
            | KeyCode::Char('p')
            | KeyCode::Char('?') => {
                app.mode = InputMode::Normal;
            }
            _ => {}
        },
    }
}

fn draw_ui(frame: &mut Frame, app: &App<'_>) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(6),
            Constraint::Length(3),
        ])
        .split(frame.area());

    // 1. Header Bar
    let breakdown = app.doc.balanced_score();
    let header_line = Line::from(vec![
        Span::styled(
            " To-Don't ",
            Style::default()
                .fg(Color::Black)
                .bg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw(format!("  User: {}  |  ", app.doc.profile.username)),
        Span::styled(
            format!("Score: {:.2}", breakdown.score),
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw(format!(
            "  |  Points: {}  |  Streaks: {}  |  Active: {}  |  Day {}",
            breakdown.total_points,
            breakdown.total_streaks,
            breakdown.active_tasks,
            breakdown.days_passed_ceil
        )),
    ]);
    let header = Paragraph::new(header_line).block(
        Block::default()
            .borders(Borders::ALL)
            .title(" Via Negativa "),
    );
    frame.render_widget(header, chunks[0]);

    // 2. Constraint List
    let now = Utc::now();
    let tasks = app.doc.tasks();
    let items: Vec<ListItem> = if tasks.is_empty() {
        vec![ListItem::new(
            "No constraints yet. Press 'a' to add your first To-Don't.",
        )]
    } else {
        tasks
            .iter()
            .map(|(_, task)| {
                let (badge, badge_color) = match (task.kind, task.checked) {
                    (TaskKind::Standard, false) => ("[ ]", Color::Cyan),
                    (TaskKind::Standard, true) => ("[x]", Color::DarkGray),
                    (TaskKind::Persistent, false) => ("<[ ]>", Color::Magenta),
                    (TaskKind::Persistent, true) => ("<[x]>", Color::DarkGray),
                    (TaskKind::Daily, false) => ("<<[ ]>>", Color::Yellow),
                    (TaskKind::Daily, true) => ("<<[x]>>", Color::Green),
                };

                let mut spans = vec![
                    Span::styled(
                        format!("{badge:<8}"),
                        Style::default()
                            .fg(badge_color)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(
                        task.text.clone(),
                        if task.checked {
                            Style::default()
                                .fg(Color::DarkGray)
                                .add_modifier(Modifier::CROSSED_OUT)
                        } else {
                            Style::default().fg(Color::White)
                        },
                    ),
                ];

                if let Some(entry) = app.doc.history_for(&task.id()) {
                    if entry.streak > 0 {
                        spans.push(Span::styled(
                            format!("  [Streak: {}]", entry.streak),
                            Style::default().fg(Color::LightRed),
                        ));
                    }
                }

                if let Some(rem) = app.doc.cooldown_remaining(task, now) {
                    let h = rem / 3600;
                    let m = (rem % 3600) / 60;
                    spans.push(Span::styled(
                        format!("  (Cooldown: {h}h {m}m)"),
                        Style::default().fg(Color::LightMagenta),
                    ));
                }

                ListItem::new(Line::from(spans))
            })
            .collect()
    };

    let mut list_state = ListState::default();
    if !tasks.is_empty() {
        list_state.select(Some(app.selected));
    }

    let list = List::new(items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(format!(" Constraints ({}) ", app.file_path.display())),
        )
        .highlight_style(
            Style::default()
                .bg(Color::DarkGray)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("▶ ");
    frame.render_stateful_widget(list, chunks[1], &mut list_state);

    // 3. Footer / Status Bar
    let footer = Paragraph::new(app.status_message.as_str()).block(
        Block::default().borders(Borders::ALL).title(
            " [Space/Enter] Check | [a] Add | [d] Delete | [p] Points | [?] Help | [q] Quit ",
        ),
    );
    frame.render_widget(footer, chunks[2]);

    // 4. Optional Modal Overlays
    match &app.mode {
        InputMode::Normal => {}
        InputMode::AddingTask { buffer, kind } => {
            let area = centered_rect(70, 30, frame.area());
            frame.render_widget(Clear, area);
            let prompt = format!(
                "Type: {kind} (press Tab to switch)\n\n> Don't {buffer}_\n\n[Enter] Save   [Esc] Cancel"
            );
            let modal = Paragraph::new(prompt).wrap(Wrap { trim: false }).block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(" Add New Constraint ")
                    .border_style(Style::default().fg(Color::Cyan)),
            );
            frame.render_widget(modal, area);
        }
        InputMode::PointsModal => {
            let area = centered_rect(65, 45, frame.area());
            frame.render_widget(Clear, area);
            let b = app.doc.balanced_score();
            let text = format!(
                "Balanced Success Score: {:.2}\n\n\
                 Formula: (Total Points + Total Streaks) / (Days Passed + Active Tasks)\n\n\
                 • Total Points:   {}\n\
                 • Total Streaks:  {}\n\
                 • Days Passed:    {} (ceil)\n\
                 • Active Tasks:   {}\n\n\
                 Rewards: Standard (+1..2) | Persistent (+1..5) | Daily (+1..9)\n\n\
                 Press Esc or Enter to close.",
                b.score, b.total_points, b.total_streaks, b.days_passed_ceil, b.active_tasks
            );
            let modal = Paragraph::new(text).wrap(Wrap { trim: false }).block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(" Points Distribution ")
                    .border_style(Style::default().fg(Color::Yellow)),
            );
            frame.render_widget(modal, area);
        }
        InputMode::HelpModal => {
            let area = centered_rect(70, 55, frame.area());
            frame.render_widget(Clear, area);
            let text = "To-Don't Philosophy (Via Negativa):\n\
                        Subtract noise and low-value habits instead of chasing endless todo lists.\n\n\
                        Task Tiers:\n\
                        • [ ]     Standard   — One-off constraint (+1..2 pts, locks once checked)\n\
                        • <[ ]>   Persistent — 6-hour cooldown + streak (+1..5 pts)\n\
                        • <<[ ]>> Daily      — Resets each new calendar day + streak (+1..9 pts)\n\n\
                        Keys: j/k or ↑/↓ navigate, Space/Enter check, a add, d delete, s save, q quit.\n\n\
                        Press Esc or ? to close.";
            let modal = Paragraph::new(text).wrap(Wrap { trim: false }).block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(" Help & Philosophy ")
                    .border_style(Style::default().fg(Color::Green)),
            );
            frame.render_widget(modal, area);
        }
    }
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(vertical[1])[1]
}
