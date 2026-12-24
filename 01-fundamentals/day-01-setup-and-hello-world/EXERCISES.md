# Day 01 — Exercises

[Lesson](./README.md) | [Solutions (try first)](./SOLUTIONS.md)

Work inside your separate hello_rust practice project. Predict the output before you run each program. No variables or other advanced concepts are required yet.

## 1. First steps
Print exactly:

```text
I am learning Rust.
Today is Day 01.
```

Hint: use two println! statements.

## 2. Predict the output

```rust
fn main() {
    println!("A");
    // println!("B");
    println!("C");
}
```

Which lines will appear, and why?

## 3. Debug a broken program

```rust
fn main() {
    println!("Welcome")
    println!("Rust!");
}
```

Run cargo check, read the diagnostic, fix the code, then run it. Explain what was missing.

## 4. Explore the build tools

Run cargo check, cargo build, cargo run and cargo build --release separately. Locate the debug and release executables. Record what each command did.

## 5. Mini-project: Developer profile

Write a small program that prints a personal learning card. Example output (use your own details or a nickname):

```text
====================
Developer Profile
Name: Alex
Learning: Rust
Goal: Build reliable APIs
====================
```

Requirements: six lines in order, one main function, no dependencies. Add a comment explaining your goal and run cargo fmt and cargo check.

## 6. Knowledge check

1. What is the difference between source code and an executable?
2. What are the jobs of rustup, rustc and Cargo?
3. Why is there an exclamation mark after println?
4. What is the difference between Cargo.toml and Cargo.lock?
5. What does cargo check do that differs from cargo run?
6. Does a release build guarantee that an application is secure and ready for production?
7. Why should target/ not be committed?

If you can answer in your own words, compare your answers with the solutions.
