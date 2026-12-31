# Day 08 — Stack, heap, scope and memory basics

[Stage 2](../README.md) · [Day 07](../../01-fundamentals/day-07-revision-cli/README.md) · [Practice](EXERCISES.md) · [Quick reference](CHEATSHEET.md)

The Order Desk CLI reads a line into a `String`. Each line can be a different length. How can Rust return that string from a function after the function has finished? By the end of this lesson you will be able to draw the answer.

## 1. Try this first

Before running the program, predict whether the last line prints, fails to compile or panics.

```rust
fn main() {
    let label = {
        let mut draft = String::from("Order");
        draft.push_str(" #7");
        draft
    };
    println!("{label}");
}
```

It prints `Order #7`. The name `draft` ends at the closing brace. The block hands the owned value to `label` through its final expression. That value remains usable. A name and the data it describes can have different histories.

**Study method** — Draw a line after each statement. Write which names you can use, what each value contains and who will clean up any allocated buffer. Then run the code. On Windows, create a separate scratch package once.

```powershell
Set-Location "$HOME\rust-learning"
cargo new day_08_memory --edition 2024
Set-Location day_08_memory
```

Paste one complete example at a time into `src/main.rs`. Use `cargo check` to read compiler diagnostics or `cargo run` to see output. The examples marked “intentional error” belong in the scratch project only.

## 2. Scope tells you where a name is visible

```rust
fn main() {
    let price = 100;
    {
        let shipping = 5;
        let price = price + shipping;
        assert_eq!(price, 105);
    }
    assert_eq!(price, 100);
}
```

The initializer of the inner `price` reads the outer binding. The new binding shadows it until the inner block ends. The outer binding is still there. You used this technique when parsing input in Day 07.

**Intentional error A** — Try printing the inner binding outside its block.

```rust,compile_fail,E0425
fn main() {
    {
        let shipping = 5;
    }
    println!("{shipping}");
}
```

The compiler cannot find `shipping` at that point. You can return the value from the block, just as you did with `draft`. Adding `mut` changes whether reassignment is allowed. It does nothing to extend scope.

## 3. Follow a function call on the stack

A useful model of a thread's call stack is a sequence of active function calls. A call typically adds a frame containing bookkeeping and space for some local values. The most recent active call returns first. Its caller resumes where it left off.

```rust
fn add_shipping(price: u32) -> u64 {
    let shipping = 5u64;
    u64::from(price) + shipping
}

fn main() {
    let price = 100u32;
    let total = add_shipping(price);
    assert_eq!(total, 105);
    assert_eq!(price, 100);
}
```

| Moment | Active calls, oldest first | What is available |
|---|---|---|
| Before the call | main | price = 100 |
| During the call | main → add_shipping | The callee has its own price and shipping |
| After the return | main | price = 100, total = 105 |

A nested brace block introduces a scope within the current function. It does not imply another function call. The compiler can inline calls, use registers or eliminate unnecessary storage. Treat this diagram as a way of reasoning about execution. Exact addresses and frame sizes vary.

**Why this matters** — Deep recursion can exhaust the available stack. A loop can repeat many times without keeping an extra active function call for each iteration.

## 4. Inline storage and heap buffers

A value stored inline occupies space inside its containing value. An array `[u8; 4]` stores four bytes inline. A local array can live in a stack frame. The same array can also live inside a heap allocation, for example in a `Box`. Knowing the type's size alone cannot tell you the physical location.

```rust
fn main() {
    let bytes = [82u8, 117, 115, 116];
    assert_eq!(std::mem::size_of_val(&bytes), 4);
    let boxed = Box::new(bytes);
    assert_eq!(*boxed, bytes);
}
```

`Box` is an optional preview. It owns the array in a separate allocation. The original array remains usable because its elements are Copy. You will study smart pointers later.

A heap allocation can hold data whose required size becomes known at runtime. The program can keep the allocation alive across multiple calls by passing ownership along. Consider a `String` after building the label.

```text
Local String value (conceptual)          Owned UTF-8 buffer
+----------------------------+           +----------------------+
| pointer -------------------+---------> | O r d e r   # 7      |
| length   = 8 bytes         |           +----------------------+
| capacity >= 8 bytes        |
+----------------------------+
```

The diagram lists the roles of the fields. It makes no promise about their physical order. The local value has a fixed size for a given target. Its buffer can grow. An empty `String::new()` initially needs no buffer allocation.

## 5. Measure four different things

```rust
use std::mem::size_of_val;

fn main() {
    let mut text = String::with_capacity(16);
    let before = size_of_val(&text);
    text.push_str("Rust");
    assert_eq!(text.len(), 4);
    assert!(text.capacity() >= 16);
    text.push('🦀');
    assert_eq!(text.len(), 8);
    assert_eq!(text.chars().count(), 5);
    assert_eq!(size_of_val(&text), before);
    assert_eq!(size_of_val(text.as_str()), 8);
    println!("String value = {before} bytes");
    println!("Buffer capacity = {} bytes", text.capacity());
}
```

| Measurement | What it counts |
|---|---|
| `size_of_val(&text)` | Size of the String value itself, excluding its separately allocated buffer |
| `text.len()` | UTF-8 bytes in use |
| `text.capacity()` | Bytes the buffer can hold before it needs to grow |
| `text.chars().count()` | Unicode scalar values, which can differ from visible characters |

The crab occupies four UTF-8 bytes. `Rust` has four ASCII letters, each occupying one byte. The text therefore occupies eight bytes. `text.as_str()` borrows the text, so measuring its referenced contents gives eight. On a typical 64-bit target the String value occupies 24 bytes. Avoid using 24 as a portable test expectation.

### Clearing a reusable input buffer

```rust
fn main() {
    let mut line = String::with_capacity(32);
    line.push_str("quote 5000 false");
    let capacity = line.capacity();
    line.clear();
    assert_eq!(line.len(), 0);
    assert_eq!(line.capacity(), capacity);
    line.push_str("exit");
    assert_eq!(line, "exit");
}
```

`clear()` resets the length while retaining capacity. This is useful if you reuse one String with `read_line`, which appends input. Clearing a String provides no guarantee of securely erasing bytes. Adding more text than capacity allows may cause a new allocation. Do not depend on a particular growth factor or pointer address.

## 6. Literal, owned text and borrowed view

```rust
fn main() {
    let literal: &'static str = "Order";
    let mut owned = String::from(literal);
    owned.push_str(" #7");
    let view: &str = owned.as_str();
    assert_eq!(view, "Order #7");
    assert_eq!(literal, "Order");
}
```

The literal refers to text available for the program's lifetime. `String::from` makes an owned copy of those bytes. The view points into the owned text and does not allocate a second copy. A `&str` can refer to a literal or to part of a String. The underlying text must remain valid while you use it.

**Intentional error B** — What would the reference point to after the block?

```rust,compile_fail,E0597
fn main() {
    let view;
    {
        let temporary = String::from("Order");
        view = temporary.as_str();
    }
    println!("{view}");
}
```

The owner would be dropped before the final print. Rust rejects that borrow. Move the print inside the block, keep the owner in an outer scope, or return owned text as in section 1.

## 7. Cleanup and returning an owner

```rust
fn make_label(id: u32) -> String {
    let label = format!("Order #{id}");
    label
}

fn main() {
    let receipt = make_label(7);
    assert_eq!(receipt, "Order #7");
}
```

The returned String moves to the caller. Its buffer stays usable after the call ends. During ordinary execution, a local String still owned at the end of its drop scope is dropped, releasing its buffer. The allocator may retain memory for reuse. Returning the String does not require copying its text into another buffer.

**Intentional error C** — A reference cannot keep a local String alive.

```rust,compile_fail,E0515
fn make_label() -> &'static str {
    let local = String::from("Order");
    local.as_str()
}

fn main() {
    println!("{}", make_label());
}
```

Adding `'static` promises a view valid for the program's lifetime. It cannot extend the life of a local allocation. Returning an owned String solves this problem.

### Observe cleanup directly (optional)

```rust
struct Marker(&'static str);

impl Drop for Marker {
    fn drop(&mut self) {
        println!("Leaving {}", self.0);
    }
}

fn main() {
    let _first = Marker("first");
    {
        let _inner = Marker("inner");
        println!("Inside");
    }
    let _last = Marker("last");
    println!("Done");
}
```

```text
Inside
Leaving inner
Done
Leaving last
Leaving first
```

The small `Marker` type prints when Rust runs its destructor. Locals in this example drop in reverse declaration order within each scope. The inner marker leaves before the outer markers. A name starting with an underscore still binds a value. The wildcard `let _ = ...` does not bind it. Structs and traits will get their own lessons.

## 8. Preview of Day 09

```rust
fn main() {
    let a = 7u32;
    let b = a;
    assert_eq!(a + b, 14);
}
```

**Intentional error D** — Change the value to a String.

```rust,compile_fail,E0382
fn main() {
    let a = String::from("Rust");
    let b = a;
    println!("{a} {b}");
}
```

Both names are textually in scope, but the first binding no longer owns a usable value. Assignment copies a `u32` because it implements `Copy`. Assignment moves a `String`. If you just need to read the text twice, a shared borrow works.

```rust
fn main() {
    let a = String::from("Rust");
    let b = &a;
    println!("{a} {b}");
}
```

Use the type's ownership rules to predict this behavior. Physical storage location alone does not explain Copy or move.

## 9. Order Desk memory lab

Return to the Day 07 commands. Build a small reporter that uses one reusable String for three successive inputs. Record the command, byte count, scalar count and capacity. Keep an independent copy of the first command, then prove that the copy survives clearing the reusable buffer.

1. Start with `String::with_capacity(32)`.
2. Process `quote 5000 false`, `summary` and `exit` in a loop.
3. Before appending each command, clear the previous contents. Print a row after each append.
4. Save the first command as an owned String. Clear the working buffer again and print the saved command.
5. Add an experiment with `Rust🦀`. Check the length and scalar count separately.

From the repository root, run the reference with these commands.

```powershell
Set-Location 02-ownership-and-borrowing/day-08-memory-basics
cargo run --locked
cargo test --locked
```

Expected lengths are 16, 7 and 4 bytes. Each command here is ASCII. Your exact capacity can differ from the requested minimum. The saved command must still read `quote 5000 false`. The reporter uses fixed input so that repeated runs are easy to compare.

[Try the exercises](EXERCISES.md) · [Worked answers](SOLUTIONS.md) · [Reference source](src/main.rs)

## 10. Checkpoint

- [ ] Draw the stack during a call and after it returns.
- [ ] Explain why a block can return owned text after a local name disappears.
- [ ] Distinguish the String value size, length, capacity and scalar count.
- [ ] Explain what clear changes and what it preserves.
- [ ] Diagnose an out-of-scope name, a moved value and a dangling borrow.
- [ ] Complete the memory lab and check its output.

## Further reading

- [The Rust Book on ownership and storage](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html)
- [String representation and capacity](https://doc.rust-lang.org/std/string/struct.String.html#representation)
- [Drop scopes in the Rust Reference](https://doc.rust-lang.org/reference/destructors.html#drop-scopes)

**Next** — Day 09 covers ownership rules. [Stage 2 index](../README.md)
