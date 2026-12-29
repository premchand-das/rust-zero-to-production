# Day 04 — Functions, Parameters, Return Values and Expressions

[Course home](../../README.md) | [Day 03](../day-03-data-types/README.md) | [Course index](../README.md)

**Level:** Beginner · **Suggested study time:** 2–3 hours, split into sessions if needed.

## What you will learn

- Define and call functions, and understand why reusable functions matter.
- Distinguish parameters, arguments, return types and return values.
- Understand scope, local bindings, call order and a conceptual call stack.
- Understand statements, expressions, block values and the effect of semicolons.
- Return single values, tuples, and no meaningful value (unit).
- Use explicit return, early return, and compose multiple functions.
- Preview passing values, borrowed text, methods, function pointers and const fn.
- Test small functions and build a modular, dependency-free order-summary program.

## Learning path

1. [Why functions?](#1-what-is-a-function)
2. [Function syntax and calls](#2-anatomy-of-a-function)
3. [Parameters and arguments](#3-parameters-and-arguments)
4. [Return values and unit](#4-returning-values)
5. [Statements and expressions](#5-statements-and-expressions)
6. [Explicit and early returns](#6-explicit-return-and-early-return)
7. [Scope and call stack](#7-scope-and-function-calls)
8. [Working with compound types](#8-functions-with-tuples-and-arrays)
9. [Passing data and side effects](#9-passing-values-and-borrowed-data)
10. [Common mistakes and previews](#10-more-function-rules-and-previews)
11. [Test and design functions](#11-testing-and-design)
12. [Mini-project](#12-mini-project-order-summary)

**Prerequisites:** Days 01–03. Conditions, loops, ownership, modules, generics, closures and error handling are studied later. Their small previews here are optional.

## Get started

From the cloned course repository root:

```bash
cd 01-fundamentals/day-04-functions
cargo run
cargo test
```

To experiment yourself, create a separate practice package in your learning folder (outside the course repository):

```bash
cargo new functions_practice --edition 2024
cd functions_practice
```

Replace src/main.rs with one complete example at a time. Run cargo check for diagnostics and cargo run for output. Examples marked intentionally broken are not supposed to compile. Restore working code between experiments.

## 1. What is a function?

A function is a named piece of code that can be called to perform a task. It may accept inputs, perform work and produce a result.

Think of a calculator: give it two numbers, ask it to add, receive the result. You don't need to repeat how addition works every time you use it.

```text
inputs ──────> function ──────> output
 3, 4          add(a, b)          7
```

Functions help us:

- Reuse behavior rather than duplicate code.
- Give complex operations clear names.
- Break large programs into smaller understandable pieces.
- Test calculation logic separately from printing or input/output.
- Change an implementation while keeping its interface stable.

Start with a simple function that prints a message:

```rust
fn greet() {
    println!("Welcome to Rust!");
}

fn main() {
    greet();
    greet();
}
```

Expected output:

```text
Welcome to Rust!
Welcome to Rust!
```

Defining greet describes the behavior. Calling greet() executes that behavior. If you never call it, its body does not execute (although the compiler still checks it).

The normal binary program's main function serves as the program entry point. Other functions can be defined before or after main at module scope; their position in the source does not determine call order.

```rust
fn main() {
    welcome();
}

fn welcome() {
    println!("A function declared after main.");
}
```

## 2. Anatomy of a function

Here is a function with two inputs and one output:

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    let result = add(3, 4);
    println!("{result}");
}
```

Output: 7.

```text
fn    add    (a: i32, b: i32)    -> i32    {
│     │            │                │
│     │            │                └─ Return type
│     │            └─ Typed parameters
│     └─ Function name (snake_case)
└─ Keyword that defines a function

    a + b       ← Body's final expression (returned result)
}
```

| Part | Meaning |
|---|---|
| fn | Defines a function |
| add | Function name |
| (a: i32, b: i32) | Parameter names and expected types |
| -> i32 | Declared result type |
| { ... } | Function body |
| add(3, 4) | Function call |

Choose names that explain behavior, such as calculate_total, is_valid, print_summary or format_name. Rust convention uses snake_case for function names. Uppercase names are not generally a syntax error, but naming lints may warn.

## 3. Parameters and arguments

A **parameter** is a binding declared in the function definition. An **argument** is a value or expression supplied by the caller.

```rust
fn show_student(name: &str, age: u8) {
    println!("Student: {name}, age: {age}");
}

fn main() {
    let learner = "Alex";
    show_student(learner, 20);
    show_student("Mira", 19);
}
```

```text
Student: Alex, age: 20
Student: Mira, age: 19
```

The parameters are name and age. The arguments in the first call are learner and 20. Each call binds a new set of parameters. Function parameter types must be explicitly written for ordinary named functions; Rust can infer many local variable types but not these parameter types.

### Different parameter counts and types

```rust
fn banner() {
    println!("Study report");
}

fn square(x: i32) -> i32 {
    x * x
}

fn rectangle_area(width: u32, height: u32) -> u64 {
    u64::from(width) * u64::from(height)
}

fn main() {
    banner();
    println!("Square: {}", square(5));
    println!("Area: {}", rectangle_area(8, 3));
}
```

Output: Study report, Square: 25, Area: 24 (on separate lines). The rectangle example widens the operands before multiplication so every product of two u32 values fits in u64. The square example uses small values; arbitrary i32 multiplication can overflow (Day 03).

Arguments are positional. Order matters, especially when more than one argument has the same type.

```rust
fn subtract(left: i32, right: i32) -> i32 {
    left - right
}

fn main() {
    assert_eq!(subtract(10, 3), 7);
    assert_eq!(subtract(3, 10), -7);
}
```

### Experiment A — missing parameter type (intentionally broken)

```rust,compile_fail
fn double(number) -> i32 {
    number * 2
}

fn main() {
    println!("{}", double(5));
}
```

Fix it by writing number: i32.

### Experiment B — wrong number of arguments (intentionally broken)

```rust,compile_fail
fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    println!("{}", add(5));
}
```

The compiler typically reports E0061. Supply the second argument.

### Experiment C — wrong argument type (intentionally broken)

```rust,compile_fail
fn double(number: i32) -> i32 {
    number * 2
}

fn main() {
    let decimal: f64 = 5.5;
    println!("{}", double(decimal));
}
```

The argument does not match the expected type. If you intend to preserve the fraction, define a function taking and returning f64 rather than silently casting it to an integer.

### Mutable parameters

Parameters are local bindings and immutable by default, just like let bindings.

```rust
fn increase(mut number: i32) -> i32 {
    number += 1;
    number
}

fn main() {
    let original = 10;
    let result = increase(original);
    println!("Original: {original}");
    println!("Returned: {result}");
}
```

Output: Original: 10, Returned: 11. i32 is a Copy type; reassigning the parameter does not change the caller's binding.

## 4. Returning values

A return value is data sent back to the caller so the caller can use it in another computation.

```rust
fn calculate_minutes(hours: u32) -> u64 {
    u64::from(hours) * 60
}

fn main() {
    let minutes = calculate_minutes(2);
    println!("Minutes: {minutes}");
}
```

Output: Minutes: 120.

Rust requires the function's normal return values to match its declared return type (or an applicable coercion). You may assign a returned value, pass it to another function, print it or deliberately ignore it.

### Printing is not returning

```rust
fn print_double(number: i32) {
    println!("{}", number * 2);
}

fn double(number: i32) -> i32 {
    number * 2
}

fn main() {
    print_double(5);
    let result = double(5);
    println!("Reusable result: {}", result + 3);
}
```

Output: 10, then Reusable result: 13. Printing writes to standard output. It does not send the printed number back as a function result.

### Unit: no meaningful return value

When the return type is omitted, an ordinary function returns unit, written (). Unit is the zero-field tuple and has one value, also written ().

```rust
fn print_message() {
    println!("Hi");
}

fn main() {
    let value: () = print_message();
    println!("{value:?}");
}
```

Output: Hi, then (). The explicit syntax fn print_message() -> () is equivalent here.

### Experiment D — incompatible result type (intentionally broken)

```rust,compile_fail
fn answer() -> i32 {
    "forty-two"
}

fn main() {
    println!("{}", answer());
}
```

Fix it by returning the integer 42, or intentionally changing the function's result type to borrowed static text, such as &'static str. Lifetimes are studied in Stage 2; you do not need them yet.

## 5. Statements and expressions

This connects directly to your Day 01 semicolon discovery. Rust is an expression-oriented language.

- An expression evaluates to a value, such as 2 + 3, a function call, a literal or a block.
- A statement performs an action or introduces a binding/item. A let statement is not itself a value you can assign to another binding.
- A function body is a block that may end with a value-producing expression.

```rust
fn main() {
    let result = 2 + 3;
    println!("{result}");
}
```

2 + 3 evaluates to 5. let result = ...; introduces a binding. The printing macro invocation is used as a statement.

### Block expressions

```rust
fn main() {
    let total = {
        let base = 10;
        let extra = 5;
        base + extra
    };
    println!("{total}");
}
```

Output: 15. The final expression inside the block produces its value. The outer semicolon ends the entire let statement.

### The important semicolon experiment

```rust
fn add_one(x: i32) -> i32 {
    x + 1
}

fn main() {
    println!("{}", add_one(5));
}
```

Output: 6.

**Experiment E — deliberately add a semicolon to the final expression:**

```rust,compile_fail
fn add_one(x: i32) -> i32 {
    x + 1;
}

fn main() {
    println!("{}", add_one(5));
}
```

Now the function body has no value-producing tail expression, so it evaluates to (). That does not match i32. A typical diagnostic says that the function implicitly returns () and suggests removing a semicolon.

```text
tail without ;                tail followed by ;
{ x + 1 }                     { x + 1; }
      │                              │
  result i32                       unit ()
```

Experiment F: a block that does not have a tail expression has unit value:

```rust
fn main() {
    let value: () = {
        let number = 5;
        println!("{number}");
    };
    println!("{value:?}");
}
```

An expression followed by a semicolon is used as a statement, discarding its result. However, a final println! expression can omit its semicolon in main because that macro evaluates to unit. This is not a rule that all semicolons are optional: let statements and many intermediate expressions require them.

### A let statement is not a nested expression

```rust,compile_fail
fn main() {
    let result = (let number = 5);
    println!("{result}");
}
```

Create a block or separate binding instead.

```rust
fn main() {
    let number = 5;
    let result = number;
    assert_eq!(result, 5);
}
```

## 6. Explicit return and early return

You can explicitly use return to exit the current function with a value.

```rust
fn double(number: i32) -> i32 {
    return number * 2;
}

fn main() {
    assert_eq!(double(7), 14);
}
```

This is valid, including the semicolon after return. In this simple case Rust style generally prefers the final expression:

```rust
fn double(number: i32) -> i32 {
    number * 2
}

fn main() {
    assert_eq!(double(7), 14);
}
```

Explicit return is particularly useful when a function should exit early.

### Preview — early return with a condition

```rust
fn safe_divide(numerator: u32, denominator: u32) -> Option<u32> {
    if denominator == 0 {
        return None;
    }

    Some(numerator / denominator)
}

fn main() {
    println!("{:?}", safe_divide(10, 2));
    println!("{:?}", safe_divide(10, 0));
    assert_eq!(safe_divide(10, 2), Some(5));
    assert_eq!(safe_divide(10, 0), None);
}
```

Output: Some(5), None. The if block handles a special case before proceeding. Option represents a present or absent value; you met it during checked arithmetic on Day 03. Conditions and Option are taught in depth later. Note that the successful division is integer division.

Use early return to avoid unnecessary work or to handle invalid input; do not confuse returning a value with terminating the entire process.

## 7. Scope and function calls

Local bindings inside a function are normally accessible only within their lexical scope. A function does not automatically have access to the caller's local variables.

### Experiment G — caller's local binding (intentionally broken)

```rust,compile_fail
fn show_name() {
    println!("{name}");
}

fn main() {
    let name = "Alex";
    show_name();
}
```

Fix it by passing name as an argument:

```rust
fn show_name(name: &str) {
    println!("{name}");
}

fn main() {
    let name = "Alex";
    show_name(name);
}
```

Module-level constant items can be accessed from functions in their scope.

```rust
const MINUTES_PER_HOUR: u32 = 60;

fn duration_in_minutes(hours: u32) -> u64 {
    u64::from(hours) * u64::from(MINUTES_PER_HOUR)
}

fn main() {
    assert_eq!(duration_in_minutes(3), 180);
}
```

### How calls run

```rust
fn twice(x: i32) -> i32 {
    x * 2
}

fn prepare(x: i32) -> i32 {
    twice(x + 1)
}

fn main() {
    let result = prepare(4);
    println!("{result}");
}
```

Output: 10.

```text
main()
  │ calls prepare(4)
  v
prepare: x=4
  │ computes 5 and calls twice(5)
  v
twice: x=5
  │ returns 10
  v
prepare returns 10
  │
  v
main prints 10
```

Think of a stack of active calls: main is waiting for prepare, which is waiting for twice. While twice is active, its local context is separate from prepare's. Calls conceptually add a frame; returns remove it. Optimizing compilers can inline calls and keep values in registers, so this diagram is a mental model, not a guarantee of physical stack layout. Stack and heap will be explored on Day 08.

### Recursion (optional preview)

A recursive function calls itself on a smaller problem and needs a stopping condition (base case).

```rust
fn sum_to(n: u32) -> u64 {
    if n == 0 {
        return 0;
    }
    u64::from(n) + sum_to(n - 1)
}

fn main() {
    assert_eq!(sum_to(0), 0);
    assert_eq!(sum_to(4), 10);
    println!("{}", sum_to(4));
}
```

sum_to(4) = 4 + 3 + 2 + 1 + 0. The example is intentionally limited to small inputs. Deep recursion can exhaust the call stack; Rust does not guarantee tail-call optimization. Loops are often a better choice for a simple sum.

## 8. Functions with tuples and arrays

### Returning multiple related values with a tuple

Rust functions return one value; that value can be a compound type such as a tuple.

```rust
fn dimensions() -> (u32, u32) {
    (5, 3)
}

fn main() {
    let (width, height) = dimensions();
    println!("{width} x {height}");
}
```

Output: 5 x 3.

```rust
fn divide_and_remainder(number: u32, divisor: u32) -> (u32, u32) {
    (number / divisor, number % divisor)
}

fn main() {
    let (quotient, remainder) = divide_and_remainder(17, 5);
    println!("Quotient: {quotient}, Remainder: {remainder}");
}
```

Output: Quotient: 3, Remainder: 2. This small example assumes divisor is nonzero; use a checked approach for untrusted inputs.

### Array parameters

```rust
fn total_marks(marks: [u8; 3]) -> u32 {
    u32::from(marks[0]) + u32::from(marks[1]) + u32::from(marks[2])
}

fn main() {
    let marks = [80, 90, 70];
    let total = total_marks(marks);
    println!("{total}");
}
```

Output: 240. Array length and element type are part of the parameter's type. We widen each mark to avoid u8 overflow. Loops and slices will later help make this work with more flexible lengths.

**Experiment H — mismatched array length (intentionally broken):**

```rust,compile_fail
fn first(values: [u8; 3]) -> u8 {
    values[0]
}

fn main() {
    println!("{}", first([10, 20]));
}
```

A two-element array is not a three-element array. Either supply three values or design a function that accepts a different type (slices come later).

## 9. Passing values and borrowed data

This is a preview, not a full ownership lesson.

### Copy types

```rust
fn make_larger(mut number: i32) -> i32 {
    number += 10;
    number
}

fn main() {
    let number = 5;
    let larger = make_larger(number);
    assert_eq!(number, 5);
    assert_eq!(larger, 15);
}
```

Passing an i32 copies the value. The caller still has its original value.

### Owned String

Passing an owned String by value transfers ownership to the function. Unless the ownership is returned, the original binding cannot be used again.

```rust,compile_fail
fn print_owned(name: String) {
    println!("{name}");
}

fn main() {
    let name = String::from("Alex");
    print_owned(name);
    println!("{name}");
}
```

This demonstrates a use-after-move diagnostic. Don't clone everything just to silence compiler errors; consider whether the function really needs ownership.

### Borrowed string slice

When a function only reads text, taking &str is often useful.

```rust
fn print_name(name: &str) {
    println!("{name}");
}

fn main() {
    let name = String::from("Alex");
    print_name(&name);
    print_name("Mira");
    println!("Still available: {name}");
}
```

The function receives a borrowed view of the text. Ownership remains with the caller. String references can coerce to &str; borrowing, lifetimes and mutable references will be taught carefully in Days 08–15.

### Side effects versus results

A function such as add can compute a result without changing external state. A function that prints, reads files or modifies external state has side effects. Both are useful, but separating calculation from output makes programs easier to test.

```rust
fn build_message(name: &str) -> String {
    format!("Welcome, {name}!")
}

fn main() {
    let message = build_message("Alex");
    assert_eq!(message, "Welcome, Alex!");
    println!("{message}");
}
```

format! produces an owned String rather than writing to the terminal.

## 10. More function rules and previews

### Composing functions

The result of one function can be used as an argument to another.

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn double(number: i32) -> i32 {
    number * 2
}

fn main() {
    println!("{}", double(add(2, 3)));
}
```

The inner add returns 5; double then returns 10. For complex expressions, use descriptive intermediate bindings to improve readability.

### No ordinary function overloading by parameter type

You cannot define two ordinary functions with the same name in the same module just by changing parameter types.

```rust,compile_fail
fn show(value: i32) {
    println!("{value}");
}

fn show(value: f64) {
    println!("{value}");
}

fn main() {
    show(5);
}
```

Give them distinct names today. Generics and traits will later offer reusable type-parameterized behavior. Ordinary Rust functions also do not have built-in default or named call arguments. Provide all declared arguments (or design separate helpers/configuration types).

### Functions, methods and macros

| Form | Example | What happens |
|---|---|---|
| Free function | double(5) | Calls a named function |
| Associated function | String::from("Rust") | Calls a function associated with a type |
| Method | text.len() | Calls a function with a receiver (self) |
| Macro | println!("Hello") | Expands a macro at compilation |

```rust
fn double(value: u32) -> u64 {
    u64::from(value) * 2
}

fn main() {
    let text = String::from("Rust");
    println!("{} {}", double(4), text.len());
}
```

Methods and associated functions will be explored when learning structs and impl blocks. The exclamation mark belongs to macro syntax, not ordinary function calls.

### Function pointers (optional)

A function can be supplied to another function through a function pointer. This is a preview of more flexible behavior.

```rust
fn double(x: i32) -> i32 {
    x * 2
}

fn triple(x: i32) -> i32 {
    x * 3
}

fn apply(operation: fn(i32) -> i32, x: i32) -> i32 {
    operation(x)
}

fn main() {
    assert_eq!(apply(double, 4), 8);
    assert_eq!(apply(triple, 4), 12);
}
```

fn(i32) -> i32 is a function-pointer type: it describes compatible inputs and output. A function name refers to a function item that can coerce to this pointer type. Closures, generic callable arguments and traits are later topics.

### const fn (optional)

A const fn can be called from a constant expression when its inputs and operations meet const evaluation rules. It can also be called at runtime.

```rust
const fn minutes_to_seconds(minutes: u32) -> u64 {
    minutes as u64 * 60
}

const STUDY_SECONDS: u64 = minutes_to_seconds(25);

fn main() {
    assert_eq!(STUDY_SECONDS, 1500);
    let runtime_minutes = std::hint::black_box(2u32);
    assert_eq!(minutes_to_seconds(runtime_minutes), 120);
}
```

The widening integer cast is lossless here. const fn does not mean every invocation always runs at compile time, and ordinary non-const functions cannot generally be called in a const initializer.

```rust,compile_fail
fn double(value: u32) -> u64 {
    u64::from(value) * 2
}

const VALUE: u64 = double(3);

fn main() {
    println!("{VALUE}");
}
```

Visibility (pub), associated functions with self, generic functions, async functions, closures and unsafe functions are important but belong to later stages. Focus on ordinary safe functions now.

## 11. Testing and design

Small functions are easy to check using assertions:

```rust
fn area(width: u32, height: u32) -> u64 {
    u64::from(width) * u64::from(height)
}

fn main() {
    assert_eq!(area(4, 3), 12);
    assert_eq!(area(0, 20), 0);
    assert_eq!(area(u32::MAX, 1), u64::from(u32::MAX));
}
```

assert_eq! checks expected equality and panics if the values differ. In a Cargo package, use a test function annotated with #[test] so cargo test runs it automatically. The source project includes examples of unit tests and an output integration test. You can read them after trying the exercises; testing will be covered in depth later.

### Design habits

- Give each function a clear responsibility (e.g., calculate a line total or format an amount).
- Choose input and output types deliberately to prevent invalid operations.
- Return data instead of printing it when callers may need to reuse the result.
- Use descriptive parameter names, keep functions small and avoid hidden dependencies.
- Consider normal, boundary and invalid inputs. Explain constraints instead of pretending a small learning example handles everything.
- Prefer simple direct code. Do not add complex abstraction just to have more functions.

## 12. Mini-project: Order summary

Use functions to compute an order from three fixed items, calculate shipping, and print an INR quote. This is arithmetic practice with integer minor units (paise), not a production checkout system.

Try the [exercises](./EXERCISES.md) before looking at [solutions](./SOLUTIONS.md) or the [project source](./src/main.rs). Use the [quick reference](./CHEATSHEET.md) to revise.

Project functions:

| Function | Responsibility |
|---|---|
| line_total | Multiply unit price (paise) and quantity, widening first |
| subtotal | Calculate the sum of three item totals |
| quote | Compute subtotal and subtotal plus shipping; return a tuple |
| format_amount | Render integer paise as INR with two decimal digits |
| main | Supply sample values and print the report |

Expected output:

```text
Order Summary
Subtotal: INR 175.00
Shipping: INR 25.00
Total: INR 200.00
```

The example is intentionally limited to three items and fixed input types. There is no tax, discount, payment processing, user input, storage or currency conversion. We will add proper validation and more flexible collections/functions in later lessons.

## Completion checklist

- [ ] I can explain a function definition versus a call.
- [ ] I know the difference between parameters and arguments.
- [ ] I can write typed parameters and return types.
- [ ] I understand unit, printing and returning a value.
- [ ] I can explain why a trailing semicolon changes a block value.
- [ ] I tried a nested block and explicit/early return.
- [ ] I understand local scope and a conceptual call stack.
- [ ] I can accept arrays, return tuples and compose functions.
- [ ] I have seen the difference between copied and borrowed values.
- [ ] I attempted the experiments, mini-project, tests and assessment independently.

## Further reading

- [The Rust Book — Functions](https://doc.rust-lang.org/book/ch03-03-how-functions-work.html)
- [Rust Reference — Functions](https://doc.rust-lang.org/reference/items/functions.html)
- [Rust Reference — Statements](https://doc.rust-lang.org/reference/statements.html)
- [Rust Reference — Block expressions](https://doc.rust-lang.org/reference/expressions/block-expr.html)
- [The Rust Book — Writing tests](https://doc.rust-lang.org/book/ch11-01-writing-tests.html)

**Next:** [Day 05 — Conditions and control flow](../day-05-control-flow/README.md). [Course index](../README.md).
