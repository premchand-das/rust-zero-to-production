# Day 03 — Suggested solutions

[Exercises](./EXERCISES.md) | [Lesson](./README.md)

These are example solutions. Read them after attempting the tasks, not before.

## 1. Ranges

| Type | Minimum | Maximum | Bytes |
|---|---:|---:|---:|
| i8 | -128 | 127 | 1 |
| u8 | 0 | 255 | 1 |
| i16 | -32,768 | 32,767 | 2 |
| u16 | 0 | 65,535 | 2 |

```rust
fn main() {
    println!("{} to {}, {} byte(s)", i8::MIN, i8::MAX, std::mem::size_of::<i8>());
    println!("{} to {}, {} byte(s)", u8::MIN, u8::MAX, std::mem::size_of::<u8>());
    println!("{} to {}, {} byte(s)", i16::MIN, i16::MAX, std::mem::size_of::<i16>());
    println!("{} to {}, {} byte(s)", u16::MIN, u16::MAX, std::mem::size_of::<u16>());
}
```

## 2. Binary

| Bits | u8 | i8 |
|---|---:|---:|
| 00101010 | 42 | 42 |
| 10000000 | 128 | -128 |
| 11111110 | 254 | -2 |
| 11111111 | 255 | -1 |

```rust
fn main() {
    assert_eq!(0b0010_1010u8 as i8, 42);
    assert_eq!(0b1000_0000u8 as i8, -128);
    assert_eq!(0b1111_1110u8 as i8, -2);
    assert_eq!(0b1111_1111u8 as i8, -1);
}
```

## 3. Integer type errors

```rust
fn main() {
    let users: u16 = 300;
    let temperature: i8 = -15;
    let signed: i32 = 5;
    let unsigned: u32 = 10;
    let sum = i64::from(signed) + i64::from(unsigned);
    println!("{users}, {temperature}, {sum}");
}
```

u16 holds 300, i8 holds -15, and both i32 and u32 fit within i64. Their sum also fits in i64.

## 4. Overflow

```rust
fn main() {
    let x = 250u8;
    assert_eq!(x.checked_add(10), None);
    assert_eq!(x.wrapping_add(10), 4);
    assert_eq!(x.saturating_add(10), 255);
    assert_eq!(x.overflowing_add(10), (4, true));
    assert_eq!(0u8.checked_sub(1), None);
    assert_eq!(0u8.wrapping_sub(1), 255);
    assert_eq!(0u8.saturating_sub(1), 0);
    assert_eq!(0u8.overflowing_sub(1), (255, true));
}
```

Out-of-range literals are rejected at compilation. In ordinary runtime arithmetic, development and release profiles have different default overflow behavior. Explicit methods remove that ambiguity.

## 5. Conversions

```rust
fn main() {
    assert_eq!(300u16 as u8, 44);
    assert!(u8::try_from(300u16).is_err());
    assert_eq!(u8::try_from(42u16), Ok(42));
    assert_eq!(i64::from(10i32) + 20i64, 30);
    assert!("256".parse::<u8>().is_err());
    assert_eq!("256".parse::<u16>(), Ok(256));
}
```

## 6. Numeric precision

The displayed values are 3, 3.5, 0.30000000000000004, false, and 0.33. The average of 81, 90 and 74 is about 81.67.

```rust
fn main() {
    let marks = [81u8, 90, 74];
    let total = u32::from(marks[0]) + u32::from(marks[1]) + u32::from(marks[2]);
    let average = f64::from(total) / 3.0;
    println!("{average:.2}");
}
```

## 7. Booleans

```rust
fn main() {
    let has_account = true;
    let email_verified = true;
    let suspended = false;
    let can_access = has_account && email_verified && !suspended;
    println!("{can_access}");
}
```

With an account, access is granted only when the email is verified and the account is not suspended.

## 8. Unicode

```rust
fn main() {
    let a = 'A';
    let b = 'અ';
    let c = '🦀';
    println!("char size: {}", std::mem::size_of::<char>());
    println!("UTF-8 lengths: {}, {}, {}", a.len_utf8(), b.len_utf8(), c.len_utf8());

    let text = "Aઅ🦀";
    println!("bytes: {}", text.len());
    println!("scalar values: {}", text.chars().count());
}
```

A char is always four bytes in memory. The UTF-8 byte lengths are 1, 3 and 4; the text length is 8 bytes and has 3 Unicode scalar values.

## 9. Tuples

```rust
fn main() {
    let student = ("Alex", 19u8, 84.0f64, true);
    println!("{}, {}, {}, {}", student.0, student.1, student.2, student.3);
    let (name, age, average, passed) = student;
    println!("{name}, {age}, {average}, {passed}");

    let mut point = (1, 2);
    point.0 = 3;
    assert_eq!(point, (3, 2));
}
```

## 10. Arrays

```rust
fn main() {
    let mut marks = [80u8, 90, 70, 85, 95];
    println!("{}, {}, {}", marks[0], marks[4], marks.len());
    marks[1] = 92;
    assert_eq!(marks[1], 92);

    let same = [7u8; 3];
    println!("{same:?}");
    assert_eq!(same.get(1), Some(&7));
    assert_eq!(same.get(3), None);
}
```

Array length is part of the type, so [u8; 3] is different from [u8; 4].

## 11. Mini-project

See the exact runnable solution in [src/main.rs](./src/main.rs). The grade is computed using an if/else expression as a short preview of Day 05, not hard-coded. The arithmetic converts each mark to u32 before addition and divides using f64.

## 12. Knowledge check

1. 256 distinct bit patterns.
2. The nonnegative side includes zero; two's complement uses the most significant bit with negative weight.
3. Both are 32-bit integers. u32 represents only nonnegative numbers; i32 also represents negatives.
4. Rust requires compatible operand types rather than silently promoting them here.
5. Compilation rejects the out-of-range literal.
6. Default debug arithmetic checks overflow and panics at runtime; default release arithmetic generally wraps. Certain errors are detected at compile time, and profile settings can change the checks.
7. Checked returns None on overflow, wrapping wraps to the other end of the range, saturating stops at the bound, and overflowing returns a wrapped value with an overflow indicator.
8. 300 in binary is 00000001 00101100; the high eight bits are discarded and 00101100 is 44.
9. When a conversion may fail and the program should detect rather than silently truncate an out-of-range value.
10. Integer division truncates the fractional part toward zero; floating-point division produces an approximate fractional result.
11. Finite binary floating-point representations approximate many decimal fractions.
12. One byte, with valid values true and false.
13. char uses a fixed-size representation of one Unicode scalar value; UTF-8 encodes scalar values in one to four bytes.
14. &str borrows UTF-8 text, whereas String owns a growable UTF-8 buffer.
15. Tuples group fixed-position values of possibly different types; arrays hold same-type elements and include their length in their type.
16. Five elements, each a u8.
17. Indexing returns the element or panics for a runtime out-of-bounds index; get returns an Option instead.
18. (7,) is a one-field tuple; (7) is just a parenthesized integer.

Return to the [completion checklist](./README.md#completion-checklist).
