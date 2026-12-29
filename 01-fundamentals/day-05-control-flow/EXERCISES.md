# Day 05 — Exercises

[Lesson](./README.md) · [Quick reference](./CHEATSHEET.md) · [Solutions](./SOLUTIONS.md)

Use a separate practice package. Predict, run, change the data, and explain the result. Try every task before reading the answer.

## Part A — Write programs

1. **Even or odd.** Write parity(number: i32) -> &'static str returning "Even" or "Odd". Use the remainder operator. Test 0, 7, -8, -7.
2. **Eligibility.** Write allowed(age: u8, has_id: bool, blocked: bool) -> bool. Require age >= 18, ID, and not blocked. Test all boundaries.
3. **Grade.** Write grade(marks: i32) -> &'static str using if/else if. Reject values outside 0–100. Use thresholds 90, 75, 60, 40. Test each boundary immediately below, at and above it.
4. **Short-circuit.** Write within_limit(numerator: u32, divisor: u32) -> bool which returns true only for a nonzero divisor and integer quotient > 2. Test 10/0, 10/2 and 4/2. Explain why the order matters.
5. **If expression.** Return a tuple (bool, &'static str) describing whether a number is positive and what label it should have.
6. **Weekday.** Use match to return "Working day", "Weekend" or "Invalid day" for an i32 day number.
7. **Match ranges.** Rewrite the grading function using inclusive range patterns. Include invalid inputs.
8. **Tuple matching.** Write dashboard(logged_in: bool, admin: bool) -> &'static str using match on a tuple; handle every combination.
9. **Match guards.** Classify an i32 number as negative, zero or positive. Explain why a fallback arm is required when relying on guards.
10. **Early return.** Write order_status(amount: u32, blocked: bool) -> &'static str. Reject blocked customers first, then reject zero, otherwise accept the order.

## Part B — Debug intentional errors

### B1 — Integer condition

```rust,compile_fail
fn main() {
    let number = 2;
    if number {
        println!("Nonzero");
    }
}
```

### B2 — Different types in a comparison

```rust,compile_fail
fn main() {
    let a = 10i32;
    let b = 10u8;
    assert!(a == b);
}
```

### B3 — Mixed branch types

```rust,compile_fail
fn main() {
    let result = if true { 10 } else { "Ten" };
    println!("{result}");
}
```

### B4 — Semicolon in a branch

```rust,compile_fail
fn main() {
    let result = if true { 10; } else { 20 };
    println!("{result}");
}
```

### B5 — Missing else branch

```rust,compile_fail
fn main() {
    let result = if true { 10 };
    println!("{result}");
}
```

### B6 — Non-exhaustive match

```rust,compile_fail
fn main() {
    let n = 1u8;
    match n {
        0 => println!("Zero"),
        1 => println!("One"),
    }
}
```

### B7 — Incompatible match arm types

```rust,compile_fail
fn main() {
    let result = match 1 {
        1 => 100,
        _ => "Unknown",
    };
    println!("{result}");
}
```

### B8 — Guard-only match

```rust,compile_fail
fn main() {
    match 2 {
        n if n > 0 => println!("Positive"),
        n if n <= 0 => println!("Non-positive"),
    }
}
```

## Part C — Logic bugs and runtime behavior

11. The following grading logic compiles. Predict the result for 95 and fix the ordering.

```rust
fn main() {
    let marks = 95;
    let grade = if marks >= 40 {
        "D"
    } else if marks >= 90 {
        "A"
    } else {
        "Fail"
    };
    assert_eq!(grade, "D");
}
```

12. Why does this program print three grades? Change it to print only the highest matching grade.

```rust
fn main() {
    let marks = 95;
    if marks >= 90 {
        println!("A");
    }
    if marks >= 75 {
        println!("B");
    }
    if marks >= 60 {
        println!("C");
    }
}
```

13. Explain why the following deliberately panics. Fix it by guarding the divisor first, and test zero without panicking.

```rust,should_panic
fn wrong(a: u32, b: u32) -> bool {
    a / b > 2 && b != 0
}
fn main() {
    let b = std::hint::black_box(0u32);
    assert!(!wrong(10, b));
}
```

14. Explain why a wildcard at the start of a match can hide later patterns, even though the program compiles with a warning.
15. Show short-circuiting for OR by using a right-hand function that would panic if called. Do not use a statically apparent zero divisor. Verify that a true left operand skips it.

## Part D — Independent mini-project

Build the order discount calculator in the lesson. Use whole rupees (u32); use u64 for intermediate multiplication, round down, and validate eligibility before printing the quote.

| Amount | Blocked | Expected status | Discount if accepted |
|---:|:---:|---|---:|
| 0 | false | Invalid order | Not applicable |
| 0 | true | Rejected | Not applicable |
| 5000 | true | Rejected | Not applicable |
| 999 | false | Accepted | 0 |
| 1000 | false | Accepted | 50 |
| 1001 | false | Accepted | 50 |
| 1999 | false | Accepted | 99 |
| 2000 | false | Accepted | 200 |
| 4999 | false | Accepted | 499 |
| 5000 | false | Accepted | 1000 |

Try u32::MAX as an additional boundary input. For rejected or invalid orders, print only the status. For accepted orders, print the original amount, discount and final amount.

Expected output for the sample (5000, false):

```text
Order Status: Accepted
Original Amount: 5000
Discount: 1000
Final Amount: 4000
```

When ready, compare your version with [the reference program](./src/main.rs).

## Part E — Final assessment

Answer without looking:

1. Why does if require bool? Can the integer 1 be used directly?
2. What is the difference between = and ==?
3. Why does comparing i32 and u8 directly fail? What is a lossless conversion?
4. What are the truth rules of &&, || and !?
5. When does a lazy Boolean operator skip its right operand?
6. What happens if a right operand is skipped but has an invalid type?
7. How do separate if statements differ from else if?
8. Why is checking lower grading thresholds first a logic bug?
9. What is the difference between a compilation error, panic and logical bug?
10. Why does an if expression returning a number usually need else?
11. Why can a semicolon inside one branch cause a type mismatch?
12. What does match exhaustiveness mean?
13. Why does matching all bool values not require a wildcard?
14. Why do match arms have to produce compatible types?
15. What is the difference between pattern | and Boolean ||?
16. What do range patterns and match guards do?
17. How does match destructure a tuple?
18. Why should wildcard patterns generally follow specific patterns?
19. What does return inside a guard clause do?
20. Why widen before discount multiplication? What rounding rule does our example use?

[Check your solutions](./SOLUTIONS.md).
