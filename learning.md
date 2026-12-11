# Rust Learning Log

A running companion guide capturing the Rust concepts, patterns, and mental models encountered while building projects in `Rusty-slops`.

---

## 1. Cargo & Workspaces
- **Workspace (`Cargo.toml`)**: A root `Cargo.toml` with `[workspace]` lets multiple independent Rust projects share one `target/` directory and `Cargo.lock`, saving disk space and compile time.
- **Useful Commands**:
  - `cargo new <name>` — Creates a new binary crate.
  - `cargo check` — Fast type-check and borrow-check without producing a binary.
  - `cargo test` — Runs unit tests (`#[test]`) and integration tests.
  - `cargo clippy` — Linter that teaches idiomatic Rust.
  - `cargo fmt` — Automatic code formatting.

---

## 2. Core Concepts Used in `todonts`

### `enum` + `match` (Algebraic Data Types)
Unlike languages where variants are just numbers or strings, Rust `enum`s can carry data and the compiler guarantees every `match` handles all cases:
- `TaskKind::Standard`, `TaskKind::Persistent`, `TaskKind::Daily` model the three To-Don't constraint types cleanly without fragile string comparisons.

### `Option<T>` and `Result<T, E>` (No `null`, No Uncaught Exceptions)
- Values that might be absent use `Option<T>` (`Some(value)` or `None`).
- Operations that might fail (file I/O, parsing dates, YAML deserialization) return `Result<T, E>` (`Ok(value)` or `Err(error)`).
- The `?` operator propagates errors upward cleanly without boilerplate `try/catch`.

### Ownership & Borrowing (`&T` vs `&mut T` vs `T`)
- Reading data without taking ownership uses an immutable borrow (`&AppState`).
- Modifying data in place uses a mutable borrow (`&mut Document`), and Rust guarantees only one mutable borrow exists at a time—preventing data races and accidental aliasing bugs at compile time.

### Traits & `derive` Macros
- `#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]` automatically generates common behaviors (printing for debug, cloning, equality checks, and YAML/JSON serialization via `serde`).
