# Stage 1 — Cumulative assessment (Days 01–07)

[Lesson](./README.md) · [Exercises](./EXERCISES.md) · [Solutions](./SOLUTIONS.md)

This checkpoint tests reasoning and practical coding. Do not read the solutions until after your independent attempt. Predict before running. If a snippet fails, identify whether it is a compile error, runtime panic or logic bug.

**Suggested score:** 55 points. Part A: 20 × 1 point; Part B: 10 × 2 points (result and reason); Part C: 3 × 5 points. Use the rubric to identify your weak areas, not as a certification of readiness for production.

## Part A — Explain (20 points)

1. What do rustup, rustc and Cargo each do?
2. What is the difference between cargo check, cargo run and cargo test?
3. Why is println! written with !? Can a single binary have two main definitions in the same module?
4. What is the difference between let, let mut and const?
5. How does shadowing differ from changing a mutable variable?
6. What are the ranges of u8 and i8, and why?
7. Why does Rust reject a direct mixed u8 + i32 operation? Which lossless conversion could help?
8. What does widening before arithmetic mean? Why is widening afterward unsafe?
9. What is the difference between a tuple and an array?
10. Why does [u32; 3] differ from [u32; 4]?
11. What is the difference between a function parameter and an argument?
12. What is the unit type, and why is println! different from returning a value?
13. What does adding a semicolon to a function's tail expression do?
14. Why can't one ordinary function read another function's local variable by name?
15. What are the truth rules of &&, || and !? What does short-circuiting mean?
16. Why can an else-if chain give an incorrect grade even if every expression compiles?
17. What does exhaustive match mean? Why is a wildcard not always necessary?
18. When should you use loop, while and for? Which supports a break value?
19. What are the differences between break, continue and return?
20. Why can a loop over an array of String consume it, while shared-reference iteration preserves it?

## Part B — Predict before executing (20 points)

For each, state (a) what happens and (b) why. Code blocks with a failure are marked to allow documentation tests to verify them; the marker itself is not a substitute for explaining the cause.

### B1

```rust
fn main() {
    let mut x = 5;
    x += 2;
    let x = x * 3;
    println!("{x}");
}
```

### B2

```rust,compile_fail
fn main() {
    let n: u8 = 256;
    println!("{n}");
}
```

### B3

```rust
fn calculate(values: [i32; 3]) -> (i64, usize) {
    let mut total = 0i64;
    for value in values {
        total += i64::from(value);
    }
    (total, values.len())
}

fn main() {
    println!("{:?}", calculate([10, -5, 20]));
}
```

### B4

```rust,compile_fail
fn value() -> i32 {
    100;
}
fn main() {
    println!("{}", value());
}
```

### B5

```rust
fn main() {
    let blocked = true;
    let divisor = 0;
    if !blocked && 10 / divisor > 2 {
        println!("Allowed");
    } else {
        println!("Denied");
    }
}
```

### B6

```rust
fn main() {
    let marks = 90;
    if marks >= 40 {
        println!("D");
    } else if marks >= 90 {
        println!("A");
    }
}
```

### B7

```rust,compile_fail
fn main() {
    let n = 2;
    let result = match n {
        1 => "One",
        2 => 200,
        _ => "Other",
    };
    println!("{result}");
}
```

### B8

```rust
fn main() {
    for n in 0..=5 {
        if n == 2 {
            continue;
        }
        if n == 4 {
            break;
        }
        println!("{n}");
    }
}
```

### B9

```rust
fn main() {
    let mut sum = 0;
    for i in 1..=2 {
        for j in 1..=3 {
            sum += i * j;
        }
    }
    println!("{sum}");
}
```

### B10

```rust,should_panic
fn main() {
    let data = [6, 12, 18];
    let index = std::hint::black_box(3);
    println!("{}", data[index]);
}
```

## Part C — Write code (15 points)

### C1. Count and sum

Write analyze(values: &[u32]) -> (usize, u64) returning the count and sum of nonzero items. Use a loop, continue, an accumulator and safe addition. Test empty input, [10, 0, 20], and two u32::MAX values.

### C2. Order classification

Write classify(amount: u32, blocked: bool) -> &'static str using an exhaustive tuple match. Blocked takes priority over zero; return "Rejected", "Invalid" or "Accepted". Test all four combinations of zero/nonzero and blocked/unblocked.

### C3. CLI command validation and quote

Given a line such as "quote 5000 false", accept exactly three words and the correct command name, parse amount and blocked without panicking, and print the result using the Day 05 thresholds. Use a u64 intermediate for the discount. Test invalid amount, invalid Boolean, extra word, rejected order, invalid zero, and all threshold boundaries. A function returning a result string is fine for assessment; the full interactive project is separate.

## Rubric

- Part A: 1 point for an accurate explanation.
- Part B: 1 point for the correct outcome, 1 for a correct reason.
- Part C (per challenge): 1 for a correct function interface; 2 for logic; 1 for edge-case handling; 1 for checks.
- Review every missed item in its original lesson. Suggested checkpoint: at least 44/55 with no unresolved essential type, loop termination or input-validation misunderstanding before starting Stage 2.

In addition, demonstrate the capstone CLI with a session containing accepted, rejected, invalid and malformed orders plus summary and exit. Explain its data flow. This practical demonstration is separate from the score.

[Check worked answers](./SOLUTIONS.md).
