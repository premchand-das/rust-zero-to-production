# Day 08 practice

[Lesson](README.md) · [Quick reference](CHEATSHEET.md) · [Answers](SOLUTIONS.md)

Write a prediction before running each snippet. For each error, explain which binding or borrow has become unusable and repair the smallest relevant part.

## A. Trace the calls

Draw the active calls just before `add` returns. Predict the two values printed by main.

```rust
fn add(n: u32) -> u64 {
    u64::from(n) + 1
}
fn twice(n: u32) -> u64 {
    add(n) * 2
}
fn main() {
    let n = 7;
    println!("{} {n}", twice(n));
}
```

## B. Shadowing

Predict the order of the two printed values. Does the original binding change?

```rust
fn main() {
    let label = String::from("Order");
    {
        let label = label.len();
        println!("{label}");
    }
    println!("{label}");
}
```

## C. A block with a semicolon

Why is the expected String missing? Fix just one character.

```rust,compile_fail,E0308
fn main() {
    let output: String = {
        let draft = String::from("Order");
        draft;
    };
    println!("{output}");
}
```

## D. Borrowed text

Repair this twice. First move the owner outside the inner block. Then keep its creation inside and transfer ownership out.

```rust,compile_fail,E0597
fn main() {
    let message;
    {
        let line = String::from("summary");
        message = line.as_str();
    }
    println!("{message}");
}
```

## E. Growth and clearing

Predict the lengths at every checkpoint. Which capacity comparisons are guaranteed? Which exact numbers could vary?

```rust
fn main() {
    let mut line = String::with_capacity(8);
    println!("{} {}", line.len(), line.capacity());
    line.push_str("Rust🦀");
    println!("{} {}", line.len(), line.capacity());
    line.clear();
    println!("{} {}", line.len(), line.capacity());
    line.push_str("quote 5000 false");
    println!("{} {}", line.len(), line.capacity());
}
```

## F. Move or borrow?

Explain why this fails even though the name `first` is visible. Repair it without cloning and without changing the output.

```rust,compile_fail,E0382
fn main() {
    let first = String::from("exit");
    let second = first;
    println!("{first} {second}");
}
```

## G. The saved command

Why does this attempt to reuse the input buffer fail? How would you preserve the old text while changing the buffer?

```rust,compile_fail,E0502
fn main() {
    let mut buffer = String::from("quote");
    let saved = buffer.as_str();
    buffer.clear();
    println!("{saved}");
}
```

## H. Build the memory lab

Implement [the lab](README.md#9-order-desk-memory-lab) independently. Use `String::clone` once for the saved copy. Try an empty input, a command over 32 bytes and a command with a Unicode character. Explain why `size_of_val(&buffer)` stays constant.

## Review without notes

1. What can a stack frame contain? Why might the compiler remove a frame?
2. Does every brace create a stack frame?
3. Can a fixed-size array live in a heap allocation?
4. Which part of a String can grow?
5. What does the capacity guarantee?
6. Why can a returned String outlive its creating function?
7. What does `&str` tell you about who owns the bytes?
8. How do a moved value and an out-of-scope name differ?
9. When does an ordinarily scoped local String release its buffer?
10. Why would a test for capacity exactly equal to 32 be brittle?

[Check your answers](SOLUTIONS.md)
