# Day 03 — Rust Data Types

[Course home](../../README.md) | [Day 02](../day-02-variables-and-mutability/README.md) | [Course index](../README.md)

**Level:** Beginner · **Suggested time:** 2–3 hours, split into shorter sessions if needed.

## What you will learn

- Understand bits, bytes, integer ranges, and signed versus unsigned representation.
- Choose numeric types, handle overflow explicitly, and convert values safely.
- Understand floating-point precision and numeric operations.
- Use booleans, Unicode characters, tuples, and fixed-length arrays.
- Distinguish borrowed text from owned text and know why arrays and strings differ.
- Build a student result calculator using these concepts.

## Learning path

1. [Type system and memory](#1-type-system-and-memory)
2. [Integers](#2-integers)
3. [Integer experiments](#3-integer-experiments)
4. [Overflow](#4-integer-overflow)
5. [Type conversions](#5-type-conversions)
6. [Floating-point numbers](#6-floating-point-numbers)
7. [Booleans](#7-booleans)
8. [Characters and text](#8-characters-and-text)
9. [Tuples](#9-tuples)
10. [Arrays](#10-arrays)
11. [Choose a type](#11-choosing-the-right-type)
12. [Practice and mini-project](#12-practice-and-mini-project)

**Prerequisites:** [Day 01](../day-01-setup-and-hello-world/README.md) and [Day 02](../day-02-variables-and-mutability/README.md). No ownership, loops, generics or advanced error handling required yet.

## Get started

From the course repository root:

```bash
cd 01-fundamentals/day-03-data-types
cargo run
cargo test
```

For your own experiments, create a separate project outside this repository:

```bash
cargo new data_types --edition 2024
cd data_types
```

Replace src/main.rs with one complete example at a time. Save and use cargo run. For examples labelled **intentionally broken**, try cargo check first; some failures are runtime errors and require cargo run. Always restore working code before continuing. Keep the course's source unchanged.

## 1. Type system and memory

A data type describes what a value represents and which operations are allowed. Rust is statically typed: the compiler determines each binding's type before execution. Inference often means you do not have to write the type.

```rust
fn main() {
    let count = 20;               // i32 by default
    let ratio = 0.5;              // f64 by default
    let ready = true;             // bool
    let grade = 'A';              // char
    let count_explicit: u32 = 20;
    println!("{count}, {ratio}, {ready}, {grade}, {count_explicit}");
}
```

Numeric literals can be inferred as a different type when their context requires it. Mutability changes whether a binding may be reassigned, not its type.

```text
Basic data types
├── Scalar (one value)
│   ├── Integer
│   ├── Floating-point
│   ├── Boolean
│   └── Character
└── Compound (group of values)
    ├── Tuple: fixed number of values, possibly different types
    └── Array: fixed number of elements, one element type
```

Rust has more types than this chart: references, strings, collections, structs, enums and others will appear later.

### Bits, bytes and binary

A bit has two possible states, 0 or 1. Eight bits make one byte. With n bits, there are 2^n possible bit patterns.

```text
Bit weight: 128  64  32  16   8   4   2   1
Bit values:   0   0   1   0   1   0   1   0
Total:             32 +      8 +     2 = 42

All bits 0: 00000000 = 0
All bits 1: 11111111 = 255  (as an unsigned integer)
```

The same bits can mean different things when interpreted as different types. Bit width limits the number of representations; it does not by itself tell us how to interpret them.

### Inspect memory occupied by a type

```rust
fn main() {
    println!("u8: {} byte(s)", std::mem::size_of::<u8>());
    println!("u16: {} byte(s)", std::mem::size_of::<u16>());
    println!("u32: {} byte(s)", std::mem::size_of::<u32>());
    println!("u64: {} byte(s)", std::mem::size_of::<u64>());
    println!("u128: {} byte(s)", std::mem::size_of::<u128>());
    println!("usize: {} byte(s)", std::mem::size_of::<usize>());
}
```

The first five results are 1, 2, 4, 8 and 16 bytes. usize depends on the target pointer width, typically 4 or 8. The syntax ::<Type> supplies a type to this library function; generics come later. A type's size is not the same as an entire program's memory use.

## 2. Integers

Integers represent whole numbers. The prefix i means signed (negative, zero or positive); u means unsigned (zero or positive). The suffix is the size in bits.

| Bits | Bytes | Signed type | Signed range | Unsigned type | Unsigned range |
|---:|---:|---|---|---|---|
| 8 | 1 | i8 | -128 to 127 | u8 | 0 to 255 |
| 16 | 2 | i16 | -32,768 to 32,767 | u16 | 0 to 65,535 |
| 32 | 4 | i32 | -2,147,483,648 to 2,147,483,647 | u32 | 0 to 4,294,967,295 |
| 64 | 8 | i64 | -(2^63) to 2^63 - 1 | u64 | 0 to 2^64 - 1 |
| 128 | 16 | i128 | -(2^127) to 2^127 - 1 | u128 | 0 to 2^128 - 1 |
| Target pointer width | Target dependent | isize | Signed pointer-width range | usize | Unsigned pointer-width range |

For n bits, unsigned values range from 0 to 2^n - 1; signed values range from -(2^(n-1)) to 2^(n-1) - 1. Rust uses two's complement for signed fixed-width integers.

### Two's complement

Interpret the most significant bit of i8 as having weight -128 instead of +128; the other seven weights remain positive.

```text
u8 weights:  128   64  32  16   8   4   2   1
i8 weights: -128   64  32  16   8   4   2   1
```

| Binary pattern | u8 value | i8 value |
|---|---:|---:|
| 00000000 | 0 | 0 |
| 01111111 | 127 | 127 |
| 10000000 | 128 | -128 |
| 11111111 | 255 | -1 |
| 11111110 | 254 | -2 |

For example, all ones as i8 means -128 + 127 = -1. That explains the asymmetric signed range: zero takes one nonnegative representation.

```rust
fn main() {
    let unsigned = 0b1111_1111u8;
    let signed = unsigned as i8; // same bits, interpreted as signed
    println!("{unsigned}: {unsigned:08b}");
    println!("{signed}: {:08b}", signed as u8);
    assert_eq!(signed, -1);
}
```

Output:

```text
255: 11111111
-1: 11111111
```

### Numeric literals and limits

```rust
fn main() {
    let decimal = 42u8;
    let binary = 0b0010_1010u8;
    let octal = 0o52u8;
    let hexadecimal = 0x2Au8;
    let large = 1_000_000u32; // underscores improve readability
    let byte = b'A';          // ASCII byte, type u8

    assert_eq!(decimal, binary);
    assert_eq!(decimal, octal);
    assert_eq!(decimal, hexadecimal);
    println!("{decimal}, {large}, {byte}");
    println!("u8: {} to {}", u8::MIN, u8::MAX);
    println!("i8: {} to {}", i8::MIN, i8::MAX);
}
```

The byte literal b'A' has numeric value 65; 'A' is a char, not a u8. Type suffixes such as 42u8 select a type. MIN and MAX are associated constants, available for integer types.

## 3. Integer experiments

Predict, run and then explain each outcome. These reproduce discoveries from our learning journey.

### A — largest unsigned 8-bit value (works)

```rust
fn main() {
    let x: u8 = 255;
    println!("{x}");
}
```

Output: 255.

### B — out-of-range literal (intentionally broken)

```rust,compile_fail
fn main() {
    let x: u8 = 256;
    println!("{x}");
}
```

A u8 literal cannot represent 256. This is a compile-time error, rather than a normal runtime overflow.

### C — negative unsigned integer (intentionally broken)

```rust,compile_fail
fn main() {
    let x: u8 = -10;
    println!("{x}");
}
```

Unsigned types cannot represent negative numbers. Choose an appropriate signed type.

### D — smallest signed 8-bit value (works)

```rust
fn main() {
    let x: i8 = -128;
    println!("{x}");
}
```

Output: -128.

### E — mismatched integer types (intentionally broken)

```rust,compile_fail
fn main() {
    let a: i32 = 10;
    let b: i64 = 20;
    println!("{}", a + b);
}
```

Rust does not automatically promote i32 to i64 for addition. Even i32 + u32 fails despite identical bit widths. They are distinct types. See the conversion section for fixes.

### F — crossing the integer limit

```rust,no_run
fn main() {
    let mut x = std::hint::black_box(255u8);
    x += 1;
    println!("{x}");
}
```

black_box helps keep this as a runtime demonstration instead of a statically detectable calculation. You do not need it for everyday arithmetic. Try cargo run and cargo run --release.

## 4. Integer overflow

Overflow occurs when an arithmetic result is outside its type's representable range. Underflow is often used for crossing the lower bound. For a u8, 255 + 1 and 0 - 1 both exceed its range.

- A default development build checks runtime integer overflow and panics (an error stops normal execution).
- A default release build normally wraps ordinary integer arithmetic on overflow; overflow checking can be explicitly enabled in Cargo profiles.
- Statically known out-of-range literals and constant arithmetic may be rejected during compilation.
- Some operations, such as integer division by zero, still panic regardless of build profile. Do not assume all errors wrap.

Instead of relying on the build profile, choose the behavior you intend:

```rust
fn main() {
    let x: u8 = 255;
    println!("{:?}", x.checked_add(1));
    println!("{}", x.wrapping_add(1));
    println!("{}", x.saturating_add(1));
    println!("{:?}", x.overflowing_add(1));
}
```

Expected output:

```text
None
0
255
(0, true)
```

| Method | 255 + 1 | Meaning |
|---|---|---|
| checked_add | None | Detects overflow; no representable result |
| wrapping_add | 0 | Wraps modulo the type's range |
| saturating_add | 255 | Clamps at the representable bound |
| overflowing_add | (0, true) | Returns a wrapped result and whether overflow happened |

```rust
fn main() {
    assert_eq!(0u8.checked_sub(1), None);
    assert_eq!(0u8.wrapping_sub(1), 255);
    assert_eq!(0u8.saturating_sub(1), 0);
    assert_eq!(255u8.overflowing_add(1), (0, true));
    assert_eq!(10u8.checked_add(20), Some(30));
}
```

Some and None belong to Option, a type for present and absent values. More on Option and Result in Days 21–22. {:?} is debug formatting, useful for inspecting values that do not implement ordinary display.

For counters or important calculations, decide how an overflow should be handled instead of silently hiding it. Saturating or wrapping is only correct when it matches your application's requirements.

## 5. Type conversions

### Explicit casts with as

```rust
fn main() {
    let a: i32 = 10;
    let b: i64 = 20;
    let total = a + b as i32;
    println!("{total}");
}
```

Output: 30. This works for 20, but a narrower target may not be able to hold arbitrary i64 values.

```rust
fn main() {
    let original: u16 = 300;
    let narrowed = original as u8;
    println!("Before: {original}");
    println!("After: {narrowed}");
}
```

Output: Before: 300, After: 44 (on separate lines).

```text
300 as u16: 00000001 00101100
Keep lower 8 bits:   00101100 = 44
```

Narrowing integer casts discard the high bits. Sign changes can also reinterpret bits, for example -1i8 as u8 gives 255. as is not a range check.

### Widen using From when supported

```rust
fn main() {
    let a: i32 = 10;
    let b: i64 = 20;
    let total = i64::from(a) + b;
    assert_eq!(total, 30);
    println!("{total}");
}
```

All i32 values fit in i64, so this conversion is lossless. Not every combination of types implements From.

### TryFrom for fallible conversions

```rust
fn main() {
    println!("{:?}", u8::try_from(200u16));
    println!("{:?}", u8::try_from(300u16));
    assert!(u8::try_from(200u16).is_ok());
    assert!(u8::try_from(300u16).is_err());
}
```

The first is Ok(200); the second is Err with a conversion error. Exact debug formatting may vary. TryFrom checks the range instead of silently truncating. We will learn how to handle Result later.

### Convert between numeric and text types

```rust
fn main() {
    let number = 42u32;
    let text = number.to_string();
    let parsed = "42".parse::<u32>();
    let invalid = "hello".parse::<u32>();

    println!("{text}");
    println!("{parsed:?}");
    println!("{invalid:?}");
    assert_eq!(parsed, Ok(42u32));
    assert!(invalid.is_err());
}
```

A cast is not text parsing. to_string creates text, and parse attempts to interpret text as the requested type.

## 6. Floating-point numbers

Floating-point types approximate real numbers with a binary representation: a sign, significand and exponent. They can represent fractions and very large or small values, but not every decimal value exactly.

| Type | Bits | Bytes | Approximate significant decimal digits |
|---|---:|---:|---:|
| f32 | 32 | 4 | 6–7 |
| f64 | 64 | 8 | 15–16 |

f64 is the default when inference has no other constraint. These are significant digits, not a promise of fixed decimal places.

```rust
fn main() {
    let temperature: f32 = 36.5;
    let fraction: f64 = 0.125;
    println!("{temperature}, {fraction}");
}
```

### G — floating-point precision

```rust
fn main() {
    let a: f64 = 0.1;
    let b: f64 = 0.2;
    println!("{}", a + b);
    println!("{}", a + b == 0.3);
    assert_ne!(a + b, 0.3);
}
```

Expected:

```text
0.30000000000000004
false
```

0.1 and 0.2 cannot be represented exactly in finite binary fractions, so their sum is rounded. This is not specific to Rust.

For this example, an approximate comparison works:

```rust
fn main() {
    let result = 0.1f64 + 0.2;
    let tolerance = 1e-12;
    let close = (result - 0.3).abs() < tolerance;
    println!("{close}");
    println!("{result:.2}"); // prints 0.30, does not change the value
    assert!(close);
}
```

Choose tolerances to match the scale and accuracy needs of a calculation; a fixed tolerance is not suitable for every comparison. For money, a carefully designed integer minor-unit or decimal representation is often better than binary floats. Financial and production rounding rules need separate design.

### H — arithmetic operators and division

```rust
fn main() {
    println!("{}", 10 + 3);       // 13
    println!("{}", 10 - 3);       // 7
    println!("{}", 10 * 3);       // 30
    println!("{}", 10 / 3);       // 3
    println!("{}", 10 % 3);       // 1
    println!("{}", -10 / 3);      // -3: towards zero
    println!("{}", 10.0 / 3.0);   // approximately 3.3333333333333335
}
```

Integer division discards the fractional part toward zero. % gives the remainder. Floating-point division preserves a rounded fractional result.

### I — mixed types (intentionally broken)

```rust,compile_fail
fn main() {
    let a: i32 = 10;
    let b: f64 = 2.5;
    println!("{}", a + b);
}
```

Fix it by converting the integer to f64 instead of discarding the fractional part:

```rust
fn main() {
    let a: i32 = 10;
    let b: f64 = 2.5;
    let result = f64::from(a) + b;
    println!("{result}");
    assert_eq!(result, 12.5);
}
```

### Integer/float conversions and special values

```rust
fn main() {
    let fraction = 3.9f64;
    println!("{}", fraction as i32); // 3, truncation towards zero
    println!("{}", (-3.9f64) as i32); // -3
    println!("{}", 300.0f64 as u8); // 255 (saturates to maximum)
    println!("{}", f64::NAN as i32); // 0

    println!("{}", f64::INFINITY.is_infinite());
    println!("{}", f64::NAN.is_nan());
}
```

Float-to-integer casts truncate toward zero and saturate at the integer bounds (NaN maps to zero). Integer-to-float conversion can lose precision for sufficiently large integers. Floating-point infinity and NaN (not-a-number) are special values; validate finite values when needed.

## 7. Booleans

A bool is true or false. It occupies one byte in Rust, not one bit, and only those two values are valid bools.

```rust
fn main() {
    let logged_in: bool = true;
    let score = 75;
    let passed = score >= 40;
    println!("{logged_in}");
    println!("{passed}");
    assert_eq!(std::mem::size_of::<bool>(), 1);
}
```

Comparisons yield a bool:

| Operator | Meaning |
|---|---|
| == | equal |
| != | not equal |
| `<` | less than |
| `<=` | less than or equal |
| `>` | greater than |
| `>=` | greater than or equal |
| && | logical AND (both true) |
| \|\| | logical OR (at least one true) |
| ! | logical NOT |

```rust
fn main() {
    let has_account = true;
    let email_verified = false;
    let can_access = has_account && email_verified;
    let needs_verification = has_account && !email_verified;

    println!("Access: {can_access}");
    println!("Needs verification: {needs_verification}");
}
```

Output: Access: false; Needs verification: true.

&& and || short-circuit: the right operand is skipped when the left operand already determines the result. We will apply this in conditions on Day 05.

**Intentionally broken:** Rust does not implicitly treat numbers as true or false.

```rust,compile_fail
fn main() {
    let number: bool = 1;
    println!("{number}");
}
```

Use an explicit comparison such as value != 0 for a numerical condition.

## 8. Characters and text

A char is one Unicode scalar value, represented by single quotes. It always occupies four bytes. It is not necessarily one user-perceived character: some visible symbols are made of several Unicode scalar values.

```rust
fn main() {
    let letter: char = 'A';
    let gujarati: char = 'અ';
    let emoji: char = '🦀';
    println!("{letter} {gujarati} {emoji}");
    assert_eq!(std::mem::size_of::<char>(), 4);
    println!("UTF-8 bytes: {}, {}, {}", letter.len_utf8(), gujarati.len_utf8(), emoji.len_utf8());
}
```

Output:

```text
A અ 🦀
UTF-8 bytes: 1, 3, 4
```

### char is not the same as &str or String

```rust
fn main() {
    let grade: char = 'A';
    let greeting: &str = "Hello";
    let owned: String = String::from("Hello");
    println!("{grade}, {greeting}, {owned}");
}
```

| Type | Literal or constructor | Meaning |
|---|---|---|
| char | 'A' | One Unicode scalar value |
| &str | "Hello" | Borrowed UTF-8 text |
| String | String::from("Hello") | Owned, growable UTF-8 text |

A single quote is for char; double quotes are for string literals. A char's four-byte representation differs from text's UTF-8 encoding.

```rust
fn main() {
    let text = "Aઅ🦀";
    println!("UTF-8 bytes: {}", text.len());
    println!("Unicode scalar values: {}", text.chars().count());
    assert_eq!(text.len(), 8);
    assert_eq!(text.chars().count(), 3);
}
```

This counts Unicode scalar values, not grapheme clusters (user-perceived characters). Detailed string handling is covered in Stage 3.

**Intentionally broken examples:**

```rust,compile_fail
fn main() {
    let invalid: char = 'AB';
    println!("{invalid}");
}
```

```rust,compile_fail
fn main() {
    let invalid: char = "A";
    println!("{invalid}");
}
```

```rust,compile_fail
fn main() {
    let word = "Rust";
    println!("{}", word[0]);
}
```

Rust strings cannot be indexed by a single integer because UTF-8 text is not an array of fixed-width characters. We will learn strings and slices later.

## 9. Tuples

A tuple combines a fixed number of values that can have different types. Each position has its own type.

```rust
fn main() {
    let student: (&str, u8, f64, bool) = ("Alex", 19, 87.5, true);
    println!("Name: {}", student.0);
    println!("Age: {}", student.1);
    println!("Average: {}", student.2);
    println!("Passed: {}", student.3);
}
```

```text
Tuple: ("Alex", 19, 87.5, true)
Index:     0     1    2     3
Type:    &str    u8  f64   bool
```

Indices start at zero; tuple access uses a dot and the position. A tuple has a fixed arity (number of fields) and type for each position.

### Destructuring a tuple

```rust
fn main() {
    let point = (12i32, -5i32);
    let (x, y) = point;
    println!("x={x}, y={y}");
}
```

Destructuring gives each field a separate name. Reassignment or field mutation requires a mutable binding.

```rust
fn main() {
    let mut point = (10i32, 20i32);
    point.0 = 15;
    println!("{point:?}");
    assert_eq!(point, (15, 20));
}
```

### Zero and one-element tuples

```rust
fn main() {
    let unit: () = ();
    let one: (u8,) = (7,);
    let number: u8 = 7u8;
    println!("{unit:?}, {one:?}, {number}");
    assert_eq!(std::mem::size_of::<()>(), 0);
}
```

The trailing comma makes a one-element tuple; (7) without a comma is just a parenthesized integer. () is the unit type with a single value, often used for functions that return no meaningful information. Tuples can need padding for alignment; their memory size is not always the sum of individual field sizes. Rust's ordinary tuple layout should not be assumed fixed for external memory formats.

## 10. Arrays

An array groups a fixed number of elements of one type. Its type includes both the element type and length, written [T; N].

```rust
fn main() {
    let marks: [u8; 5] = [80, 90, 70, 85, 95];

    println!("First: {}", marks[0]);
    println!("Last: {}", marks[4]);
    println!("Length: {}", marks.len());
    println!("All: {marks:?}");
    assert_eq!(std::mem::size_of::<[u8; 5]>(), 5);
}
```

```text
Array: [ 80 | 90 | 70 | 85 | 95 ]
Index:    0    1    2    3    4
Type:      u8 for every element
Length:       5 (part of type)
```

Array elements occupy contiguous storage. An array's size is its element size times its length. For example, [u32; 5] requires 20 bytes. This does not imply that all arrays are always allocated on the stack: where an array lives depends on how it is stored.

### Create repeated values and mutate elements

```rust
fn main() {
    let mut scores: [u8; 3] = [0; 3];
    println!("{scores:?}");
    scores[0] = 50;
    scores[1] = 60;
    println!("{scores:?}");
}
```

Output: [0, 0, 0], then [50, 60, 0] on a separate line. mut allows editing an element but not changing the array's type or length.

**Intentionally broken:** different element types and incompatible lengths.

```rust,compile_fail
fn main() {
    let values = [10, "Rust"];
    println!("{values:?}");
}
```

```rust,compile_fail
fn main() {
    let mut values = [1, 2, 3];
    println!("{values:?}");
    values = [1, 2, 3, 4];
    println!("{values:?}");
}
```

### Bounds checking

A valid index is from 0 to length - 1. Rust prevents unsafe out-of-bounds access.

```rust,compile_fail
fn main() {
    let values = [10, 20, 30];
    println!("{}", values[3]);
}
```

A statically detectable invalid index can be rejected at compilation. If the index is only known at runtime, invalid direct indexing panics, even in release builds.

```rust,no_run
fn main() {
    let values = [10, 20, 30];
    let index = std::hint::black_box(3usize);
    println!("{}", values[index]); // runtime panic
}
```

get returns an Option instead, so you can handle a missing element.

```rust
fn main() {
    let values = [10, 20, 30];
    println!("{:?}", values.get(1));
    println!("{:?}", values.get(3));
    assert_eq!(values.get(1), Some(&20));
    assert_eq!(values.get(3), None);
}
```

Output: Some(20) and None. An index uses usize. The & in Some(&20) is a reference; ownership and borrowing are covered in later lessons.

### Tuple vs array vs Vec (preview)

| Feature | Tuple | Array | Vec (later) |
|---|---|---|---|
| Element types | Can differ | Same | Same |
| Length | Fixed | Fixed | Can grow/shrink |
| Access | value.0 | value[0] | value[0] or get |
| Type example | (u8, bool) | [u8; 3] | Vec<u8> |
| Use case | A small group of different values | Known-size collection | Variable-size collection |

Use a struct later for data whose fields need meaningful names. Use arrays for a known number of uniform elements; use Vec when the collection must change length.

## 11. Choosing the right type

| Data | Reasonable type | Why |
|---|---|---|
| Age (known range) | u8 | Nonnegative and small |
| Temperature in whole degrees | i16 | Can be negative |
| User count | u32 or u64 | Choose for expected scale |
| Index into an array | usize | Matches indexing APIs |
| Measurement with fractions | f64 | Fractional values |
| Verified email flag | bool | True or false |
| Letter grade | char | One Unicode scalar value |
| Five marks | [u8; 5] | Same element type and known length |
| Small mixed report | (&str, f64, bool) | Several related values |
| Display name | String or &str | UTF-8 text |

Choose for the domain's range and semantics, not just the smallest byte count. Validate inputs and handle arithmetic errors; a type by itself does not validate every business rule.

## 12. Practice and mini-project

Follow the [exercises](./EXERCISES.md), then compare with [solutions](./SOLUTIONS.md). Use the [quick reference](./CHEATSHEET.md) when revising. The included source is a **student result calculator** using fixed marks, an array, a tuple, unsigned integer arithmetic, a floating-point average, a boolean and a character.

Expected output for the included program:

```text
Student Result
Name: Alex
Marks: [80, 90, 70, 85, 95]
Total: 420/500
Average: 84.0
Passed: true
Grade: A
```

The example uses fixed marks in the range 0–100. Its grade policy is computed using a short if/else preview of Day 05. It is a learning tool, not a real academic grading system.

## Completion checklist

- [ ] I understand bits, bytes and the integer range formulas.
- [ ] I understand how the same bit pattern can mean different signed and unsigned values.
- [ ] I attempted integer experiments A–F and understand compile-time vs runtime failures.
- [ ] I compared checked, wrapping, saturating and overflowing operations.
- [ ] I tried as, From and TryFrom and understand conversion loss.
- [ ] I completed floating-point experiments G–I and understand precision.
- [ ] I can explain bool, char, &str and String at a basic level.
- [ ] I created and destructured tuples.
- [ ] I created, mutated and safely accessed arrays.
- [ ] I attempted the mini-project and knowledge check independently.

## Further reading

- [The Rust Book — Data types](https://doc.rust-lang.org/book/ch03-02-data-types.html)
- [Rust Reference — Numeric casts and operators](https://doc.rust-lang.org/reference/expressions/operator-expr.html)
- [Rust standard library — u8 and arithmetic methods](https://doc.rust-lang.org/std/primitive.u8.html)
- [Rust standard library — char](https://doc.rust-lang.org/std/primitive.char.html)
- [Rust standard library — arrays](https://doc.rust-lang.org/std/primitive.array.html)
- [Rust standard library — TryFrom](https://doc.rust-lang.org/std/convert/trait.TryFrom.html)

**Next:** [Day 04 — Functions, parameters, return values and expressions](../day-04-functions/README.md). [Course index](../README.md).
