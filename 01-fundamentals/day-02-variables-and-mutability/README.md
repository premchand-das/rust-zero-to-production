# Day 02 — Variables, Mutability, Constants and Shadowing

[Course home](../../README.md) | [Day 01](../day-01-setup-and-hello-world/README.md) | [Course index](../README.md)

**Level:** Beginner · **Suggested time:** 60–90 minutes

## What you will learn

- Store and reuse a value with a named binding.
- Understand type inference and explicit type annotations.
- Explain why bindings are immutable by default.
- Reassign a mutable binding without changing its type.
- Define constants and distinguish them from immutable variables.
- Shadow a binding and understand block scope.

**Prerequisite:** Finish the Hello World lesson and be able to use Cargo. You don't need to know ownership or functions beyond main yet.

## 1. Run the example and set up practice

From the cloned course repository root:

```bash
cd 01-fundamentals/day-02-variables-and-mutability
cargo run
cargo test
```

For your experiments, create a separate Cargo project outside the course repository:

```bash
cargo new variables --edition 2024
cd variables
```

Replace src/main.rs with one example at a time. Save the file and run cargo run. For intentionally broken examples, use cargo check first. Keep the original course source unchanged so its test can still pass.

## 2. Variables: give a value a name

A variable binding is a name associated with a value. Instead of repeating the same value in many places, give it a meaningful name and reuse it.

```rust
fn main() {
    let age = 22;
    println!("Age: {age}");
}
```

Output:

```text
Age: 22
```

```text
let     age     =     22    ;
 |       |             |
keyword  name          value
```

- let introduces a binding.
- age is the name.
- 22 is an integer literal: a number written directly in source code.
- = binds the value when combined with let.
- ; ends the let statement.
- {age} inside the format string inserts the value. The same line can be written as println!("Age: {}", age);.

Prefer descriptive snake_case names: user_count, lesson_number, total_score.

## 3. Type inference

Rust is statically typed: the compiler knows the type of each binding during compilation. When enough information is available, the compiler determines it automatically.

```rust
fn main() {
    let learner = "Alex";
    let lessons = 2;
    let hours = 1.5;
    let is_learning = true;

    println!("{learner}: {lessons} lessons, {hours} hours");
    println!("Learning: {is_learning}");
}
```

Output:

```text
Alex: 2 lessons, 1.5 hours
Learning: true
```

| Binding | Type in this example | Meaning |
|---|---|---|
| learner | &str | Borrowed text slice |
| lessons | i32 | Signed integer |
| hours | f64 | Floating-point number |
| is_learning | bool | true or false |

Integer and floating-point literals default to i32 and f64, respectively, when no other type constraint decides their type. You can supply a type explicitly:

```rust
fn main() {
    let lessons: u32 = 2;
    let hours: f64 = 1.5;
    println!("{lessons} lessons in {hours} hours");
}
```

u32 represents unsigned 32-bit integers. We will explore numeric types, their ranges and conversions on Day 03.

## 4. Immutability: the default

If a binding has been initialized with let, it cannot normally be reassigned unless it was declared mutable.

**Experiment A — intentionally fails:**

```rust,compile_fail
fn main() {
    let x = 10;
    println!("Before: {x}");
    x = 50;
    println!("After: {x}");
}
```

Run cargo check. You will typically see E0384, which explains that an immutable binding cannot be assigned a second time. Read the line number and the compiler's suggestion.

Why use immutability? When a value should not change, the compiler can prevent an accidental reassignment. This makes assumptions easier to follow.

## 5. Mutability: allow changes explicitly

**Experiment B — works:**

```rust
fn main() {
    let mut x = 10;
    println!("Before: {x}");
    x = 50;
    println!("After: {x}");
}
```

```text
Before: 10
After: 50
```

mut means the binding can be reassigned. Use it when a value actually needs to change.

**Experiment C — intentionally fails:**

```rust,compile_fail
fn main() {
    let mut x = 10;
    println!("Before: {x}");
    x = "Hello";
    println!("After: {x}");
}
```

Expect a type mismatch (typically E0308). mut does not turn Rust into a dynamically typed language. The binding has a fixed type; the assigned expression must match that expected type.

## 6. Shadowing: a new binding with the same name

**Experiment D — works:**

```rust
fn main() {
    let x = 10;
    println!("First: {x}");
    let x = "Hello";
    println!("Second: {x}");
}
```

```text
First: 10
Second: Hello
```

Repeating let creates a new binding. It does not modify the previous binding's type.

```text
Mutability: same binding          Shadowing: new binding
let mut x = 10;                  let x = 10;
        |                                |
x = 50;                          let x = "Hello";
same type                        new type is allowed
```

Shadowing is useful for transforming data in stages:

```rust
fn main() {
    let username = "   Alex   ";
    let username = username.trim();
    let username = username.to_uppercase();
    println!("{username}");
}
```

Output: ALEX. The first two bindings are string slices; to_uppercase creates an owned String. The details of String and ownership will come later.

You can shadow a mutable binding with an immutable one, or vice versa. Try the following and predict the output:

```rust
fn main() {
    let points = 10;
    let mut points = points + 5;
    points += 5;
    println!("{points}");
}
```

The final value is 20. += adds to the current value and stores the result.

## 7. Scope: where a name is accessible

A block is a group of code inside curly braces. A new binding inside a block is visible within that scope.

```rust
fn main() {
    let level = 1;
    {
        let level = 2;
        println!("Inside: {level}");
    }
    println!("Outside: {level}");
}
```

Predict first, then run:

```text
Inside: 2
Outside: 1
```

The inner binding shadows the outer one temporarily. When the inner block ends, the outer binding can be used again. Scope and lifetime are related but not identical; ownership lessons will explore the distinction.

## 8. Constants: named compile-time values

```rust
const MAX_LESSONS: u32 = 90;

fn main() {
    println!("Course target: {MAX_LESSONS} lessons");
}
```

A constant must have an explicit type, cannot use mut and must have a compile-time evaluable initializer. Constants may be declared at module level or in a block. Use uppercase names with underscores by convention.

A constant can contain a calculation:

```rust
const MINUTES_PER_HOUR: u32 = 60;
const STUDY_MINUTES: u32 = 2 * MINUTES_PER_HOUR;

fn main() {
    println!("{STUDY_MINUTES}");
}
```

Output: 120.

**Intentionally broken: missing a type**

```rust,compile_fail
fn main() {
    const MAX_LESSONS = 90;
    println!("{MAX_LESSONS}");
}
```

**Intentionally broken: declaring a mutable constant**

```rust,compile_fail
fn main() {
    const mut MAX_LESSONS: u32 = 90;
    println!("{MAX_LESSONS}");
}
```

A local immutable binding is not the same as a constant: its value can be obtained at runtime, and it can use type inference.

## 9. Comparison and common mistakes

| Feature | let | let mut | const | Shadowing using let |
|---|---|---|---|---|
| Reassign initialized binding | No | Yes | No | Creates a new binding |
| Type annotation required | Usually no | Usually no | Yes | Usually no |
| Change type via reassignment | No | No | No | New binding may have a different type |
| Requires compile-time expression | No | No | Yes | No |

| Mistake | Fix |
|---|---|
| Reassign immutable binding | Use mut only when reassignment is intended. |
| Assign text to an integer binding | Use the expected type or explicitly convert when appropriate. |
| Confuse let x with x = | let introduces a binding; assignment updates an existing one. |
| Use lowercase constant names | Use UPPER_SNAKE_CASE for named constants. |
| Use an inner variable outside its block | Declare it in the appropriate enclosing scope. |
| Add mut to every binding | Prefer immutability unless change is needed. |

For JavaScript learners: Rust's let is approximately like JS const in terms of reassignment, and let mut resembles JS let. Unlike JS bindings, Rust variable bindings have statically determined types. Rust const is not the same as JavaScript const.

## 10. Practice and mini-project

Follow [EXERCISES.md](./EXERCISES.md). Try all examples before reading [SOLUTIONS.md](./SOLUTIONS.md). The included source program is a study-progress tracker combining an immutable name, a mutable count, a constant target and shadowing. Run it with cargo run.

## Completion checklist

- [ ] I can explain type inference and give an explicit type.
- [ ] I ran and fixed the immutable reassignment and type mismatch examples.
- [ ] I can explain the difference between mutability and shadowing.
- [ ] I predicted the scope example correctly or understood the correction.
- [ ] I can explain how constants differ from immutable variable bindings.
- [ ] I attempted the practice tasks and mini-project myself.
- [ ] I answered the knowledge check without copying the solutions.

## Further reading

- [The Rust Book — Variables and Mutability](https://doc.rust-lang.org/book/ch03-01-variables-and-mutability.html)
- [The Rust Book — Data Types](https://doc.rust-lang.org/book/ch03-02-data-types.html)
- [Rust Reference — Constant items](https://doc.rust-lang.org/reference/items/constant-items.html)

**Next:** [Day 03 — Scalar and compound data types](../day-03-data-types/README.md). [Course index](../README.md).
