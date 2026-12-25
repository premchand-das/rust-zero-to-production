# Day 03 — Quick reference

[Lesson](./README.md) | [Exercises](./EXERCISES.md)

## Scalar and compound types

| Type | Examples | Storage/meaning |
|---|---|---|
| i8, i16, i32, i64, i128 | -10i32 | Signed integer, width in bits |
| u8, u16, u32, u64, u128 | 255u8 | Unsigned integer, width in bits |
| isize, usize | 3usize | Pointer-width integer; usize used for index/len |
| f32, f64 | 3.14f64 | 4 or 8 bytes, approximate binary fractions |
| bool | true, false | 1 byte |
| char | 'A', '🦀' | 4 bytes, one Unicode scalar value |
| Tuple | ("Alex", 19u8) | Fixed positions, possibly mixed types |
| Array | [1u8, 2, 3] | Fixed length, one element type |
| &str | "Rust" | Borrowed UTF-8 text |
| String | String::from("Rust") | Owned growable UTF-8 text |

Unsigned range: 0 to 2^n - 1. Signed range: -(2^(n-1)) to 2^(n-1) - 1.

## Operations to remember

| Operation | Example | Result |
|---|---|---|
| Checked add | 255u8.checked_add(1) | None |
| Wrapping add | 255u8.wrapping_add(1) | 0 |
| Saturating add | 255u8.saturating_add(1) | 255 |
| Overflowing add | 255u8.overflowing_add(1) | (0, true) |
| Cast | 300u16 as u8 | 44 (truncates) |
| Infallible conversion | i64::from(10i32) | 10i64 |
| Checked conversion | u8::try_from(300u16) | Err |
| Parse | "42".parse::<u32>() | Ok(42) |
| Integer division | 10 / 3 | 3 |
| Float division | 10.0 / 3.0 | Approx. 3.333 |
| Debug formatting | println!("{:?}", [1, 2]); | [1, 2] |
| Float formatting | format!("{:.2}", 1.234) | "1.23" |

## Compound types

```rust
fn main() {
    let record = ("Alex", 84.0f64, true);
    let (name, average, passed) = record;
    println!("{name}, {average}, {passed}");

    let mut marks: [u8; 3] = [0; 3];
    marks[0] = 80;
    println!("{marks:?}");
    assert_eq!(marks.len(), 3);
    assert_eq!(marks.get(0), Some(&80));
    assert_eq!(marks.get(3), None);
}
```

Remember: types are not dynamically changed by mut; a cast can lose data; decimal formatting does not make floating-point arithmetic exact; arrays do not resize; char and UTF-8 string lengths are different concepts.
