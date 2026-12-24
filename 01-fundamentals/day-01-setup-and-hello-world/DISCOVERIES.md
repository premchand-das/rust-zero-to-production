# Day 01 — Learning through mistakes

[Lesson](./README.md) | [Day 02](../day-02-variables-and-mutability/README.md)

These experiments grew out of a learner's actual first-day curiosity. Predict what will happen, replace main.rs in your separate practice project, run cargo check, read the diagnostic, then fix the example. Blocks explicitly marked as intentionally broken are not supposed to compile.

## 1. Two main functions

A normal Rust executable has one main entry point. Defining the same function name twice in one module fails (typically E0428).

```rust,compile_fail
fn main() {
    println!("First");
}

fn main() {
    println!("Second");
}
```

You can define other functions with different names. A Cargo package can also have multiple binary targets, each with its own main function.

## 2. Semicolons

A missing semicolon between consecutive println! statements is an error.

```rust,compile_fail
fn main() {
    println!("First")
    println!("Second");
}
```

However, this particular program is valid:

```rust
fn main() {
    println!("Last expression")
}
```

A block's final expression can omit the semicolon. Here println! evaluates to the unit value (). We will study expressions and returns on Day 04. Do not generalize this into a rule that all semicolons are optional.

## 3. Macro invocation

```rust,compile_fail
fn main() {
    println("Hello");
}
```

The compiler looks for a callable value rather than expanding the macro. Use println!("Hello");. Diagnostics vary by compiler version; focus on the distinction between a function and a macro.

## 4. Mixing types

```rust,compile_fail
fn main() {
    println!("{}", 10 + "20");
}
```

Rust does not automatically convert an integer to text for addition. To display both next to each other, format them explicitly:

```rust
fn main() {
    println!("{}{}", 10, "20");
}
```

Output: 1020. This is text formatting, not numeric addition.

## 5. Joining strings

```rust,compile_fail
fn main() {
    println!("{}", "Hello " + "Rust");
}
```

String literals such as "Hello " have type &str. The standard addition implementation for String requires an owned String on the left and a string slice on the right.

```rust
fn main() {
    println!("{}", "Hello ".to_owned() + "Rust");
    println!("{}", "Hello ".to_string() + "Rust");
    println!("{}", String::from("Hello ") + "Rust");
    println!("{} {}", "Hello", "Rust");
}
```

All four print Hello Rust. In the first three expressions the resulting value is a String. In the fourth, println! directly formats the two values. Use format!("{} {}", "Hello", "Rust") if you need to create an owned String rather than print it.

We will study owned strings, borrowing and the reason the left operand is consumed by + in later lessons. There is no need to memorize all those rules today.

## Reflect

- Which errors were about syntax?
- Which were about types?
- How does the compiler help identify the location of a mistake?
- What surprised you about a final expression?

See [Day 02](../day-02-variables-and-mutability/README.md) to learn variables and static typing.
