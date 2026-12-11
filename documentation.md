# Rusty-slops Technical Documentation

This document tracks the overall architecture, workspace conventions, and version history of `Rusty-slops`.

---

## Workspace Architecture

`Rusty-slops` is organized as a **Cargo Workspace**:
- **Root `Cargo.toml`** declares all projects under `projects/*` as workspace members, sharing `Cargo.lock` and a single `target/` build cache.
- **Pure Core + Thin Interface**: Each project separates domain logic (data models, parsers, persistence) from its user interface (TUI, CLI, or GUI) so core behavior is easy to unit-test.

---

## Projects

### 1. `todonts` (`projects/todonts/`)
A Rust TUI + CLI re-implementation of the local-first **To-Don't** habit reform app:
- **Storage**: Plain-text Markdown file with YAML Front Matter (`todonts.md` by default, compatible with the original `todonts` format).
- **Three-Tier Constraints**:
  - Standard Task (`- [ ]`)
  - Persistent Habit (`- <[ ]>`) with 6-hour cooldown & streak tracking
  - Daily Recurring Constraint (`- <<[ ]>>`) with daily auto-reset & streak tracking
- **Balanced Success Score**: Time-decaying score `(Total Points + Total Streaks) / (Days Passed + Active Tasks)`.
- **Interface**: Interactive `ratatui` Terminal UI plus `clap` CLI subcommands (`list`, `add`, `check`, `status`, `reset`, `tui`).

---

## Changelog

### v0.1.0 (2026-12-11)
- Initialized `Rusty-slops` workspace, `AGENTS.md`, `doc/` archive structure, and root documentation.
- Added first project: `projects/todonts/` (Rust TUI + CLI habit reform app).
