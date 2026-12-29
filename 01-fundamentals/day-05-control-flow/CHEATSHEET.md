# Day 05 — Control flow quick reference

[Lesson](./README.md) · [Exercises](./EXERCISES.md) · [Solutions](./SOLUTIONS.md)

## Operators

| Syntax | Meaning |
|---|---|
| == != | Equality and inequality |
| > < >= <= | Ordering comparisons |
| && | Lazy Boolean AND |
| \|\| | Lazy Boolean OR |
| ! | Boolean NOT (on a bool) |
| ..= | Inclusive range pattern |
| \| | Alternative patterns in match |
| _ | Pattern wildcard |

## Conditionals and expressions

```rust
fn grade(marks: i32) -> &'static str {
    if marks >= 90 && marks <= 100 {
        "A"
    } else if marks >= 75 && marks <= 89 {
        "B"
    } else {
        "Other"
    }
}

fn main() {
    assert_eq!(grade(95), "A");
    assert_eq!(grade(80), "B");
}
```

Use Boolean conditions; order overlapping conditions carefully; branches that produce values need compatible types.

## Short-circuit

```rust
fn safe(a: u32, b: u32) -> bool {
    b != 0 && a / b > 2
}

fn main() {
    assert!(!safe(10, 0));
    assert!(safe(10, 2));
}
```

The right operand is skipped at runtime when the left already determines the result. Both operands still need valid types.

## Match patterns

```rust
fn classify(day: u8) -> &'static str {
    match day {
        1..=5 => "Working day",
        6 | 7 => "Weekend",
        _ => "Invalid day",
    }
}

fn main() {
    assert_eq!(classify(6), "Weekend");
}
```

```rust
fn sign(n: i32) -> &'static str {
    match n {
        x if x > 0 => "Positive",
        x if x < 0 => "Negative",
        _ => "Zero",
    }
}
fn main() {
    assert_eq!(sign(0), "Zero");
}
```

## Guard clause

```rust
fn check(blocked: bool) -> &'static str {
    if blocked {
        return "Rejected";
    }
    "Accepted"
}

fn main() {
    assert_eq!(check(true), "Rejected");
}
```

## Diagnose mistakes

| Symptom | Check |
|---|---|
| Expected bool | Use a comparison instead of an integer or assignment |
| Different integer types | Convert explicitly, safely |
| Mismatched branch types | Use a compatible type in each branch; check semicolons |
| Missing else | Supply a compatible false-branch value |
| Non-exhaustive match | Add missing patterns, not necessarily a wildcard |
| Unreachable pattern | Place fallback after specific patterns |
| Incorrect grade | Check threshold ordering |
| Divide-by-zero panic | Guard before division; remember signed overflow cases too |

[Back to course index](../README.md).
