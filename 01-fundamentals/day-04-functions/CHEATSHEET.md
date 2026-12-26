# Day 04 — Functions quick reference

[Lesson](./README.md) · [Exercises](./EXERCISES.md) · [Solutions](./SOLUTIONS.md)

## Function syntax

```rust
fn add(a: i32, b: i32) -> i64 {
    i64::from(a) + i64::from(b)
}

fn main() {
    let result = add(2, 3);
    assert_eq!(result, 5);
}
```

| Syntax | Meaning |
|---|---|
| fn | Define a function |
| add | Function name (prefer snake_case) |
| a: i32 | Named parameter and its type |
| -> i64 | Return type |
| add(2, 3) | Call with arguments 2 and 3 |
| final expression without semicolon | Implicit block result |
| return value; | Explicitly leave the function |
| () | Unit type/value; default return type |

## Common patterns

```rust
fn greet(name: &str) {
    println!("Hello, {name}!");
}

fn double(number: i32) -> i64 {
    i64::from(number) * 2
}

fn min_max(a: i32, b: i32) -> (i32, i32) {
    (a.min(b), a.max(b))
}

fn sum_three(values: [u8; 3]) -> u16 {
    u16::from(values[0]) + u16::from(values[1]) + u16::from(values[2])
}

fn main() {
    greet("Rust");
    assert_eq!(double(4), 8);
    assert_eq!(min_max(4, 2), (2, 4));
    assert_eq!(sum_three([1, 2, 3]), 6);
}
```

## Semicolon trap

| Block shape | Result |
|---|---|
| final 5 + 2 with no semicolon | 7 |
| final 5 + 2; with semicolon | () |
| let declaration only | () |
| return 7; | Leaves the function with 7 |

```rust,compile_fail
fn wrong() -> i32 {
    5 + 2;
}

fn main() {
    println!("{}", wrong());
}
```

```rust
fn correct() -> i32 {
    5 + 2
}

fn another_correct() -> i32 {
    return 5 + 2;
}

fn main() {
    assert_eq!(correct(), another_correct());
}
```

## Passing data

| Parameter | Effect |
|---|---|
| number: i32 | Copies the integer |
| mut number: i32 | Local parameter can be reassigned |
| pair: (u8, bool) | Copies this tuple because every component is Copy |
| values: [u8; 3] | Accepts exactly three u8 values; this array is Copy |
| text: String | Transfers ownership |
| text: &str | Borrows a string slice |

## Diagnose common errors

| Symptom | Check |
|---|---|
| Missing type | Declare each parameter's type |
| Wrong argument count | Match the signature |
| Mismatched types | Convert explicitly when valid |
| Expected number, found unit | Check tail expression or return |
| Name not found | Pass caller-local data as an argument |
| Array-size mismatch | Match the specified length |
| Use of moved value | Borrow instead when appropriate |
| Duplicate function definition | Use distinct names in the same scope |

## Run and test

```powershell
cargo check
cargo run
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Remember: choose types deliberately, widen before arithmetic, return reusable data, and test typical and boundary inputs.

[Back to course index](../README.md)
