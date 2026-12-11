mod model;
mod parser;
mod storage;
mod tui;

use anyhow::Result;
use chrono::Utc;
use clap::{Parser, Subcommand, ValueEnum};
use model::TaskKind;
use std::path::PathBuf;

/// To-Don't — Local-first, via negativa habit reform TUI & CLI.
#[derive(Debug, Parser)]
#[command(name = "todonts", version, about)]
struct Cli {
    /// Path to the Markdown + YAML constraints file.
    #[arg(short, long, global = true)]
    file: Option<PathBuf>,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum KindArg {
    Standard,
    Persistent,
    Daily,
}

impl From<KindArg> for TaskKind {
    fn from(arg: KindArg) -> Self {
        match arg {
            KindArg::Standard => TaskKind::Standard,
            KindArg::Persistent => TaskKind::Persistent,
            KindArg::Daily => TaskKind::Daily,
        }
    }
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Launch the interactive Terminal UI (default).
    Tui,
    /// List all constraints, streaks, and active cooldowns.
    List,
    /// Add a new constraint (automatically prepends "Don't " if missing).
    Add {
        /// Constraint description.
        text: String,
        /// Constraint tier.
        #[arg(short, long, value_enum, default_value_t = KindArg::Standard)]
        kind: KindArg,
    },
    /// Check a constraint by its 1-based index from `list`.
    Check {
        /// 1-based task number.
        index: usize,
    },
    /// Show Balanced Success Score and Points Distribution breakdown.
    Status,
    /// Synchronize time-based state (daily resets and expired 6-hour cooldowns).
    Reset,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let file_path = cli.file.unwrap_or_else(storage::default_file_path);
    let mut doc = storage::load_or_create(&file_path)?;

    match cli.command.unwrap_or(Commands::Tui) {
        Commands::Tui => {
            tui::run_tui(doc, &file_path)?;
        }
        Commands::List => {
            let now = Utc::now();
            let tasks = doc.tasks();
            if tasks.is_empty() {
                println!("No constraints found in {}.", file_path.display());
                return Ok(());
            }
            for (i, (_, task)) in tasks.iter().enumerate() {
                let check = if task.checked { "x" } else { " " };
                let streak = doc
                    .history_for(&task.id())
                    .filter(|h| h.streak > 0)
                    .map(|h| format!(" [Streak: {}]", h.streak))
                    .unwrap_or_default();
                let cooldown = doc
                    .cooldown_remaining(task, now)
                    .map(|s| format!(" (Cooldown: {}h {}m)", s / 3600, (s % 3600) / 60))
                    .unwrap_or_default();
                println!(
                    "{:>2}. [{}] ({:<10}) {}{}{}",
                    i + 1,
                    check,
                    task.kind.label(),
                    task.text,
                    streak,
                    cooldown
                );
            }
        }
        Commands::Add { text, kind } => {
            let task_kind: TaskKind = kind.into();
            doc.add_task(task_kind, &text);
            storage::save(&file_path, &doc)?;
            println!("Added {task_kind} constraint to {}.", file_path.display());
        }
        Commands::Check { index } => {
            if index == 0 {
                anyhow::bail!("Index is 1-based (start at 1).");
            }
            let now = Utc::now();
            let mut rng = rand::thread_rng();
            let outcome = doc.check_task(index - 1, now, &mut rng)?;
            storage::save(&file_path, &doc)?;
            println!(
                "+{} Points! New Balanced Score: {:.2}{}",
                outcome.points_earned,
                outcome.new_score,
                outcome
                    .new_streak
                    .map(|s| format!(" (Streak: {s})"))
                    .unwrap_or_default()
            );
        }
        Commands::Status => {
            let b = doc.balanced_score();
            println!("Profile:        {}", doc.profile.username);
            println!("Balanced Score: {:.2}", b.score);
            println!("Total Points:   {}", b.total_points);
            println!("Total Streaks:  {}", b.total_streaks);
            println!("Days Passed:    {} (ceil)", b.days_passed_ceil);
            println!("Active Tasks:   {}", b.active_tasks);
        }
        Commands::Reset => {
            doc.sync_time(Utc::now());
            storage::save(&file_path, &doc)?;
            println!(
                "Synchronized daily resets and cooldowns in {}.",
                file_path.display()
            );
        }
    }

    Ok(())
}
