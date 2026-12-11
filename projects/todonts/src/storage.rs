use crate::model::TodontDoc;
use crate::parser::{default_markdown_template, parse_document, serialize_document};
use anyhow::{Context, Result};
use chrono::Utc;
use std::fs;
use std::path::{Path, PathBuf};

/// Returns the default `todonts.md` path in the current working directory.
pub fn default_file_path() -> PathBuf {
    PathBuf::from("todonts.md")
}

/// Loads a `TodontDoc` from `path`, creating it from the default template if it does not exist,
/// then synchronizes time-based state (elapsed days, expired cooldowns, daily resets).
pub fn load_or_create(path: &Path) -> Result<TodontDoc> {
    if !path.exists() {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).with_context(|| {
                    format!("Failed to create parent directory for {}", path.display())
                })?;
            }
        }
        let template = default_markdown_template();
        fs::write(path, &template)
            .with_context(|| format!("Failed to write starter file {}", path.display()))?;
    }

    let raw =
        fs::read_to_string(path).with_context(|| format!("Failed to read {}", path.display()))?;
    let mut doc = parse_document(&raw)?;
    doc.sync_time(Utc::now());
    Ok(doc)
}

/// Serializes and writes `doc` to `path`.
pub fn save(path: &Path, doc: &TodontDoc) -> Result<()> {
    let content = serialize_document(doc)?;
    fs::write(path, content).with_context(|| format!("Failed to save {}", path.display()))?;
    Ok(())
}
