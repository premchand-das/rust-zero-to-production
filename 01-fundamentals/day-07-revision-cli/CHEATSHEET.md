# Day 07 — Fundamentals quick reference

[Lesson](./README.md) · [Exercises](./EXERCISES.md) · [Assessment](./ASSESSMENT.md)

## Cargo workflow

```bash
cargo check
cargo run
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```

## Key rules

| Concept | Rule |
|---|---|
| Binding | let creates a binding; let mut permits reassignment |
| Shadowing | A fresh let may use a different type |
| Integer types | Choose signedness and size; widen before arithmetic |
| Tuple | Related values of potentially different types |
| Array | Same element type, fixed length |
| Slice | Shared or mutable view with runtime length |
| Function | Typed inputs and declared return value; local scope |
| Tail expression | Final expression supplies a value without trailing semicolon |
| if and while | Condition must evaluate to bool |
| match | First matching arm; every possible input covered |
| && / \|\| | Lazy Boolean AND / OR |
| for | Iterate range or values |
| loop | Repeat until a break, return or other exit |
| break / continue | Stop loop / skip iteration |
| Borrow | & reads, &mut permits mutation |

## Safe accumulator

```rust
fn sum(values: &[u32]) -> u64 {
    let mut total = 0u64;
    for &value in values {
        total = total.checked_add(u64::from(value)).expect("sum exceeds u64");
    }
    total
}

fn main() {
    assert_eq!(sum(&[10, 20, 30]), 60);
}
```

## Parse terminal data

```rust
fn parse_amount(text: &str) -> Option<u32> {
    match text.parse::<u32>() {
        Ok(value) => Some(value),
        Err(_) => None,
    }
}

fn main() {
    assert_eq!(parse_amount("42"), Some(42));
    assert_eq!(parse_amount("-1"), None);
}
```

Option and Result are previews of later lessons. The main lesson explains why the CLI checks parsing rather than unwrapping it.

## Command examples

```text
help
quote 5000 false
quote 0 false
quote 3000 true
summary
exit
```

## Verification checklist

- Test both sides of a threshold, including the equality case.
- Test empty, zero, invalid, maximum and repeated input.
- Verify count and monetary totals rather than relying on successful compilation.
- Avoid infinite loops and indexing beyond length.
- Keep reusable calculation functions independent from terminal I/O.

[Back to course index](../README.md).
