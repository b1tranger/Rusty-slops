# Repository Rules & Guidelines

This repository (`Rusty-slops`) is a hands-on Rust workspace for building real software ideas from scratch while learning Rust idioms, ownership, type-driven design, and tooling.

## 1. Repository Organization
- **Cargo Workspace**: The root [`Cargo.toml`](Cargo.toml) manages all projects as workspace members so dependencies, builds, and tests stay unified (`cargo test --workspace`, `cargo clippy --workspace`).
- **Project Folders**: Each idea/application lives in its own crate under `projects/<project-name>/` (for example, [`projects/todonts/`](projects/todonts/)), containing:
  - `Cargo.toml`, `src/`, and `tests/`
  - A project-level `README.md` explaining usage, architecture, and keybindings/commands.
- **Documentation & Archives**: All repository-wide documentation, learning notes, and session archives live in [`doc/`](doc/) and the root markdown guides (`README.md`, `documentation.md`, `learning.md`).

## 2. Documentation & Learning Maintenance
- **Automatic Documentation Updates**: Whenever adding new projects, features, fixing bugs, or refactoring components:
  1. Keep [`documentation.md`](documentation.md) and [`learning.md`](learning.md) synchronized with project architecture, crate choices, and release states.
  2. Keep [`README.md`](README.md) updated with setup instructions, workspace layout, and how to run each project.
- **Documentation Maintenance Cadence (`README.md`, `documentation.md`, `learning.md`)**:
  - **Major Update Trigger**: Update full project documentation when a new project crate is created or major architectural features are landed (such as parsers, persistence layers, TUI/CLI modules, or async workflows).
  - Add version/milestone entries to the Changelog in [`documentation.md`](documentation.md) and record Rust concepts, ownership lessons, and design takeaways in [`learning.md`](learning.md).

## 3. Mandatory Prompt, Plan & Walkthrough Archiving
- **Target Location & Serial Session Folders**:
  - All conversation, prompt, plan, and walkthrough records reside inside [`doc/prompts/`](doc/prompts/) in dedicated serial folders named with an incrementing major integer prefix:
    `doc/prompts/<N>. <Session Title>/` (e.g., `doc/prompts/1. Initial Setup and Rust Todonts/`).
  - **Determining `<N>`**: Inspect `doc/prompts/` to find the highest existing major integer prefix across existing session folders and assign `N = N_max + 1` for a new conversation session.
  - **Session Continuity**: Whenever an existing conversation thread is continued or revisited, locate and update **that same session folder** (`doc/prompts/<N>. <Session Title>/`); do NOT create a new major folder `<N+1>` per turn.
- **Required Files Inside `doc/prompts/<N>. <Session Title>/`**:
  1. **`transcript_full.jsonl`**: An exact UTF-8 copy of `<appDataDir>/brain/<conversation-id>/.system_generated/logs/transcript_full.jsonl` (with any raw secrets redacted before committing).
  2. **`conversation.md` (Full Authentic Chat Archive)**: A complete Markdown rendering of the conversation structured sequentially (`## Turn <N>`) with `### 👤 User`, `### 🧠 AI Thinking` (`<details><summary>Click to expand internal reasoning</summary>...</details>`), and `### 🤖 Assistant Response`.
  3. **Companion Plans & Walkthroughs (Fractional Suffixes)**: Stored in the same `doc/prompts/<N>. <Session Title>/` folder when created:
     - Implementation plan: `<N>.1 Implementation Plan - <Plan Title>.md`
     - Walkthrough document: `<N>.2 Walkthrough - <Title>.md`
     - Subsequent plans/walkthroughs in the same session: `<N>.3 ...`, `<N>.4 ...`, etc.
- **Mandatory Secret Redaction & Placeholder Replacement**:
  - **Zero Secrets in Archives & Docs**: Replace any API keys, tokens, passwords, or credentials in user requests, reasoning, code diffs, or responses with descriptive placeholders (e.g., `[REDACTED_SECRET]`).
- **Update Cadence**:
  - At the start of a resumed turn and before sending each final response, sync `transcript_full.jsonl` and regenerate `conversation.md` (with secrets redacted) so the archive stays current.

## 4. Rust Code Quality & Learner-Friendly Standards
- **Tooling Hygiene**:
  - Format all code with `cargo fmt` and check with `cargo clippy --workspace --all-targets`.
  - Write unit tests (`#[cfg(test)]`) for core logic (parsers, state transitions, scoring, persistence) and verify with `cargo test --workspace`.
- **Idiomatic & Safe Rust**:
  - Prefer `Result<T, E>` and `Option<T>` with `?` propagation over `.unwrap()` in application logic; reserve `.expect("invariant")` only for provable invariants or tests.
  - Keep modules small, single-purpose, and shallowly nested; separate pure domain logic (`model`, `parser`, `storage`) from UI/IO (`tui`, `cli`, `main`).
  - Handle variants uniformly with `enum`s and exhaustive `match` expressions rather than ad-hoc stringly-typed flags.
- **Learning-Oriented Comments & Docstrings**:
  - Add concise `///` doc comments on public structs, enums, and functions.
  - Include brief, helpful inline comments explaining *why* a Rust pattern is used (e.g., borrowing vs. cloning, lifetime choices, `serde` attributes, or ownership transfers) so someone new to Rust can read and learn directly from the codebase.

## 5. Commit Message & Chat Summary Generation
- At the end of responses completing substantial work, summarize the work completed across the session (referencing the active session folder in `doc/prompts/<N>. <Session Title>/`).
- Suggest a ready-to-use Git commit message with a structured commit description at the end of the response.
