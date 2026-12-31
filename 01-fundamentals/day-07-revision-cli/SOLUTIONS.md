# Day 07 — Worked solutions

[Lesson](./README.md) · [Exercises](./EXERCISES.md) · [Assessment](./ASSESSMENT.md)

Try the exercises and cumulative assessment independently first. Each Rust code block is a standalone runnable example unless marked otherwise. These are possible solutions, not necessarily the only correct approaches.

## Exercises — Part A

### 1. Widen before addition

```rust
fn widen_sum(a: u8, b: u8) -> u16 {
    u16::from(a) + u16::from(b)
}

fn main() {
    assert_eq!(widen_sum(200, 200), 400);
    assert_eq!(widen_sum(255, 255), 510);
}
```

### 2. Fixed-size array

```rust
fn sum_three(values: [u32; 3]) -> u64 {
    let mut sum = 0u64;
    for value in values {
        sum += u64::from(value);
    }
    sum
}

fn main() {
    assert_eq!(sum_three([10, 20, 30]), 60);
    assert_eq!(sum_three([0; 3]), 0);
    assert_eq!(sum_three([u32::MAX; 3]), 3 * u64::from(u32::MAX));
}
```

Three maximum u32 amounts fit u64.

### 3. Shared slice and tuple

```rust
fn total_and_count(values: &[u32]) -> (u64, usize) {
    let mut sum = 0u64;
    let mut count = 0;
    for &value in values {
        if value == 0 {
            continue;
        }
        sum = sum.checked_add(u64::from(value)).expect("sum exceeds u64");
        count += 1;
    }
    (sum, count)
}

fn main() {
    assert_eq!(total_and_count(&[]), (0, 0));
    assert_eq!(total_and_count(&[10, 0, 20]), (30, 2));
}
```

Checked addition prevents a silent wrapped result; in this educational function, expect panics if the sum cannot be represented. Later lessons will replace panic with recoverable errors where appropriate.

### 4. Conditions and patterns

```rust
fn classify_if(amount: u32, blocked: bool) -> &'static str {
    if blocked {
        "Rejected"
    } else if amount == 0 {
        "Invalid"
    } else {
        "Accepted"
    }
}

fn classify_match(amount: u32, blocked: bool) -> &'static str {
    match (amount, blocked) {
        (_, true) => "Rejected",
        (0, false) => "Invalid",
        (_, false) => "Accepted",
    }
}

fn main() {
    for (amount, blocked, expected) in [
        (0, true, "Rejected"),
        (0, false, "Invalid"),
        (1000, true, "Rejected"),
        (1000, false, "Accepted"),
    ] {
        assert_eq!(classify_if(amount, blocked), expected);
        assert_eq!(classify_match(amount, blocked), expected);
    }
}
```

### 5. Discounts

```rust
fn percentage(amount: u32) -> u32 {
    if amount >= 5000 {
        20
    } else if amount >= 2000 {
        10
    } else if amount >= 1000 {
        5
    } else {
        0
    }
}

fn discount(amount: u32) -> u64 {
    u64::from(amount) * u64::from(percentage(amount)) / 100
}

fn main() {
    for (amount, rate) in [
        (999, 0), (1000, 5), (1001, 5),
        (1999, 5), (2000, 10), (2001, 10),
        (4999, 10), (5000, 20), (5001, 20),
    ] {
        assert_eq!(percentage(amount), rate);
    }

    assert_eq!(discount(1999), 99);
    assert_eq!(discount(u32::MAX), 858_993_459);
}
```

### 6. Search

```rust
fn first_large(values: &[u32], threshold: u32) -> Option<usize> {
    for (index, &value) in values.iter().enumerate() {
        if value >= threshold {
            return Some(index);
        }
    }
    None
}

fn main() {
    assert_eq!(first_large(&[], 10), None);
    assert_eq!(first_large(&[1, 2], 10), None);
    assert_eq!(first_large(&[10, 20], 10), Some(0));
    assert_eq!(first_large(&[2, 10, 10], 10), Some(1));
}
```

## Exercises — Part B

B1: Convert the u8 to i32 before adding. B2: Remove the tail semicolon or use explicit return. B3: Use a fresh let to shadow the original binding if a different type is intended.

```rust
fn add(a: i32, b: i32) -> i64 {
    i64::from(a) + i64::from(b)
}

fn main() {
    assert_eq!(i32::from(42u8) + (-10i32), 32);
    assert_eq!(add(1, 2), 3);
    let n = 5;
    assert_eq!(n, 5);
    let n = "Five";
    assert_eq!(n, "Five");
}
```

B4: Cover accepted records too. See classify_match above. B5: The last valid index is length minus one for a nonempty array; direct iteration is safer if no index is needed. B6: Borrow the array rather than moving its owned strings.

```rust
fn main() {
    let values = [1, 2, 3];
    for value in values {
        println!("{value}");
    }
    let names = [String::from("Rust"), String::from("Cargo")];
    for name in &names {
        println!("{name}");
    }
    assert_eq!(names[0], "Rust");
}
```

## Exercises — Part C

7. The lower threshold matches first. Order higher thresholds before lower ones.

```rust
fn grade(marks: u32) -> &'static str {
    if marks >= 90 {
        "A"
    } else if marks >= 40 {
        "D"
    } else {
        "Fail"
    }
}

fn main() {
    assert_eq!(grade(39), "Fail");
    assert_eq!(grade(40), "D");
    assert_eq!(grade(89), "D");
    assert_eq!(grade(90), "A");
    assert_eq!(grade(95), "A");
}
```

This exercise has only two grade thresholds and assumes valid marks. A real grading function would validate input and use its actual grading policy.

8. continue skips the increment when count reaches 2. Move the increment before the check.

```rust
fn main() {
    let mut count = 0;
    while count < 5 {
        count += 1;
        if count == 2 {
            continue;
        }
        println!("{count}");
    }
    assert_eq!(count, 5);
}
```

9. Check the divisor before division; integer division by a runtime zero divisor panics. 10. Widen each operand before multiplication, not just the final result.

```rust
fn quotient_test(a: u32, b: u32) -> bool {
    b != 0 && a / b > 2
}

fn allowed_discount(amount: u32, percentage: u32) -> u64 {
    u64::from(amount) * u64::from(percentage) / 100
}

fn main() {
    assert!(!quotient_test(10, 0));
    assert!(quotient_test(10, 2));
    assert_eq!(allowed_discount(u32::MAX, 20), 858_993_459);
}
```

## Exercises — Parts D and E

11. Return None on invalid parsing rather than unwrapping the result.

```rust
fn parse_amount(text: &str) -> Option<u32> {
    match text.parse::<u32>() {
        Ok(value) => Some(value),
        Err(_) => None,
    }
}

fn main() {
    assert_eq!(parse_amount("1000"), Some(1000));
    assert_eq!(parse_amount("0"), Some(0));
    assert_eq!(parse_amount("-1"), None);
    assert_eq!(parse_amount("abc"), None);
    assert_eq!(parse_amount("4294967296"), None);
    assert_eq!(parse_amount("4294967295"), Some(u32::MAX));
}
```

12. Match exactly the command and two arguments; parse both. 13. See the echo loop in the lesson. trim removes surrounding whitespace, while parse converts text into a typed value and can fail.

```rust
fn parse_quote(line: &str) -> Option<(u32, bool)> {
    let mut words = line.split_whitespace();
    match (words.next(), words.next(), words.next(), words.next()) {
        (Some("quote"), Some(amount), Some(blocked), None) => {
            match (amount.parse::<u32>(), blocked.parse::<bool>()) {
                (Ok(amount), Ok(blocked)) => Some((amount, blocked)),
                _ => None,
            }
        }
        _ => None,
    }
}

fn main() {
    assert_eq!(parse_quote("quote   5000 false"), Some((5000, false)));
    assert_eq!(parse_quote("quote 5000 false extra"), None);
    assert_eq!(parse_quote("quote 5000"), None);
    assert_eq!(parse_quote("quote bad false"), None);
}
```

The complete capstone is in [src/main.rs](./src/main.rs); the [CLI integration tests](./tests/cli.rs) run the actual binary. First implement the core arithmetic, then command parsing and the loop, then tests. The reference uses ordinary arithmetic only where a bound can be proved: each amount fits u32, there are at most 1000 parsed orders, and the largest discount is 20%.

Verify it:

```bash
cargo fmt --check
cargo check --locked
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo run --locked
```

## Assessment — Part A answers

1. rustup manages toolchains; rustc compiles Rust source; Cargo manages packages/builds/dependencies/tests.
2. check performs compilation checks without final executable generation; run builds and executes; test builds and runs tests.
3. println! is a macro; one binary module cannot define two ordinary functions named main.
4. let creates a binding, let mut permits reassignment of that binding, const defines a typed compile-time constant.
5. Shadowing introduces a new binding (possibly another type); reassignment changes the existing value but not its type.
6. u8 has 2^8 unsigned values, 0–255. i8 has 256 signed values, -128–127.
7. These are distinct numeric types; Rust requires a compatible operation. i32::from(u8_value) is lossless.
8. Convert to a sufficiently wide type before the operation; an overflowing intermediate cannot be repaired by converting afterward.
9. A tuple may contain heterogeneous types; an array has one element type and fixed length.
10. The length is part of the array type.
11. A parameter is a named typed input in the definition; an argument is the value supplied at a call.
12. Unit is (); println! produces unit and has the side effect of printing, not a reusable arithmetic result.
13. It turns the tail expression into an expression statement and may cause the block to produce unit.
14. Local scope controls which bindings are visible; explicitly pass or return data.
15. AND needs both true; OR needs at least one true; NOT flips bool. Lazy operators skip the right operand when the left determines the result.
16. The first true branch wins, so broad lower thresholds can hide more specific later thresholds.
17. Patterns must cover every possible input; no wildcard is needed when the actual patterns already cover all cases.
18. loop repeats until explicit exit, while checks a Boolean condition, for traverses iterable values. Only loop supports a value-bearing break to that loop.
19. break exits a loop, continue advances to its next iteration, and return exits the current function.
20. An array of String is not Copy, so by-value iteration moves it; shared borrowing does not consume the owned array.

## Assessment — Part B answers

| Question | Outcome | Reason |
|---|---|---|
| B1 | 21 | 5 + 2 = 7, then the shadowed binding is 7 × 3 |
| B2 | Compile error | 256 cannot fit u8 |
| B3 | (25, 3) | Signed sum is 25; the Copy array is still usable for len |
| B4 | Compile error | Function implicitly returns unit with the trailing semicolon |
| B5 | Denied | !blocked is false, so division is skipped |
| B6 | D | The first true branch masks the higher threshold |
| B7 | Compile error | Incompatible integer and string match arm types |
| B8 | 0, 1, 3 (separate lines) | 2 is skipped; 4 causes break before printing |
| B9 | 18 | (1+2) × (1+2+3) = 18 |
| B10 | Runtime panic | The array index 3 is out of bounds |

## Assessment — Part C

### C1. Count and sum

```rust
fn analyze(values: &[u32]) -> (usize, u64) {
    let mut count = 0;
    let mut sum = 0u64;
    for &value in values {
        if value == 0 {
            continue;
        }
        count += 1;
        sum = sum.checked_add(u64::from(value)).expect("sum exceeds u64");
    }
    (count, sum)
}

fn main() {
    assert_eq!(analyze(&[]), (0, 0));
    assert_eq!(analyze(&[10, 0, 20]), (2, 30));
    assert_eq!(analyze(&[u32::MAX; 2]), (2, 2 * u64::from(u32::MAX)));
}
```

### C2. Match classification

```rust
fn classify(amount: u32, blocked: bool) -> &'static str {
    match (amount, blocked) {
        (_, true) => "Rejected",
        (0, false) => "Invalid",
        (_, false) => "Accepted",
    }
}

fn main() {
    assert_eq!(classify(0, true), "Rejected");
    assert_eq!(classify(0, false), "Invalid");
    assert_eq!(classify(10, true), "Rejected");
    assert_eq!(classify(10, false), "Accepted");
}
```

### C3. Quote processing

```rust
fn quote(line: &str) -> String {
    let mut words = line.split_whitespace();
    let (amount, blocked) = match (words.next(), words.next(), words.next(), words.next()) {
        (Some("quote"), Some(amount), Some(blocked), None) => {
            match (amount.parse::<u32>(), blocked.parse::<bool>()) {
                (Ok(amount), Ok(blocked)) => (amount, blocked),
                _ => return String::from("Invalid input"),
            }
        }
        _ => return String::from("Invalid command"),
    };

    if blocked {
        return String::from("Rejected");
    }
    if amount == 0 {
        return String::from("Invalid");
    }

    let percentage = if amount >= 5000 {
        20u32
    } else if amount >= 2000 {
        10
    } else if amount >= 1000 {
        5
    } else {
        0
    };
    let original = u64::from(amount);
    let discount = original * u64::from(percentage) / 100;
    format!("Accepted: discount={discount} net={}", original - discount)
}

fn main() {
    assert_eq!(quote("quote nope false"), "Invalid input");
    assert_eq!(quote("quote 10 maybe"), "Invalid input");
    assert_eq!(quote("quote 10 false extra"), "Invalid command");
    assert_eq!(quote("quote 0 false"), "Invalid");
    assert_eq!(quote("quote 0 true"), "Rejected");
    assert_eq!(quote("quote 999 false"), "Accepted: discount=0 net=999");
    assert_eq!(quote("quote 1000 false"), "Accepted: discount=50 net=950");
    assert_eq!(quote("quote 1001 false"), "Accepted: discount=50 net=951");
    assert_eq!(quote("quote 1999 false"), "Accepted: discount=99 net=1900");
    assert_eq!(quote("quote 2000 false"), "Accepted: discount=200 net=1800");
    assert_eq!(quote("quote 2001 false"), "Accepted: discount=200 net=1801");
    assert_eq!(quote("quote 4999 false"), "Accepted: discount=499 net=4500");
    assert_eq!(quote("quote 5000 false"), "Accepted: discount=1000 net=4000");
    assert_eq!(quote("quote 5001 false"), "Accepted: discount=1000 net=4001");
    assert_eq!(quote("quote 4294967295 false"), "Accepted: discount=858993459 net=3435973836");
}
```

To review, compare your first independent attempt to the expected outcomes. Record what caused each error and which prior lesson to revisit. The capstone should run safely for the stated local educational inputs; it is not a production application.

[Back to lesson](./README.md).
