# Day 04 — Exercises

[Lesson](./README.md) · [Quick reference](./CHEATSHEET.md) · [Solutions](./SOLUTIONS.md)

Try each task in your own Cargo project before reading the answers. Use a single main function per binary. Replace src/main.rs with one experiment at a time. Run cargo check for errors, cargo run for output, and cargo test for tests.

For every task: predict the result, write the code, run it, change an input, explain what happened. Record your actual compiler errors instead of memorizing error numbers.

## Part A — Write functions

1. **Greeting.** Define greet(name: &str) that prints a greeting. Call it with two different names. Explain why its return type is unit.
2. **Double.** Write double(number: i32) -> i64 using i64::from before multiplying. Check 4, -3 and i32::MAX.
3. **Rectangle.** Write area(width: u32, height: u32) -> u64. Widen before multiplication. Test (5, 3), (0, 8), and the largest two allowed inputs.
4. **Temperature.** Write celsius_to_fahrenheit(celsius: f64) -> f64. Use celsius * 9.0 / 5.0 + 32.0. Test 0.0, 100.0 and -40.0. Explain why floats can require tolerance in comparisons.
5. **Tuple result.** Write dimensions(width: u32, height: u32) -> (u64, u64) returning area and perimeter; destructure the result in main. Test (5, 3), (0, 8), and both maximum inputs. This is a mathematical exercise, not geometric validation.
6. **Array input.** Accept exactly three i32 numbers in sum_three(values: [i32; 3]) -> i64. Use explicit widening and return the sum; test positive, negative and maximum values.
7. **Composition.** Write square(number: i32) -> i64 and sum_of_squares(a: i32, b: i32) -> i128. Call square twice and widen both results before addition. Check (3, 4) and (i32::MIN, i32::MIN). Why is i64 sufficient for one square but not for the sum of two arbitrary squares?
8. **Scope and mutation.** Write increment(value: u8) -> u16 by creating a mutable, widened local variable and returning its incremented value. Then write another version with a mutable u16 parameter and a precondition that prevents overflow. Demonstrate that reassigning the local parameter does not mutate the caller's Copy value.

## Part B — Predict and fix the compiler

Each of these snippets is intentionally broken. First predict why it fails, then fix it in your own file.

### B1 — Missing parameter type

```rust,compile_fail
fn double(number) -> i64 {
    i64::from(number) * 2
}

fn main() {
    println!("{}", double(4));
}
```

### B2 — Wrong number of arguments

```rust,compile_fail
fn add(a: i32, b: i32) -> i64 {
    i64::from(a) + i64::from(b)
}

fn main() {
    println!("{}", add(4));
}
```

### B3 — Mismatched types

```rust,compile_fail
fn double(number: i32) -> i64 {
    i64::from(number) * 2
}

fn main() {
    let number: u8 = 5;
    println!("{}", double(number));
}
```

### B4 — Semicolon on the tail expression

```rust,compile_fail
fn double(number: i32) -> i64 {
    i64::from(number) * 2;
}

fn main() {
    println!("{}", double(4));
}
```

### B5 — Wrong return value

```rust,compile_fail
fn ready() -> bool {
    "yes"
}

fn main() {
    println!("{}", ready());
}
```

### B6 — Caller scope

```rust,compile_fail
fn show() {
    println!("{name}");
}

fn main() {
    let name = "Rust";
    show();
}
```

### B7 — Wrong array length

```rust,compile_fail
fn first(values: [u8; 3]) -> u8 {
    values[0]
}

fn main() {
    println!("{}", first([1, 2]));
}
```

### B8 — Moving a String (ownership preview)

```rust,compile_fail
fn show(message: String) {
    println!("{message}");
}

fn main() {
    let message = String::from("Learning Rust");
    show(message);
    println!("{message}");
}
```

## Part C — Expressions and return

9. Predict each value before running this program. Then modify the first block so it returns unit instead of an integer, and explain the difference.

```rust
fn main() {
    let a = {
        let n = 3;
        n * 2
    };
    let b = {
        let n = 3;
        let _ = n * 2;
    };
    assert_eq!(a, 6);
    assert_eq!(b, ());
}
```

10. Write a nonnegative(number: i32) -> i32 that uses an early return for a negative value and otherwise returns the original number. Conditions are a preview of Day 05; use an if block. Test -5, 0 and 12.

11. Write a function that returns a String instead of printing. Print the returned result twice in main. Compare it with a function that only prints.

## Part D — Mini-project: Order summary

An order contains three items. Prices are expressed in paise (100 paise = INR 1), and quantities are whole numbers.

| Item | Unit price (paise) | Quantity |
|---|---:|---:|
| Notebook | 2500 | 2 |
| Pen | 1500 | 3 |
| Bag | 8000 | 1 |

Shipping is 2500 paise. Write five functions:

- line_total(unit_price: u32, quantity: u16) -> u64
- subtotal(items: [(u32, u16); 3]) -> u64
- quote(items: [(u32, u16); 3], shipping: u32) -> (u64, u64)
- format_amount(paise: u64) -> String
- main() — supplies data and prints the report.

Your output should be:

```text
Order Summary
Subtotal: INR 175.00
Shipping: INR 25.00
Total: INR 200.00
```

Test your logic with a zero quantity, zero shipping, a price of 7 paise, and maximum input values. Convert before multiplying, never after an overflowing operation. Do not use floating-point currency arithmetic. This project is deliberately educational: no live payment, tax, discounts or input validation.

When done, compare with [source](./src/main.rs), [tests](./tests/output.rs) and the [solutions](./SOLUTIONS.md).

## Part E — Explain without looking

1. Why do we divide a program into functions?
2. Can a binary have two functions named main?
3. What is a function signature? What is the difference between a parameter and an argument?
4. Why must ordinary named function parameters have declared types?
5. What does -> mean? What does () mean as the return type?
6. Is println! a function? Does it return the printed text?
7. What is the difference between a statement and an expression?
8. Why can a semicolon after a tail expression cause a type error?
9. When might an explicit return help?
10. Can a function read a local variable defined in its caller simply by using its name?
11. What happens when you pass an i32 to a function and change the parameter inside it?
12. Why can we pass a tuple or fixed-size array to a function? Does array length affect its type?
13. What is the difference between a String parameter and a &str parameter?
14. Can two ordinary functions in one scope share a name if their parameter types differ?
15. How does a function returning a value help composition and testing?
16. Why is widening before arithmetic important in the order project?
17. What is the difference between a unit test and an integration test?
18. Optional: when might a const fn be used? Does that force all its calls to run at compile time?

## Completion

- [ ] I wrote the functions myself.
- [ ] I reproduced and fixed all eight compiler errors.
- [ ] I can explain the return value of a block.
- [ ] I ran my own mini-project, including boundary tests.
- [ ] I answered the questions before checking solutions.

[Check solutions](./SOLUTIONS.md) · [Back to lesson](./README.md)
