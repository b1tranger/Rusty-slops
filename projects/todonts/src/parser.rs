use crate::model::{DocumentBlock, HistoryEntry, Profile, TaskItem, TaskKind, TodontDoc};
use anyhow::{Context, Result};
use chrono::Utc;
use serde::{Deserialize, Serialize};

/// Mirror struct used by `serde_yaml` to parse/serialize the YAML Front Matter block.
#[derive(Debug, Serialize, Deserialize)]
struct FrontMatter {
    profile: Profile,
    #[serde(default)]
    history: Vec<HistoryEntry>,
}

/// Parses a `todonts.md` document (YAML Front Matter + Markdown body) into a `TodontDoc`.
pub fn parse_document(input: &str) -> Result<TodontDoc> {
    let (yaml_str, body_str) = split_front_matter(input);

    let (profile, history) = if let Some(yaml) = yaml_str {
        let fm: FrontMatter =
            serde_yaml::from_str(yaml).context("Failed to parse YAML front matter")?;
        (fm.profile, fm.history)
    } else {
        (Profile::new("Anonymous", Utc::now()), Vec::new())
    };

    let blocks = parse_markdown_body(body_str);

    Ok(TodontDoc {
        profile,
        history,
        blocks,
    })
}

/// Serializes a `TodontDoc` back into YAML Front Matter + Markdown text.
pub fn serialize_document(doc: &TodontDoc) -> Result<String> {
    let fm = FrontMatter {
        profile: doc.profile.clone(),
        history: doc.history.clone(),
    };
    let yaml = serde_yaml::to_string(&fm).context("Failed to serialize YAML front matter")?;

    let mut out = String::new();
    out.push_str("---\n");
    out.push_str(&yaml);
    if !yaml.ends_with('\n') {
        out.push('\n');
    }
    out.push_str("---\n");

    for block in &doc.blocks {
        match block {
            DocumentBlock::Heading { level, text } => {
                let hashes = "#".repeat((*level).clamp(1, 6) as usize);
                out.push_str(&format!("{hashes} {text}\n"));
            }
            DocumentBlock::CardSeparator => {
                out.push_str("<<hr>>\n");
            }
            DocumentBlock::Task(task) => {
                out.push_str(task.kind.markdown_prefix(task.checked));
                out.push_str(&task.text);
                out.push('\n');
            }
            DocumentBlock::Text(line) => {
                out.push_str(line);
                out.push('\n');
            }
            DocumentBlock::Blank => {
                out.push('\n');
            }
        }
    }

    Ok(out)
}

/// Splits leading `--- ... ---` YAML front matter from the Markdown body.
fn split_front_matter(input: &str) -> (Option<&str>, &str) {
    let normalized = input.strip_prefix('\u{feff}').unwrap_or(input);
    let Some(rest) = normalized
        .strip_prefix("---\r\n")
        .or_else(|| normalized.strip_prefix("---\n"))
    else {
        return (None, normalized);
    };

    if let Some(end_idx) = rest.find("\n---") {
        let yaml = &rest[..end_idx];
        let after = &rest[end_idx + 4..];
        let body = after
            .strip_prefix("\r\n")
            .or_else(|| after.strip_prefix('\n'))
            .unwrap_or(after);
        (Some(yaml), body)
    } else {
        (None, normalized)
    }
}

/// Parses the Markdown body line-by-line into `DocumentBlock`s.
fn parse_markdown_body(body: &str) -> Vec<DocumentBlock> {
    body.lines().map(parse_line).collect()
}

fn parse_line(line: &str) -> DocumentBlock {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return DocumentBlock::Blank;
    }
    if trimmed == "<<hr>>" {
        return DocumentBlock::CardSeparator;
    }

    // Check three-tier task prefixes (order matters: check `<<[ ]>>` and `<[ ]>` before `[ ]`).
    if let Some(task) = parse_task_line(trimmed) {
        return DocumentBlock::Task(task);
    }

    // Check Markdown headings (`#` .. `######`).
    let hash_count = trimmed.bytes().take_while(|&b| b == b'#').count();
    if (1..=6).contains(&hash_count) && trimmed.as_bytes().get(hash_count) == Some(&b' ') {
        let text = trimmed[hash_count + 1..].trim().to_string();
        return DocumentBlock::Heading {
            level: hash_count as u8,
            text,
        };
    }

    DocumentBlock::Text(line.to_string())
}

fn parse_task_line(trimmed: &str) -> Option<TaskItem> {
    const PATTERNS: &[(&str, TaskKind, bool)] = &[
        ("- <<[ ]>> ", TaskKind::Daily, false),
        ("- <<[x]>> ", TaskKind::Daily, true),
        ("- <<[X]>> ", TaskKind::Daily, true),
        ("- <[ ]> ", TaskKind::Persistent, false),
        ("- <[x]> ", TaskKind::Persistent, true),
        ("- <[X]> ", TaskKind::Persistent, true),
        ("- [ ] ", TaskKind::Standard, false),
        ("- [x] ", TaskKind::Standard, true),
        ("- [X] ", TaskKind::Standard, true),
    ];

    for &(prefix, kind, checked) in PATTERNS {
        if let Some(rest) = trimmed.strip_prefix(prefix) {
            return Some(TaskItem {
                kind,
                checked,
                text: rest.to_string(),
            });
        }
    }
    None
}

/// Returns the default starter Markdown template for a new `todonts.md` file.
pub fn default_markdown_template() -> String {
    let now = Utc::now().to_rfc3339();
    format!(
        r#"---
profile:
  username: Anonymous
  total_successes: 0
  initial_load_date: "{now}"
  days_passed: 0.0
  global_last_synced: "{now}"
history: []
---
# My Constraints
<<hr>>
Keep these boundaries strong today. It is about restraint, not action.
## The Daily To-Don'ts
- <<[ ]>> Don't check emails before noon
- <[ ]> Don't mindlessly infinite scroll
- [ ] Don't keep time-wasting apps on phone

## General Guidelines
<<hr>>
- Daily constraints (`<<[ ]>>`) lock once checked and auto-reset tomorrow.
- Persistent habits (`<[ ]>`) have a 6-hour cooldown after checking.
- Standard tasks (`[ ]`) are one-off boundaries.
"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_preserves_tasks_and_profile() {
        let sample = r#"---
profile:
  username: "Saraf"
  total_successes: 42
  initial_load_date: "2026-07-09T15:09:39Z"
  days_passed: 3.0
  global_last_synced: "2026-07-09T15:09:39Z"
history:
  - id: "dont-check-emails-before-noon"
    streak: 12
    last_checked: "2026-07-09T14:46:00Z"
---
# My Constraints
<<hr>>
- <<[ ]>> Don't check emails before noon
- <[x]> Don't mindlessly infinite scroll
- [ ] Don't keep time-wasting apps on phone
"#;
        let doc = parse_document(sample).expect("parse should succeed");
        assert_eq!(doc.profile.username, "Saraf");
        assert_eq!(doc.profile.total_successes, 42);
        assert_eq!(doc.history.len(), 1);

        let tasks = doc.tasks();
        assert_eq!(tasks.len(), 3);
        assert_eq!(tasks[0].1.kind, TaskKind::Daily);
        assert!(!tasks[0].1.checked);
        assert_eq!(tasks[1].1.kind, TaskKind::Persistent);
        assert!(tasks[1].1.checked);
        assert_eq!(tasks[2].1.kind, TaskKind::Standard);

        let serialized = serialize_document(&doc).expect("serialize should succeed");
        let reparsed = parse_document(&serialized).expect("reparse should succeed");
        assert_eq!(doc, reparsed);
    }
}
