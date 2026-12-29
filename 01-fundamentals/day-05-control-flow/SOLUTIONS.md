# Day 05 — Solutions

[Lesson](./README.md) · [Exercises](./EXERCISES.md) · [Quick reference](./CHEATSHEET.md)

Try independently first; these are one possible set of solutions.

## Part A

### 1. Even or odd

```rust
fn parity(number: i32) -> &'static str {
    if number % 2 == 0 { "Even" } else { "Odd" }
}

fn main() {
    assert_eq!(parity(0), "Even");
    assert_eq!(parity(7), "Odd");
    assert_eq!(parity(-8), "Even");
    assert_eq!(parity(-7), "Odd");
}
```

### 2. Eligibility

```rust
fn allowed(age: u8, has_id: bool, blocked: bool) -> bool {
    age >= 18 && has_id && !blocked
}

fn main() {
    assert!(!allowed(17, true, false));
    assert!(allowed(18, true, false));
    assert!(allowed(19, true, false));
    assert!(!allowed(20, false, false));
    assert!(!allowed(20, true, true));
}
```

### 3. Grade

```rust
fn grade(marks: i32) -> &'static str {
    if !(0..=100).contains(&marks) {
        "Invalid"
    } else if marks >= 90 {
        "A"
    } else if marks >= 75 {
        "B"
    } else if marks >= 60 {
        "C"
    } else if marks >= 40 {
        "D"
    } else {
        "Fail"
    }
}

fn main() {
    assert_eq!(grade(-1), "Invalid");
    assert_eq!(grade(0), "Fail");
    assert_eq!(grade(39), "Fail");
    assert_eq!(grade(40), "D");
    assert_eq!(grade(41), "D");
    assert_eq!(grade(59), "D");
    assert_eq!(grade(60), "C");
    assert_eq!(grade(61), "C");
    assert_eq!(grade(74), "C");
    assert_eq!(grade(75), "B");
    assert_eq!(grade(76), "B");
    assert_eq!(grade(89), "B");
    assert_eq!(grade(90), "A");
    assert_eq!(grade(91), "A");
    assert_eq!(grade(100), "A");
    assert_eq!(grade(101), "Invalid");
}
```

The contains method checks membership in the inclusive range. You could instead use marks < 0 || marks > 100.

### 4. Guard division

```rust
fn within_limit(numerator: u32, divisor: u32) -> bool {
    divisor != 0 && numerator / divisor > 2
}

fn main() {
    assert!(!within_limit(10, 0));
    assert!(within_limit(10, 2));
    assert!(!within_limit(4, 2));
}
```

### 5. Tuple result

```rust
fn check_number(number: i32) -> (bool, &'static str) {
    if number > 0 {
        (true, "Positive")
    } else {
        (false, "Zero or negative")
    }
}
fn main() {
    assert_eq!(check_number(-10), (false, "Zero or negative"));
    assert_eq!(check_number(0), (false, "Zero or negative"));
    assert_eq!(check_number(1), (true, "Positive"));
}
```

### 6. Day number

```rust
fn day_type(day: i32) -> &'static str {
    match day {
        1..=5 => "Working day",
        6 | 7 => "Weekend",
        _ => "Invalid day",
    }
}
fn main() {
    assert_eq!(day_type(1), "Working day");
    assert_eq!(day_type(5), "Working day");
    assert_eq!(day_type(6), "Weekend");
    assert_eq!(day_type(7), "Weekend");
    assert_eq!(day_type(8), "Invalid day");
}
```

### 7. Grade as match

```rust
fn grade(marks: i32) -> &'static str {
    match marks {
        90..=100 => "A",
        75..=89 => "B",
        60..=74 => "C",
        40..=59 => "D",
        0..=39 => "Fail",
        _ => "Invalid",
    }
}
fn main() {
    assert_eq!(grade(101), "Invalid");
    assert_eq!(grade(90), "A");
    assert_eq!(grade(89), "B");
    assert_eq!(grade(75), "B");
    assert_eq!(grade(60), "C");
    assert_eq!(grade(40), "D");
    assert_eq!(grade(39), "Fail");
    assert_eq!(grade(-1), "Invalid");
}
```

### 8. Tuple matching

```rust
fn dashboard(logged_in: bool, admin: bool) -> &'static str {
    match (logged_in, admin) {
        (true, true) => "Admin Dashboard",
        (true, false) => "User Dashboard",
        (false, _) => "Please log in",
    }
}
fn main() {
    assert_eq!(dashboard(true, true), "Admin Dashboard");
    assert_eq!(dashboard(true, false), "User Dashboard");
    assert_eq!(dashboard(false, true), "Please log in");
    assert_eq!(dashboard(false, false), "Please log in");
}
```

### 9. Guards

```rust
fn sign(number: i32) -> &'static str {
    match number {
        n if n < 0 => "Negative",
        n if n > 0 => "Positive",
        _ => "Zero",
    }
}

fn main() {
    assert_eq!(sign(-1), "Negative");
    assert_eq!(sign(1), "Positive");
    assert_eq!(sign(0), "Zero");
}
```

The unguarded wildcard covers cases not proven by patterns. The compiler does not use the Boolean guards to establish exhaustiveness.

### 10. Early return

```rust
fn order_status(amount: u32, blocked: bool) -> &'static str {
    if blocked {
        return "Rejected";
    }
    if amount == 0 {
        return "Invalid order";
    }
    "Accepted"
}

fn main() {
    assert_eq!(order_status(5000, true), "Rejected");
    assert_eq!(order_status(0, true), "Rejected");
    assert_eq!(order_status(0, false), "Invalid order");
    assert_eq!(order_status(1, false), "Accepted");
}
```

## Part B

### B1 and B2

Use a Boolean comparison, and convert in a direction that preserves every possible value.

```rust
fn main() {
    let number = 2;
    assert!(number != 0);
    let a = 10i32;
    let b = 10u8;
    assert!(a == i32::from(b));
}
```

### B3, B4 and B5

Choose a compatible result type, remove the trailing semicolon from a tail expression, and add an else for a non-unit result.

```rust
fn main() {
    let number = 10;
    let a = if number > 5 { "Ten" } else { "Small" };
    let b = if number > 5 { 10 } else { 20 };
    let c = if number > 5 { 10 } else { 0 };
    assert_eq!((a, b, c), ("Ten", 10, 10));
}
```

### B6, B7 and B8

Cover every possible input, choose a common arm type, and add an unguarded fallback.

```rust
fn main() {
    let a = match 1u8 {
        0 => "Zero",
        1 => "One",
        _ => "Other",
    };
    let b = match 1 {
        1 => "100",
        _ => "Unknown",
    };
    let c = match 2 {
        n if n > 0 => "Positive",
        _ => "Non-positive",
    };
    assert_eq!((a, b, c), ("One", "100", "Positive"));
}
```

## Part C

### 11 and 12. Condition order and independent statements

The first true branch wins in an else-if chain. Independent conditions run separately, so overlapping thresholds produce multiple messages.

```rust
fn grade(marks: i32) -> &'static str {
    if marks >= 90 {
        "A"
    } else if marks >= 75 {
        "B"
    } else if marks >= 60 {
        "C"
    } else if marks >= 40 {
        "D"
    } else {
        "Fail"
    }
}

fn main() {
    assert_eq!(grade(95), "A");
    assert_eq!(grade(70), "C");
}
```

For input validation, use the full solution in task 3.

### 13. Reversed guard

The quotient is attempted before checking the divisor, so a runtime zero divisor panics. The correct order is demonstrated in task 4.

### 14. Unreachable arm

A wildcard matches every value that reaches it. If placed first, no subsequent pattern can be selected.

```rust
fn main() {
    let value = 2;
    let message = match value {
        2 => "Two",
        _ => "Other",
    };
    assert_eq!(message, "Two");
}
```

### 15. OR short-circuit

```rust
fn right() -> bool {
    panic!("This function must not run");
}

fn main() {
    let left = true;
    assert!(left || right());
}
```

The right operand remains type-checked, but is not evaluated.

## Part D — Reference project

[Complete source and unit tests](./src/main.rs) · [Output integration test](./tests/output.rs)

The discount percentages are checked from highest to lowest: 20, 10, 5, 0. Rejection is checked before amount validation. If accepted, calculate the discount with a widened integer multiplication, divide by 100 to round down, then subtract the discount from the original amount. Maximum products fit safely in u64; the discount is no larger than the original u32 value.

The reference separates report construction into its own function so tests can also verify that invalid or blocked orders contain no quote. Your solution need not use that extra function.

```bash
cargo fmt --check
cargo check --locked
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo run --locked
```

## Part E — Assessment answers

1. if requires bool; Rust has no implicit integer truthiness.
2. = assigns (or binds in let syntax); == compares values.
3. The two integer types are distinct and do not compare directly; i32::from(u8_value) is lossless.
4. AND requires both true, OR requires at least one true, NOT flips a bool.
5. false && right and true || right skip evaluating right.
6. It is still type-checked; invalid code can fail compilation even if not evaluated.
7. Independent if statements each evaluate their own condition; else-if stops at the first true branch.
8. A lower threshold may match first and incorrectly hide the higher grade.
9. A compile error prevents ordinary compilation; a panic interrupts execution; a logic bug produces the wrong behavior despite compiling.
10. A false condition without else implicitly yields unit, so a non-unit true branch is incompatible.
11. It discards the tail expression's value so the branch may produce unit instead.
12. Every possible input must be covered by the match's patterns, accounting for guarded patterns not providing unconditional coverage.
13. true and false cover every bool.
14. The match expression needs a coherent result type; Rust checks every arm.
15. Pattern | selects an alternative pattern; || is lazy Boolean OR.
16. Ranges match inclusive bounds with ..=; guards impose an extra Boolean condition.
17. Tuple patterns match the components and may bind or ignore them.
18. Wildcards can make later arms unreachable.
19. return exits the current function immediately, skipping the remaining body.
20. Widening avoids overflowing u32 during multiplication; this exercise rounds down to whole rupees using integer division.

[Back to the lesson](./README.md).
