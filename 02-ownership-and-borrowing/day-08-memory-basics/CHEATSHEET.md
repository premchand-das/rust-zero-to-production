# Day 08 quick reference

[Lesson](README.md) · [Practice](EXERCISES.md)

| Question | What to inspect |
|---|---|
| Where is this name usable? | Its scope, shadowing and any moves |
| Which calls are active? | Trace the stack from caller to callee |
| Where are array elements? | Inline in the array, wherever the array lives |
| Who owns the growable buffer? | Follow the String across assignments and returns |
| How much text is in use? | `text.len()` in UTF-8 bytes |
| How much fits before growth? | `text.capacity()` in bytes |
| How large is the String value? | `std::mem::size_of_val(&text)` |
| How many Unicode scalar values? | `text.chars().count()` |
| How do I reuse a buffer? | `text.clear()` keeps capacity |
| How do I read text temporarily? | `text.as_str()` borrows it |
| How do I keep independent text? | `text.clone()` copies owned contents |

```rust
fn main() {
    let mut line = String::from("Rust🦀");
    let saved = line.clone();
    let capacity = line.capacity();
    line.clear();
    assert_eq!(line.capacity(), capacity);
    assert_eq!(saved.len(), 8);
    assert_eq!(saved.chars().count(), 5);
}
```

| Diagnostic | First question |
|---|---|
| E0425 | Is the name visible here? |
| E0308 | Did a semicolon change the block result to unit? |
| E0382 | Was the value moved? |
| E0597 | Does the owner live through the last use of this borrow? |
| E0515 | Would this function return a reference to a local value? |
| E0502 | Is a shared borrow still in use when mutation is attempted? |
