# Day 07 — Revision exercises

[Lesson](./README.md) · [Assessment](./ASSESSMENT.md) · [Solutions](./SOLUTIONS.md) · [Quick reference](./CHEATSHEET.md)

Try independently. For a prediction task, write down your answer before running the code. For a coding task, test normal and boundary cases. The stage assessment is separate.

## Part A — Build small functions

1. Write widen_sum(a: u8, b: u8) -> u16. Verify (200, 200) and (255, 255).
2. Write sum_three(values: [u32; 3]) -> u64 using a for loop. Test all three maximum u32 inputs, and zeros.
3. Write total_and_count(values: &[u32]) -> (u64, usize), adding only nonzero values. Use checked_add for the sum and test an empty slice.
4. Write classify(amount: u32, blocked: bool) -> &'static str. Return "Rejected", "Invalid", or "Accepted" with blocked taking priority; implement it both as if and as match.
5. Write a discount function for thresholds 5000, 2000, 1000, and compute a whole-rupee discount with a widened multiplication. Test every boundary (one below, exact, one above).
6. Write first_large(values: &[u32], threshold: u32) -> Option<usize> using enumerate and early return. Test missing, empty, first and repeated matching inputs.

## Part B — Explain and repair

### B1: mixed types

```rust,compile_fail
fn main() {
    let n = 42u8;
    let m = -10i32;
    println!("{}", n + m);
}
```

### B2: incorrect return

```rust,compile_fail
fn add(a: i32, b: i32) -> i64 {
    i64::from(a) + i64::from(b);
}

fn main() {
    println!("{}", add(1, 2));
}
```

### B3: assigning a different type

```rust,compile_fail
fn main() {
    let mut n = 5;
    n = "Five";
    println!("{n}");
}
```

### B4: incomplete match

```rust,compile_fail
fn main() {
    let record = (1000u32, false);
    match record {
        (_, true) => println!("Rejected"),
        (0, false) => println!("Invalid"),
    }
}
```

### B5: index out of bounds

```rust,should_panic
fn main() {
    let values = [1, 2, 3];
    let end = std::hint::black_box(values.len());
    println!("{}", values[end]);
}
```

### B6: moved data

```rust,compile_fail
fn main() {
    let names = [String::from("Rust"), String::from("Cargo")];
    for name in names {
        println!("{name}");
    }
    println!("{names:?}");
}
```

## Part C — Logic bugs

7. Explain why this valid program gives the wrong grade for 95. Fix it and test 39, 40, 89, 90, 95.

```rust
fn main() {
    let marks = 95;
    let grade = if marks >= 40 { "D" } else if marks >= 90 { "A" } else { "Fail" };
    assert_eq!(grade, "D");
}
```

8. The next illustration could loop forever. Do not run it unchanged. Explain what progress is skipped and repair it.

```text
let mut count = 0;
while count < 5 {
    if count == 2 {
        continue;
    }
    count += 1;
}
```

9. Demonstrate short-circuit evaluation by guarding integer division before checking the quotient. What would happen if the division occurred first and the divisor were zero?
10. A classmate uses total = (amount * percentage / 100) as u64 for u32 operands. Why is this wrong for some amounts? Repair it.

## Part D — Parse and process text

11. Write parse_amount(text: &str) -> Option<u32>. Test "1000", "0", "-1", "abc", "4294967296" and "4294967295". Do not unwrap untrusted input.
12. Split "quote   5000 false" into words, validate the command and exact argument count, then parse values. Compare "quote 5000 false extra" and "quote 5000".
13. Write a minimal echo CLI (see the [lesson](./README.md#9-terminal-input-minimum-new-concepts)) that accepts lines until exit or EOF. Explain the difference between trimming whitespace and parsing a number. Try it in a real terminal.

## Part E — Capstone implementation

Build Order Desk from the [requirements](./README.md#10-stage-1-capstone-order-desk-cli). Start from a blank Rust project and proceed in stages.

- [ ] Implement independently testable amount and discount calculations.
- [ ] Handle help, summary, quote and exit commands.
- [ ] Reject incorrect argument counts and unparseable inputs.
- [ ] Count blocked and zero orders, in that priority order.
- [ ] Accumulate accepted orders only.
- [ ] Enforce the 1000-record limit, without blocking help/summary/exit.
- [ ] Test all boundaries, malformed input, multiple commands, and EOF.
- [ ] Format, compile, lint and run tests.

Use the exact sample in the lesson, then create your own test session. Only after an independent attempt, compare the [reference implementation](./src/main.rs).

## Part F — Checkpoint

Complete the [Stage 1 assessment](./ASSESSMENT.md) without hints. Explain your mistakes using compiler diagnostics or test output.

[Solutions](./SOLUTIONS.md).
