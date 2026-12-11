# todonts (Rust TUI & CLI)

A local-first, *via negativa* habit reform Terminal UI and CLI inspired by [To-Don't](https://github.com/b1tranger/todonts).

Instead of rewarding busywork, **To-Don't** helps you define, track, and enforce boundaries — turning deliberate restraint into measurable progress.

## Features

- **Plain-Text YAML + Markdown Storage**: Stores your profile, streak history, and constraints in a human-readable `.md` file (`todonts.md` by default, or pass `--file <path>`).
- **Three-Tier Constraints**:
  - **Standard Task (`- [ ]`)**: One-off constraint. Awards **+1 to +2** points and locks as checked.
  - **Persistent Habit (`- <[ ]>`)**: Ongoing boundary with a **6-hour cooldown** and streak counter (`🔥`). Awards **+1 to +5** points per check.
  - **Daily Recurring Constraint (`- <<[ ]>>`)**: Daily commitment that locks for today when checked, increments your streak, awards **+1 to +9** points, and auto-resets on the next calendar day.
- **Balanced Success Score**:
  $$\text{Score} = \frac{\text{Total Points} + \text{Total Active Streaks}}{\lceil\text{Days Passed}\rceil + \text{Active Tasks}}$$
  Rewards consistency and discourages hoarding unchecked tasks.
- **Interactive TUI + Quick CLI**: Full `ratatui` terminal interface with keyboard navigation, modals, and `"Don't "` auto-prefixing, plus fast CLI subcommands.

## Usage

```powershell
# Launch the interactive TUI (default)
cargo run -p todonts

# Use a custom markdown file
cargo run -p todonts -- --file my-constraints.md

# CLI subcommands
cargo run -p todonts -- list
cargo run -p todonts -- add "mindlessly scroll social media" --kind persistent
cargo run -p todonts -- check 1
cargo run -p todonts -- status
cargo run -p todonts -- reset
```

## TUI Keybindings

| Key | Action |
| --- | --- |
| `↑` / `k`, `↓` / `j` | Move selection up / down |
| `Space` / `Enter` | Check selected constraint |
| `a` | Add new constraint (auto-prepends `"Don't "`) |
| `Tab` (in Add mode) | Cycle constraint type (Standard / Persistent / Daily) |
| `d` / `Delete` | Delete selected constraint |
| `p` | Toggle Points Distribution modal |
| `?` | Toggle Help & Philosophy modal |
| `s` | Save to disk |
| `q` / `Esc` | Save & quit |
