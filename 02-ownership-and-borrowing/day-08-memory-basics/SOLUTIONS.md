# Day 08 worked answers

[Exercises](EXERCISES.md) · [Lesson](README.md)

## A. Call stack

The conceptual order is main → twice → add. The result 8 returns to twice, which returns 16 to main. The output is `16 7`. The u32 argument is copied. The compiler can inline either call.

## B. Shadowing

The output is `5` and then `Order`. The call to len reads the outer String. A new inner binding holds the byte count. Leaving that scope exposes the original label again.

## C. Tail expression

Remove the semicolon after draft. With the semicolon, the statement discards the String and the block evaluates to unit.

```rust
fn main() {
    let output: String = {
        let draft = String::from("Order");
        draft
    };
    assert_eq!(output, "Order");
}
```

## D. Two ways to preserve the data

Keep the owner alive through the final read.

```rust
fn main() {
    let line = String::from("summary");
    let message;
    {
        message = line.as_str();
    }
    assert_eq!(message, "summary");
}
```

Alternatively, return the owned value from the block. This needs no copy of the buffer.

```rust
fn main() {
    let message = {
        let line = String::from("summary");
        line
    };
    assert_eq!(message, "summary");
}
```

## E. Length and capacity

The lengths are 0, 8, 0 and 16 bytes. Initially capacity is at least 8. The first append fits and clear retains that storage. The final capacity is at least 16. Growth is necessary only if the existing capacity is insufficient.

```rust
fn main() {
    let mut line = String::with_capacity(8);
    let start = line.capacity();
    assert!(start >= 8);
    line.push_str("Rust🦀");
    assert_eq!((line.len(), line.capacity()), (8, start));
    line.clear();
    assert_eq!((line.len(), line.capacity()), (0, start));
    line.push_str("quote 5000 false");
    assert_eq!(line.len(), 16);
    assert!(line.capacity() >= 16);
}
```

## F. Move or borrow

The assignment transfers ownership of the String. Reading both names only requires a shared reference.

```rust
fn main() {
    let first = String::from("exit");
    let second = &first;
    println!("{first} {second}");
}
```

## G. Save independent text

The borrowed view would be used after an incompatible mutable operation. To retain the old content independently, copy it while it is available.

```rust
fn main() {
    let mut buffer = String::from("quote");
    let saved = buffer.clone();
    buffer.clear();
    assert_eq!(saved, "quote");
    assert!(buffer.is_empty());
}
```

If you only need to print the old text, print it before clearing and avoid the extra allocation.

## H. Lab walkthrough

[Source and unit tests](src/main.rs) · [Output test](tests/report.rs)

The loop passes a mutable reference to replace_line, which clears and then appends. A clone of the first command owns independent bytes. Later writes affect only the working buffer. The measurements function takes a borrowed view and returns counts. Tests check minimum capacity and stable handle size, so they work across targets.

## Review answers

1. A typical frame holds call bookkeeping and storage for some locals. Inlining can remove a separate call.
2. Braces introduce scopes in these examples. A nested block needs no separate call.
3. Yes, for example inside a Box.
4. Its owned buffer can grow. The String value has a fixed size for the target.
5. The buffer can hold that many bytes without growing.
6. Returning the String transfers ownership to the caller.
7. A string slice borrows valid UTF-8 bytes. A literal or a String can supply those bytes.
8. An out-of-scope name cannot be resolved. A moved binding can still be visible but cannot supply its old value.
9. On normal scope exit, a still-owned local String is dropped. A move transfers cleanup responsibility. Explicit drop can end ownership earlier.
10. A request for capacity 32 guarantees at least 32. The allocator may provide more.
