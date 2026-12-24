# Day 02 — Suggested solutions

[Exercises](./EXERCISES.md) | [Lesson](./README.md)

These are examples, not the only valid answers.

## 1. Store information

```rust
fn main() {
    let nickname = "Alex";
    let lessons: u32 = 2;
    let hours = 1.5;
    let learning = true;
    println!("{nickname}: {lessons}, {hours}, {learning}");
}
```

## 2. Fix immutability

```rust
fn main() {
    let mut score = 10;
    println!("{score}");
    score = 15;
    println!("{score}");
}
```

The original binding was immutable; mut permits reassignment. Output: 10, then 15 on a new line.

## 3. Match the expected type

```rust
fn main() {
    let mut count: u32 = 3;
    println!("{count}");
    count = 4;
    println!("{count}");
}
```

The new value must have the binding's expected type. Output: 3, then 4.

## 4. Shadowing

```rust
fn main() {
    let language = "   Rust   ";
    let language = language.trim();
    let language = language.to_uppercase();
    println!("{language}");
}
```

The initial and trimmed bindings are &str; uppercase creates a String. Output: RUST.

## 5. Block scope

```text
30
10
```

The binding in the inner block temporarily hides the outer one.

## 6. Constants

```rust
const DAILY_GOAL: u32 = 3;
const WEEKLY_GOAL: u32 = DAILY_GOAL * 7;

fn main() {
    println!("{DAILY_GOAL}");
    println!("{WEEKLY_GOAL}");
}
```

Output: 3 and 21. Constants require explicit types and constant expressions; mut is not permitted.

## 7. Mini-project

See [src/main.rs](./src/main.rs) after writing your version.

The expected report is:

```text
Study Progress
Learner: Alex
Completed: 4/10
Remaining: 6
Progress: 40%
```

## 8. Knowledge check

1. let introduces a named variable binding.
2. No. The compiler determines a fixed type during compilation.
3. mut.
4. No. A reassignment must satisfy the existing binding's type.
5. It creates a new binding that shadows the original one.
6. The outer binding becomes accessible again.
7. A type annotation and a compile-time evaluable initializer; constants also cannot be mutable.
8. It guards against accidental reassignment and clarifies intent.
9. Add an amount to the current value and assign the result.
10. Yes; unlike const, an immutable local can be initialized from a value computed at runtime.

Return to the [completion checklist](./README.md#completion-checklist).
