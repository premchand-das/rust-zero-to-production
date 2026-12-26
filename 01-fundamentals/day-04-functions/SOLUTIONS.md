# Day 04 — Solutions

[Lesson](./README.md) · [Exercises](./EXERCISES.md) · [Quick reference](./CHEATSHEET.md)

Try the exercises first. These are possible answers, not the only valid implementations. Each runnable example can be used independently.

## Part A — Write functions

### 1. Greeting

```rust
fn greet(name: &str) {
    println!("Hello, {name}!");
}

fn main() {
    greet("Premchand");
    greet("Rust learner");
}
```

greet prints but does not return the text. The omitted return type means ().

### 2. Double

```rust
fn double(number: i32) -> i64 {
    i64::from(number) * 2
}

fn main() {
    assert_eq!(double(4), 8);
    assert_eq!(double(-3), -6);
    assert_eq!(double(i32::MAX), 4_294_967_294);
}
```

### 3. Rectangle

```rust
fn area(width: u32, height: u32) -> u64 {
    u64::from(width) * u64::from(height)
}

fn main() {
    assert_eq!(area(5, 3), 15);
    assert_eq!(area(0, 8), 0);
    assert_eq!(area(u32::MAX, u32::MAX), u64::from(u32::MAX).pow(2));
}
```

### 4. Temperature conversion

```rust
fn celsius_to_fahrenheit(celsius: f64) -> f64 {
    celsius * 9.0 / 5.0 + 32.0
}

fn main() {
    assert!((celsius_to_fahrenheit(0.0) - 32.0).abs() < 1e-9);
    assert!((celsius_to_fahrenheit(100.0) - 212.0).abs() < 1e-9);
    assert!((celsius_to_fahrenheit(-40.0) + 40.0).abs() < 1e-9);
}
```

Finite floating-point calculations can round. The absolute tolerance used here is suitable for these small examples, not a universal comparison rule.

### 5. Tuple result

```rust
fn dimensions(width: u32, height: u32) -> (u64, u64) {
    let w = u64::from(width);
    let h = u64::from(height);
    (w * h, 2 * (w + h))
}

fn main() {
    let (area, perimeter) = dimensions(5, 3);
    assert_eq!((area, perimeter), (15, 16));
    assert_eq!(dimensions(0, 8), (0, 16));
    assert_eq!(
        dimensions(u32::MAX, u32::MAX),
        (u64::from(u32::MAX).pow(2), 4 * u64::from(u32::MAX))
    );
}
```

### 6. Array input

```rust
fn sum_three(values: [i32; 3]) -> i64 {
    i64::from(values[0]) + i64::from(values[1]) + i64::from(values[2])
}

fn main() {
    assert_eq!(sum_three([1, 2, 3]), 6);
    assert_eq!(sum_three([-1, -2, 3]), 0);
    assert_eq!(sum_three([i32::MAX; 3]), 3 * i64::from(i32::MAX));
}
```

### 7. Composition

```rust
fn square(number: i32) -> i64 {
    let n = i64::from(number);
    n * n
}

fn sum_of_squares(a: i32, b: i32) -> i128 {
    i128::from(square(a)) + i128::from(square(b))
}

fn main() {
    assert_eq!(sum_of_squares(3, 4), 25);
    assert_eq!(sum_of_squares(i32::MIN, i32::MIN), 1i128 << 63);
}
```

The largest square is 2^62, which fits i64. Adding two of those produces 2^63, one above i64::MAX. We widen before adding.

### 8. Scope and mutation

```rust
fn increment(value: u8) -> u16 {
    let mut wider = u16::from(value);
    wider += 1;
    wider
}

fn main() {
    let number = 255u8;
    assert_eq!(increment(number), 256);
    assert_eq!(number, 255);
}
```

Another example directly mutates the local parameter with an explicitly restricted input:

```rust
fn increment_small(mut value: u16) -> u16 {
    assert!(value < u16::MAX);
    value += 1;
    value
}

fn main() {
    let number = 5u16;
    assert_eq!(increment_small(number), 6);
    assert_eq!(number, 5);
}
```

Mutating a copied parameter does not change the original. The assertion is a precondition; this variant is not a total function over every u16 value.

## Part B — Fix the errors

### B1 and B2

Declare parameter types and pass exactly the required arguments.

```rust
fn double(number: i32) -> i64 {
    i64::from(number) * 2
}

fn add(a: i32, b: i32) -> i64 {
    i64::from(a) + i64::from(b)
}

fn main() {
    assert_eq!(double(4), 8);
    assert_eq!(add(4, 6), 10);
}
```

### B3

Convert u8 explicitly to i32. This direction is lossless.

```rust
fn double(number: i32) -> i64 {
    i64::from(number) * 2
}

fn main() {
    let number = 5u8;
    assert_eq!(double(i32::from(number)), 10);
}
```

### B4 and B5

Remove the semicolon on the final expression or use explicit return. Match the declared type of the result.

```rust
fn double(number: i32) -> i64 {
    i64::from(number) * 2
}

fn ready() -> bool {
    true
}

fn main() {
    assert_eq!(double(4), 8);
    assert!(ready());
}
```

### B6

Pass the value into the function instead of expecting access to the caller's local binding.

```rust
fn show(name: &str) {
    println!("{name}");
}

fn main() {
    let name = "Rust";
    show(name);
}
```

### B7

Pass an array of length three, or change the signature if you actually need a different length.

```rust
fn first(values: [u8; 3]) -> u8 {
    values[0]
}

fn main() {
    assert_eq!(first([1, 2, 3]), 1);
}
```

### B8

Borrow the string as &str. This allows the caller to continue using its owned String.

```rust
fn show(message: &str) {
    println!("{message}");
}

fn main() {
    let message = String::from("Learning Rust");
    show(&message);
    println!("{message}");
}
```

## Part C — Expressions and return

### 9. Blocks

The first block returns 6. The second contains only statements and evaluates to (). A trailing semicolon can discard an expression's value.

```rust
fn main() {
    let a = {
        let n = 3;
        n * 2;
    };
    assert_eq!(a, ());
}
```

### 10. Early return

```rust
fn nonnegative(number: i32) -> i32 {
    if number < 0 {
        return 0;
    }
    number
}

fn main() {
    assert_eq!(nonnegative(-5), 0);
    assert_eq!(nonnegative(0), 0);
    assert_eq!(nonnegative(12), 12);
}
```

### 11. Returning a String

```rust
fn greeting(name: &str) -> String {
    format!("Hello, {name}!")
}

fn main() {
    let result = greeting("Rust");
    println!("{result}");
    println!("{result}");
    assert_eq!(result, "Hello, Rust!");
}
```

The caller can reuse or test the returned String. A printing-only function returns unit, not the formatted message.

## Part D — Mini-project

The complete runnable implementation lives in [src/main.rs](./src/main.rs). The output test lives in [tests/output.rs](./tests/output.rs).

- Notebook: 2500 × 2 = 5000 paise.
- Pen: 1500 × 3 = 4500 paise.
- Bag: 8000 × 1 = 8000 paise.
- Subtotal: 17,500 paise; shipping: 2500 paise.
- Total: 20,000 paise.

We widen u32 and u16 into u64 before multiplying. A maximum line cost is less than 2^48; even three such lines plus a u32 shipping amount fit within u64. Formatting uses integer division by 100 and remainder modulo 100, with two-digit zero padding.

Run:

```powershell
cargo fmt --check
cargo check
cargo clippy --all-targets -- -D warnings
cargo test
cargo run
```

## Part E — Knowledge check answers

1. Functions name reusable operations and separate responsibilities.
2. No, not two ordinary definitions of main in the same binary entry-point scope. Separate binaries can each have their own main.
3. A signature describes a function's input/output interface. Parameters are named inputs in the definition; arguments are values supplied at a call.
4. Rust requires explicit types for parameters of ordinary named functions; these are part of the contract.
5. The arrow introduces a return type; () is the unit type with one value, ().
6. println! is a macro, returns unit and writes output rather than returning its text.
7. An expression evaluates to a value (possibly unit); a statement performs an action such as declaring a binding.
8. The semicolon makes the tail expression an expression statement, discarding its value; if the block then ends without a tail value it evaluates to unit.
9. An explicit return can leave a function early, especially for special cases.
10. No. Ordinary functions cannot capture caller-local bindings; pass the value as an argument.
11. i32 is Copy, so changing the local parameter does not change the caller's value.
12. Tuples and arrays are types that can appear in function signatures; array length is part of the type.
13. String passes ownership of an owned string; &str borrows text. More details in the ownership lessons.
14. No ordinary function overloading by parameter types within one scope.
15. A returned value can be passed into other functions and checked with assertions.
16. If arithmetic overflows an original narrow type, casting afterward does not undo that overflow. Widen first.
17. Unit tests check specific units of logic; integration tests exercise the package through its external interface (here the binary output).
18. A const fn may be called in a constant context where its operations are permitted. It can also be called at runtime.

[Back to the lesson](./README.md)
