# Rusty-slops

A personal Rust learning lab and software workshop — turning ideas into real, working Rust applications while learning Rust's type system, ownership model, and ecosystem.

## Repository Structure

```text
Rusty-slops/
├── AGENTS.md              # Workspace rules, documentation & archiving guidelines
├── Cargo.toml             # Root Cargo workspace configuration
├── README.md              # Overview and quick-start commands
├── documentation.md       # Technical architecture & changelog
├── learning.md            # Rust concepts, idioms, and lessons learned
├── doc/
│   ├── prompts/           # Serialized conversation, plan & walkthrough archives
│   └── notes/             # Design notes and references
└── projects/
    └── todonts/           # First project: To-Don't habit reform TUI + CLI
```

## Prerequisites

- [Rust & Cargo](https://rustup.rs/) (stable toolchain)

## Quick Start

```powershell
# Build all workspace projects
cargo build --workspace

# Run all tests
cargo test --workspace

# Run the first project (To-Don't TUI)
cargo run -p todonts
```

## Projects

1. **[`todonts`](projects/todonts/README.md)** — A local-first, *via negativa* habit reform Terminal UI (TUI) and CLI inspired by [To-Don't](https://github.com/b1tranger/todonts), featuring YAML+Markdown persistence, three-tier constraints, cooldowns, streaks, and time-decaying success scoring.
