# Day 03 — Exercises and assessment

[Lesson](./README.md) | [Solutions (try first)](./SOLUTIONS.md) | [Quick reference](./CHEATSHEET.md)

Use your separate data_types practice project. Predict the output before running each example. Read errors, fix the code, and try again. Do the mini-project before viewing the course source.

## 1. Calculate integer ranges

Using the formulas from the lesson, calculate the minimum, maximum and memory size for i8, u8, i16 and u16. Verify using MIN, MAX and std::mem::size_of.

## 2. Read binary and two's complement

Predict the unsigned and signed interpretations of these eight-bit patterns:
- 00101010
- 10000000
- 11111110
- 11111111

Test with binary literals and as i8.

## 3. Diagnose integer failures

Run and fix these individually; explain the reason for each failure.

```rust,compile_fail
fn main() {
    let users: u8 = 300;
    println!("{users}");
}
```

```rust,compile_fail
fn main() {
    let temperature: u8 = -15;
    println!("{temperature}");
}
```

```rust,compile_fail
fn main() {
    let signed: i32 = 5;
    let unsigned: u32 = 10;
    println!("{}", signed + unsigned);
}
```

For the last example, choose a type that can hold every i32 and every u32 value, then convert both before adding.

## 4. Explore overflow

Starting with 250u8, add 10 using checked_add, wrapping_add, saturating_add and overflowing_add. Predict each result. Then subtract 1 from 0u8 using the corresponding methods.

Explain the distinction between an out-of-range literal, a runtime debug panic, and release wrapping.

## 5. Safe conversions

1. Convert 300u16 to u8 using as. What value results?
2. Try u8::try_from(300u16) and u8::try_from(42u16).
3. Convert a positive i32 and an i64 into a common type without narrowing either input.
4. Parse the text "256" as u8 and as u16. Compare the results.

## 6. Floating-point precision and division

Predict each result:

```rust
fn main() {
    println!("{}", 7 / 2);
    println!("{}", 7.0 / 2.0);
    println!("{}", 0.1f64 + 0.2);
    println!("{}", (0.1f64 + 0.2) == 0.3);
    println!("{:.2}", 1.0 / 3.0);
}
```

Calculate an average for the integer marks 81, 90 and 74. Convert before dividing so the answer retains the fractional part, then display two decimal places.

## 7. Booleans

Given an account flag, verified email flag and account suspension flag, calculate whether access should be allowed. A user must have an account and verified email and must not be suspended.

Try all four outcomes for the two other flags when has_account is true. Use only && and ! for now.

## 8. Unicode and strings

Create char values for A, અ and 🦀. Print their size in bytes and their UTF-8 encoded length. Then use a string containing all three and compare len() with chars().count().

Explain why 'AB' and "A" cannot be used as a char literal or value.

## 9. Tuples

Create a tuple containing a nickname, age, average score and passed status. Print it using tuple indexing. Destructure it into named bindings and print again. Make a mutable coordinate tuple and change only its first field.

## 10. Arrays

1. Create a [u8; 5] array of marks.
2. Print the first and last mark and length.
3. Change the second mark using mut.
4. Create a three-element array initialized with the same value.
5. Use get to inspect a valid and invalid index.
6. Explain why a four-element array cannot replace a three-element array of the same element type.

Avoid loops for now; they are taught on Day 06.

## 11. Mini-project — Student result calculator

Use hard-coded data to focus on types rather than user input or loops. Use meaningful names and explicit annotations at least where they illustrate a type choice.

Requirements:
- A student's name (&str).
- Five integer marks, stored in [u8; 5]. Use 80, 90, 70, 85 and 95 for the first run.
- A constant for 100 maximum marks per subject and a pass threshold of 40.0.
- Sum using a sufficiently wide integer type; a u8 cannot store a total of 420. Convert each mark before addition.
- Compute total possible marks based on the array length.
- Compute average as f64, converting before dividing.
- Determine whether the average meets the pass threshold with a boolean.
- Store a mixed-type report tuple containing name, average, passed status and grade.
- Grade policy for this example: A >= 80, B >= 60, C >= 40, F otherwise. You may use a tiny if/else expression as a preview of Day 05, or first print the other fields without a grade and add it after reading the solution.
- Print the report with one decimal place for the average.

Expected first run:

```text
Student Result
Name: Alex
Marks: [80, 90, 70, 85, 95]
Total: 420/500
Average: 84.0
Passed: true
Grade: A
```

Change the marks to [0, 0, 0, 0, 0] and [100, 100, 100, 100, 100]. Check totals 0 and 500, averages 0.0 and 100.0, and grades F and A. Use marks in 0–100 for this exercise; input validation comes later.

Run cargo fmt, cargo check and cargo run. After attempting your own version, compare with [src/main.rs](./src/main.rs).

## 12. Knowledge check

1. How many different patterns can 8 bits represent?
2. Why does i8 have one more negative value than positive values?
3. What is the difference between u32 and i32?
4. Why does i32 + i64 fail without conversion?
5. What happens when 256 is written directly into a u8 binding?
6. What happens to runtime overflow by default in debug and release builds?
7. How do checked_add, wrapping_add, saturating_add and overflowing_add differ?
8. Why can 300u16 as u8 return 44?
9. When would TryFrom be preferable to as?
10. What is the difference between integer and floating-point division?
11. Why might 0.1 + 0.2 not equal 0.3 exactly?
12. How many bytes does bool occupy? What values may it represent?
13. Why is char always four bytes but text can take different UTF-8 byte lengths?
14. How do &str and String differ?
15. What is the difference between tuples and arrays?
16. What does [u8; 5] mean?
17. How does array get differ from indexing with square brackets?
18. What makes a single-element tuple different from a parenthesized value?

[Compare your answers](./SOLUTIONS.md) after making an independent attempt.
