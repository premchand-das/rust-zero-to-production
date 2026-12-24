# Day 01 — Suggested solutions

[Exercises](./EXERCISES.md) | [Lesson](./README.md)

Try first. Many solutions are valid; these are examples.

## 1. First steps

```rust
fn main() {
    println!("I am learning Rust.");
    println!("Today is Day 01.");
}
```

## 2. Predict the output

```text
A
C
```

The B statement is commented out, so it does not execute.

## 3. Debugging

```rust
fn main() {
    println!("Welcome");
    println!("Rust!");
}
```

The missing semicolon separates the two macro statements.

## 4. Cargo commands

- cargo check checks compilation without generating the final executable.
- cargo build produces a development executable under target/debug by default.
- cargo run builds if needed and runs it.
- cargo build --release produces a release executable under target/release by default.

## 5. Mini-project

```rust
fn main() {
    // My goal is to build reliable APIs.
    println!("====================");
    println!("Developer Profile");
    println!("Name: Alex");
    println!("Learning: Rust");
    println!("Goal: Build reliable APIs");
    println!("====================");
}
```

## 6. Knowledge check

1. Source code is human-readable program text. An executable contains instructions that the target platform can execute.
2. rustup manages toolchains, rustc compiles Rust, and Cargo coordinates projects, builds, runs, tests and dependencies.
3. println! invokes a macro, rather than an ordinary function.
4. Cargo.toml describes package metadata and dependency requirements; Cargo.lock records resolved dependencies.
5. cargo check checks compilation; cargo run builds if needed and executes the program.
6. No. Production readiness also needs tests, security review, reliability and appropriate deployment practices.
7. target/ contains generated build artifacts that can be recreated and are often large and platform-specific.

Return to the [completion checklist](./README.md#9-completion-checklist).
