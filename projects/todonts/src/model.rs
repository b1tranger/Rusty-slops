use chrono::{DateTime, Duration, Local, NaiveDate, Utc};
use rand::Rng;
use serde::{Deserialize, Serialize};
use std::fmt;

/// Cooldown duration for Persistent habits (6 hours).
pub const PERSISTENT_COOLDOWN_SECS: i64 = 6 * 3600;

/// User profile metadata stored in the YAML front matter.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Profile {
    pub username: String,
    pub total_successes: u64,
    pub initial_load_date: DateTime<Utc>,
    pub days_passed: f64,
    pub global_last_synced: DateTime<Utc>,
}

impl Profile {
    /// Creates a fresh profile initialized at `now`.
    pub fn new(username: impl Into<String>, now: DateTime<Utc>) -> Self {
        Self {
            username: username.into(),
            total_successes: 0,
            initial_load_date: now,
            days_passed: 0.0,
            global_last_synced: now,
        }
    }
}

/// Streak and timestamp history for a single constraint, keyed by its slugified ID.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct HistoryEntry {
    pub id: String,
    pub streak: u64,
    pub last_checked: Option<DateTime<Utc>>,
}

/// The three constraint tiers in To-Don't.
///
/// Using a Rust `enum` lets the compiler verify that every `match` handles all three variants.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskKind {
    /// `- [ ]` — One-time constraint. Locks when checked, awards +1..=2 points.
    Standard,
    /// `- <[ ]>` — Ongoing habit with a 6-hour cooldown and streak, awards +1..=5 points.
    Persistent,
    /// `- <<[ ]>>` — Daily recurring constraint that resets on a new calendar day, awards +1..=9 points.
    Daily,
}

impl TaskKind {
    /// Returns the `(min, max)` inclusive point reward range for this task tier.
    pub fn points_range(self) -> (u64, u64) {
        match self {
            TaskKind::Standard => (1, 2),
            TaskKind::Persistent => (1, 5),
            TaskKind::Daily => (1, 9),
        }
    }

    /// Returns a human-readable label for UI badges and CLI output.
    pub fn label(self) -> &'static str {
        match self {
            TaskKind::Standard => "Standard",
            TaskKind::Persistent => "Persistent",
            TaskKind::Daily => "Daily",
        }
    }

    /// Returns the Markdown checkbox prefix for serialization.
    pub fn markdown_prefix(self, checked: bool) -> &'static str {
        match (self, checked) {
            (TaskKind::Standard, false) => "- [ ] ",
            (TaskKind::Standard, true) => "- [x] ",
            (TaskKind::Persistent, false) => "- <[ ]> ",
            (TaskKind::Persistent, true) => "- <[x]> ",
            (TaskKind::Daily, false) => "- <<[ ]>> ",
            (TaskKind::Daily, true) => "- <<[x]>> ",
        }
    }

    /// Cycles to the next `TaskKind` (used by `Tab` in the TUI add-task dialog).
    pub fn next(self) -> Self {
        match self {
            TaskKind::Standard => TaskKind::Persistent,
            TaskKind::Persistent => TaskKind::Daily,
            TaskKind::Daily => TaskKind::Standard,
        }
    }
}

impl fmt::Display for TaskKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

/// A single To-Don't constraint item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskItem {
    pub kind: TaskKind,
    pub checked: bool,
    pub text: String,
}

impl TaskItem {
    /// Generates the slugified ID used to match this task with `HistoryEntry`.
    pub fn id(&self) -> String {
        slugify(&self.text)
    }
}

/// Structural blocks of a To-Don't Markdown body, preserving layout on round-trip save.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DocumentBlock {
    Heading { level: u8, text: String },
    CardSeparator,
    Task(TaskItem),
    Text(String),
    Blank,
}

/// Complete in-memory representation of a `todonts.md` file.
#[derive(Debug, Clone, PartialEq)]
pub struct TodontDoc {
    pub profile: Profile,
    pub history: Vec<HistoryEntry>,
    pub blocks: Vec<DocumentBlock>,
}

/// Outcome returned when a task is successfully checked.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckOutcome {
    pub points_earned: u64,
    pub new_streak: Option<u64>,
    pub new_score: f64,
}

/// Reasons a check action may be rejected by To-Don't rules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckError {
    NotFound,
    AlreadyCheckedStandard,
    AlreadyCheckedToday,
    OnCooldown { remaining_secs: i64 },
}

impl fmt::Display for CheckError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CheckError::NotFound => write!(f, "Task not found."),
            CheckError::AlreadyCheckedStandard => {
                write!(f, "Standard tasks are locked once checked.")
            }
            CheckError::AlreadyCheckedToday => {
                write!(
                    f,
                    "Daily constraint already checked today; resets tomorrow."
                )
            }
            CheckError::OnCooldown { remaining_secs } => {
                let hours = remaining_secs / 3600;
                let mins = (remaining_secs % 3600) / 60;
                write!(f, "Persistent habit on cooldown ({hours}h {mins}m left).")
            }
        }
    }
}

impl std::error::Error for CheckError {}

/// Breakdown of the Balanced Success Score formula.
#[derive(Debug, Clone, PartialEq)]
pub struct ScoreBreakdown {
    pub total_points: u64,
    pub total_streaks: u64,
    pub days_passed_ceil: u64,
    pub active_tasks: u64,
    pub score: f64,
}

impl TodontDoc {
    /// Returns references to all `TaskItem`s in document order along with their block index.
    pub fn tasks(&self) -> Vec<(usize, &TaskItem)> {
        self.blocks
            .iter()
            .enumerate()
            .filter_map(|(idx, block)| match block {
                DocumentBlock::Task(task) => Some((idx, task)),
                _ => None,
            })
            .collect()
    }

    /// Looks up the `HistoryEntry` for a task ID, if present.
    pub fn history_for(&self, id: &str) -> Option<&HistoryEntry> {
        self.history.iter().find(|entry| entry.id == id)
    }

    /// Returns remaining cooldown seconds if a `Persistent` task is currently cooling down.
    pub fn cooldown_remaining(&self, task: &TaskItem, now: DateTime<Utc>) -> Option<i64> {
        if task.kind != TaskKind::Persistent || !task.checked {
            return None;
        }
        let entry = self.history_for(&task.id())?;
        let last = entry.last_checked?;
        let elapsed = (now - last).num_seconds();
        let remaining = PERSISTENT_COOLDOWN_SECS - elapsed;
        if remaining > 0 {
            Some(remaining)
        } else {
            None
        }
    }

    /// Synchronizes elapsed days, expires finished 6-hour cooldowns, and handles daily resets.
    pub fn sync_time(&mut self, now: DateTime<Utc>) {
        let elapsed_secs = (now - self.profile.initial_load_date).num_seconds().max(0);
        self.profile.days_passed = elapsed_secs as f64 / 86_400.0;

        let last_local: NaiveDate = self
            .profile
            .global_last_synced
            .with_timezone(&Local)
            .date_naive();
        let now_local: NaiveDate = now.with_timezone(&Local).date_naive();
        let day_flipped = now_local > last_local;

        // Collect IDs first to avoid borrowing `self.blocks` and `self.history` mutably at once.
        let mut expired_persistent_ids = Vec::new();
        let mut daily_ids = Vec::new();

        for block in &mut self.blocks {
            if let DocumentBlock::Task(task) = block {
                let id = task.id();
                match task.kind {
                    TaskKind::Persistent if task.checked => {
                        let is_expired = self
                            .history
                            .iter()
                            .find(|h| h.id == id)
                            .and_then(|h| h.last_checked)
                            .map(|last| (now - last).num_seconds() >= PERSISTENT_COOLDOWN_SECS)
                            .unwrap_or(true);
                        if is_expired {
                            task.checked = false;
                            expired_persistent_ids.push(id);
                        }
                    }
                    TaskKind::Daily if day_flipped => {
                        task.checked = false;
                        daily_ids.push(id);
                    }
                    _ => {}
                }
            }
        }

        // If a calendar day flipped, reset streaks for daily tasks that were not checked yesterday.
        if day_flipped {
            let yesterday = now_local - Duration::days(1);
            for id in daily_ids {
                if let Some(entry) = self.history.iter_mut().find(|h| h.id == id) {
                    let checked_yesterday = entry
                        .last_checked
                        .map(|dt| dt.with_timezone(&Local).date_naive() == yesterday)
                        .unwrap_or(false);
                    if !checked_yesterday {
                        entry.streak = 0;
                    }
                }
            }
        }

        let _ = expired_persistent_ids;
        self.profile.global_last_synced = now;
    }

    /// Checks the `task_ordinal`-th task (0-based among tasks, not blocks).
    pub fn check_task(
        &mut self,
        task_ordinal: usize,
        now: DateTime<Utc>,
        rng: &mut impl Rng,
    ) -> Result<CheckOutcome, CheckError> {
        let block_idx = self
            .tasks()
            .get(task_ordinal)
            .map(|(idx, _)| *idx)
            .ok_or(CheckError::NotFound)?;

        // Inspect task rules before mutating.
        let (kind, checked, id) = match &self.blocks[block_idx] {
            DocumentBlock::Task(t) => (t.kind, t.checked, t.id()),
            _ => return Err(CheckError::NotFound),
        };

        match kind {
            TaskKind::Standard => {
                if checked {
                    return Err(CheckError::AlreadyCheckedStandard);
                }
            }
            TaskKind::Persistent => {
                if checked {
                    if let Some(entry) = self.history_for(&id) {
                        if let Some(last) = entry.last_checked {
                            let remaining = PERSISTENT_COOLDOWN_SECS - (now - last).num_seconds();
                            if remaining > 0 {
                                return Err(CheckError::OnCooldown {
                                    remaining_secs: remaining,
                                });
                            }
                        }
                    }
                }
            }
            TaskKind::Daily => {
                if checked {
                    return Err(CheckError::AlreadyCheckedToday);
                }
            }
        }

        let (min_pts, max_pts) = kind.points_range();
        let points_earned = rng.gen_range(min_pts..=max_pts);
        self.profile.total_successes += points_earned;

        if let DocumentBlock::Task(task) = &mut self.blocks[block_idx] {
            task.checked = true;
        }

        let new_streak = match kind {
            TaskKind::Standard => None,
            TaskKind::Persistent | TaskKind::Daily => {
                let entry = if let Some(pos) = self.history.iter().position(|h| h.id == id) {
                    &mut self.history[pos]
                } else {
                    self.history.push(HistoryEntry {
                        id: id.clone(),
                        streak: 0,
                        last_checked: None,
                    });
                    // Safe because we just pushed an element.
                    self.history
                        .last_mut()
                        .expect("history just received an item")
                };
                entry.streak += 1;
                entry.last_checked = Some(now);
                Some(entry.streak)
            }
        };

        Ok(CheckOutcome {
            points_earned,
            new_streak,
            new_score: self.balanced_score().score,
        })
    }

    /// Adds a new task at the end of the document, auto-prepending `"Don't "` if missing.
    pub fn add_task(&mut self, kind: TaskKind, raw_text: &str) {
        let text = ensure_dont_prefix(raw_text);
        self.blocks.push(DocumentBlock::Task(TaskItem {
            kind,
            checked: false,
            text,
        }));
    }

    /// Deletes the `task_ordinal`-th task (0-based among tasks). Returns `true` if removed.
    pub fn delete_task(&mut self, task_ordinal: usize) -> bool {
        let Some((block_idx, _)) = self.tasks().get(task_ordinal).copied() else {
            return false;
        };
        self.blocks.remove(block_idx);
        true
    }

    /// Computes the Balanced Success Score:
    /// `(Total Points + Total Streaks) / (ceil(Days Passed) + Active Tasks)`
    pub fn balanced_score(&self) -> ScoreBreakdown {
        let total_points = self.profile.total_successes;
        let total_streaks: u64 = self.history.iter().map(|h| h.streak).sum();
        let days_passed_ceil = (self.profile.days_passed.ceil() as u64).max(1);
        let active_tasks = self
            .blocks
            .iter()
            .filter(|b| matches!(b, DocumentBlock::Task(t) if !t.checked))
            .count() as u64;

        let denominator = (days_passed_ceil + active_tasks).max(1) as f64;
        let score = (total_points + total_streaks) as f64 / denominator;

        ScoreBreakdown {
            total_points,
            total_streaks,
            days_passed_ceil,
            active_tasks,
            score,
        }
    }
}

/// Converts task text into a lowercase, hyphen-separated ID (matching the JS `slugify`).
pub fn slugify(text: &str) -> String {
    let cleaned: String = text
        .to_lowercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || c.is_whitespace() || *c == '-')
        .collect();
    cleaned.split_whitespace().collect::<Vec<_>>().join("-")
}

/// Ensures constraint text starts with `"Don't "` (case-insensitive check).
pub fn ensure_dont_prefix(text: &str) -> String {
    let trimmed = text.trim();
    if trimmed.to_lowercase().starts_with("don't ") {
        trimmed.to_string()
    } else if trimmed.is_empty() {
        "Don't ".to_string()
    } else {
        format!("Don't {trimmed}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    #[test]
    fn slugify_matches_expected_format() {
        assert_eq!(
            slugify("Don't check emails before noon!"),
            "dont-check-emails-before-noon"
        );
    }

    #[test]
    fn ensure_dont_prefix_adds_when_missing() {
        assert_eq!(ensure_dont_prefix("doomscroll"), "Don't doomscroll");
        assert_eq!(ensure_dont_prefix("Don't snack late"), "Don't snack late");
        assert_eq!(ensure_dont_prefix("don't panic"), "don't panic");
    }

    #[test]
    fn balanced_score_uses_expected_formula() {
        let now = Utc::now();
        let mut doc = TodontDoc {
            profile: Profile {
                username: "Tester".to_string(),
                total_successes: 20,
                initial_load_date: now - Duration::days(2),
                days_passed: 2.2,
                global_last_synced: now,
            },
            history: vec![HistoryEntry {
                id: "dont-scroll".to_string(),
                streak: 5,
                last_checked: Some(now),
            }],
            blocks: vec![
                DocumentBlock::Task(TaskItem {
                    kind: TaskKind::Standard,
                    checked: false,
                    text: "Don't A".to_string(),
                }),
                DocumentBlock::Task(TaskItem {
                    kind: TaskKind::Daily,
                    checked: true,
                    text: "Don't B".to_string(),
                }),
            ],
        };
        let b = doc.balanced_score();
        // (20 + 5) / (ceil(2.2)=3 + 1 active) = 25 / 4 = 6.25
        assert_eq!(b.total_points, 20);
        assert_eq!(b.total_streaks, 5);
        assert_eq!(b.days_passed_ceil, 3);
        assert_eq!(b.active_tasks, 1);
        assert!((b.score - 6.25).abs() < 1e-9);

        let mut rng = StdRng::seed_from_u64(42);
        let outcome = doc.check_task(0, now, &mut rng).expect("should check");
        assert!((1..=2).contains(&outcome.points_earned));
        assert!(matches!(
            doc.check_task(0, now, &mut rng),
            Err(CheckError::AlreadyCheckedStandard)
        ));
    }

    #[test]
    fn persistent_cooldown_blocks_until_six_hours_pass() {
        let now = Utc::now();
        let mut doc = TodontDoc {
            profile: Profile::new("Tester", now),
            history: vec![],
            blocks: vec![DocumentBlock::Task(TaskItem {
                kind: TaskKind::Persistent,
                checked: false,
                text: "Don't doomscroll".to_string(),
            })],
        };

        let mut rng = StdRng::seed_from_u64(7);
        let first = doc.check_task(0, now, &mut rng).expect("first check works");
        assert_eq!(first.new_streak, Some(1));

        // 1 hour later -> still on cooldown
        let one_hour_later = now + Duration::hours(1);
        assert!(matches!(
            doc.check_task(0, one_hour_later, &mut rng),
            Err(CheckError::OnCooldown { .. })
        ));

        // 6 hours later -> sync_time auto-unchecks it
        let six_hours_later = now + Duration::hours(6);
        doc.sync_time(six_hours_later);
        assert!(!doc.tasks()[0].1.checked);

        let second = doc
            .check_task(0, six_hours_later, &mut rng)
            .expect("check after cooldown works");
        assert_eq!(second.new_streak, Some(2));
    }
}
