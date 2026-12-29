# Day 05 — Conditions and Control Flow

[Course home](../../README.md) · [Day 04](../day-04-functions/README.md) · [Course index](../README.md)

**Level:** Beginner · **Suggested study time:** 2–3 hours, at your own pace.

Today we learn how to make decisions. Day 03 introduced data types and Boolean values; Day 04 introduced functions and expressions. Day 05 connects those ideas.

## Learning outcomes

- Compare compatible values and understand Boolean conditions.
- Use if, else, else if and nested decisions.
- Combine conditions with AND, OR and NOT and understand short-circuit evaluation.
- Distinguish compiler errors, runtime panics and logic bugs.
- Return values and tuples from conditional expressions.
- Use match, exhaustive patterns, alternatives, inclusive ranges, tuple patterns and guards.
- Use guard clauses and early returns.
- Build and test an order discount calculator with clearly stated business rules.

## Start here

From the course root:

```bash
cd 01-fundamentals/day-05-control-flow
cargo run
cargo test
```

For independent practice, create a package outside the course repository:

```powershell
cd "$HOME/rust-learning"
cargo new day_05_control_flow --edition 2024
cd day_05_control_flow
```

Open a code editor and replace src/main.rs with one complete example at a time. Run cargo check to check types and cargo run to see output. Examples marked intentionally broken should fail; restore working code between experiments. A should-panic example intentionally panics at runtime. Prefer reading the exact compiler diagnostic rather than memorizing an error number.

[Exercises](./EXERCISES.md) · [Solutions](./SOLUTIONS.md) · [Quick reference](./CHEATSHEET.md)

## 1. Comparison operators

A comparison produces a bool. Rust does not implicitly treat a nonzero integer or a nonempty string as true.

| Operator | Meaning | Example | Result |
|---|---|---|---|
| == | Equal | 10 == 10 | true |
| != | Not equal | 10 != 20 | true |
| > | Greater | 10 > 20 | false |
| < | Less | 10 < 20 | true |
| >= | Greater or equal | 18 >= 18 | true |
| <= | Less or equal | 10 <= 5 | false |

The equals sign alone is an assignment operator (or part of let binding syntax); double equals is a comparison.

```rust
fn main() {
    assert!(10 == 10);
    assert!(10 != 20);
    assert!(10 < 20);
    assert!(18 >= 18);
    assert!(10 <= 10);
}
```

## 2. if and else

```rust
fn main() {
    let age: u8 = 20;

    if age >= 18 {
        println!("Eligible");
    } else {
        println!("Not eligible");
    }
}
```

Output: Eligible. This is a made-up eligibility rule for practice, not a real-world legal rule.

```text
evaluate condition
          /        \
       true        false
        |            |
     if block    else block
          \        /
         continue
```

An if condition must evaluate to bool. Parentheses around the condition are normally unnecessary, but braces around the body are required. If a false condition has no else, the body is skipped and execution continues.

## 3. Comparison experiments: predict, run, explain

These are the experiments from our learning session.


### A — Inclusive boundary

```rust
fn main() {
    let age: u8 = 18;
    if age >= 18 {
        println!("Eligible");
    }
}
```

Prints Eligible. The equality case is included.


### B — Strict boundary

```rust
fn main() {
    let age: u8 = 18;
    if age > 18 {
        println!("Eligible");
    }
}
```

Compiles and prints nothing. The condition is false.


### C — Integer is not a Boolean

```rust,compile_fail
fn main() {
    let number = 10;
    if number {
        println!("Success");
    }
}
```

Intentionally broken: the condition is an integer, not bool. Write an explicit comparison such as number != 0.


### D — Equality

```rust
fn main() {
    let number = 10;
    if number == 10 {
        println!("Success");
    }
}
```

Prints Success.


### E — Assignment instead of comparison

```rust,compile_fail
fn main() {
    let mut number = 10;
    if number = 10 {
        println!("Success");
    }
}
```

Intentionally broken: assignment evaluates to unit, not bool. Even a mutable binding cannot make this a valid Boolean condition. Without mut, reassigning would also violate immutability. Use ==.


### F — Different integer types

```rust,compile_fail
fn main() {
    let a: i32 = 10;
    let b: u8 = 10;
    if a == b {
        println!("Both are equal");
    }
}
```

Intentionally broken: these integer types do not have a direct equality comparison. Convert explicitly in a lossless direction.


```rust
fn main() {
    let a: i32 = 10;
    let b: u8 = 10;
    if a == i32::from(b) {
        println!("Both are equal");
    }
}
```

Every u8 value fits in i32. Not every i32 fits in u8. Avoid blindly casting values into smaller types.

## 4. Logical operators

| Operator | Meaning |
|---|---|
| && | Logical AND: both conditions must be true |
| \|\| | Logical OR: at least one condition must be true |
| ! | Logical NOT: reverse a bool |

| A | B | A AND B | A OR B | NOT A |
|---|---|---|---|---|
| true | true | true | true | false |
| true | false | false | true | false |
| false | true | false | true | true |
| false | false | false | false | true |

Use parentheses when grouping mixed operators improves clarity. Comparisons generally bind more tightly than &&, which binds more tightly than ||. Do not confuse lazy Boolean operators with the eager bitwise operators & and | (which also work on bool but evaluate both operands). In a pattern, a single | means alternatives, not Boolean OR.


### A — AND

```rust
fn main() {
    let age = 20;
    let has_id = false;
    if age >= 18 && has_id {
        println!("Allowed");
    } else {
        println!("Denied");
    }
}
```

Prints Denied: the ID condition is false.


### B — OR

```rust
fn main() {
    let is_admin = false;
    let is_moderator = true;
    if is_admin || is_moderator {
        println!("Access granted");
    }
}
```

Prints Access granted: one condition is enough.


### C — NOT

```rust
fn main() {
    let is_blocked = false;
    if !is_blocked {
        println!("Welcome");
    }
}
```

Prints Welcome.


### D — Multiple conditions

```rust
fn main() {
    let age = 20;
    let has_id = true;
    let is_blocked = true;
    if age >= 18 && has_id && !is_blocked {
        println!("Allowed");
    } else {
        println!("Denied");
    }
}
```

Prints Denied: !is_blocked evaluates to false. This is only a conditional-logic illustration, not a complete authorization system.


## 5. Short-circuit evaluation

Rust evaluates && and || left to right. If the left operand already determines the result, the right operand is not evaluated. It is still type-checked at compile time.

| Expression | Evaluate right-hand operand? |
|---|---|
| false AND expression | No |
| true AND expression | Yes |
| true OR expression | No |
| false OR expression | Yes |


### E — Safe division guard

```rust
fn main() {
    let a = 10;
    let b = 0;
    if b != 0 && a / b > 2 {
        println!("Success");
    } else {
        println!("Failed");
    }
}
```

Prints Failed. The right-hand division is never evaluated because the left condition is false.


### F — Reversed guard

```rust,should_panic
fn reversed(a: u32, b: u32) -> bool {
    a / b > 2 && b != 0
}

fn main() {
    let divisor = std::hint::black_box(0u32);
    println!("{}", reversed(10, divisor));
}
```

Intentionally panics at runtime. We use a function parameter and black_box here to demonstrate a runtime zero divisor rather than rely on whether the compiler diagnoses a statically obvious division by zero. The division is attempted before the guard. With a literal or known zero divisor, Rust may diagnose unconditional panic at compile time. Signed integer division also has an overflow case: MIN / -1. These examples use unsigned types to focus on the zero guard.


```rust
fn observe(value: bool) -> bool {
    println!("Right side ran");
    value
}

fn main() {
    let left = false;
    assert!(!(left && observe(true)));
    let left = true;
    assert!(left || observe(false));
    assert!(left && observe(true));
}
```

Only the last call to observe runs. Short-circuiting prevents evaluation, not compilation/type checking.

## 6. else if and nesting

A linked if / else if / else chain selects the first matching branch. Independent if statements are separately evaluated.

```rust
fn main() {
    let marks = 75;
    if marks >= 90 {
        println!("Grade A");
    } else if marks >= 75 {
        println!("Grade B");
    } else if marks >= 60 {
        println!("Grade C");
    } else if marks >= 40 {
        println!("Grade D");
    } else {
        println!("Fail");
    }
}
```

Output: Grade B. The thresholds must be checked highest-first in this design. For real input, validate the marks range first.


### A — Independent conditions

```rust
fn main() {
    let marks = 95;
    if marks >= 90 {
        println!("Grade A");
    }
    if marks >= 75 {
        println!("Grade B");
    }
    if marks >= 60 {
        println!("Grade C");
    }
}
```

Prints Grade A, Grade B and Grade C on separate lines. Each if is evaluated.


### B — Linked conditions

```rust
fn main() {
    let marks = 95;
    if marks >= 90 {
        println!("Grade A");
    } else if marks >= 75 {
        println!("Grade B");
    } else if marks >= 60 {
        println!("Grade C");
    }
}
```

Prints only Grade A.


### C — Logical bug: wrong order

```rust
fn main() {
    let marks = 95;
    if marks >= 40 {
        println!("Grade D");
    } else if marks >= 60 {
        println!("Grade C");
    } else if marks >= 75 {
        println!("Grade B");
    } else if marks >= 90 {
        println!("Grade A");
    }
}
```

Valid Rust, wrong business result: prints Grade D. The first true branch wins. This is why tests matter.


### D — Nested decisions

```rust
fn main() {
    let is_logged_in = true;
    let is_admin = false;
    if is_logged_in {
        if is_admin {
            println!("Admin Dashboard");
        } else {
            println!("User Dashboard");
        }
    } else {
        println!("Please log in");
    }
}
```

Prints User Dashboard. First evaluate the outer condition, then the inner condition only if the outer condition is true.


### Three different kinds of problems

| Problem | When it happens | Example |
|---|---|---|
| Compile error | Before execution | if condition is an integer |
| Runtime panic | During execution | Divide by a runtime zero divisor |
| Logic bug | Program runs but produces wrong result | Grading thresholds in the wrong order |

## 7. if as an expression

A block without a trailing semicolon on its final expression can produce a value. Conditional expressions select a block, and that block's result becomes the value of the if expression. Rust checks compatible branch types, even if a condition is known at compile time.

```rust
fn main() {
    let age = 20;
    let status = if age >= 18 {
        "Adult"
    } else {
        "Minor"
    };
    assert_eq!(status, "Adult");
}
```

Notice the semicolon after the entire let statement differs from adding a semicolon inside a value-producing branch.


### A — Matching result types

```rust
fn main() {
    let number = 10;
    let result = if number > 5 {
        100
    } else {
        200
    };
    assert_eq!(result, 100);
}
```

Result is 100.


### B — Incompatible types

```rust,compile_fail
fn main() {
    let number = 10;
    let result = if number > 5 {
        100
    } else {
        "Small"
    };
    println!("{result}");
}
```

Intentionally broken: integer versus string slice.


### C — Trailing semicolon inside a branch

```rust,compile_fail
fn main() {
    let number = 10;
    let result = if number > 5 {
        100;
    } else {
        200
    };
    println!("{result}");
}
```

Intentionally broken: the first block produces unit while the second produces an integer.


### D — Missing else

```rust,compile_fail
fn main() {
    let number = 10;
    let result = if number > 5 {
        100
    };
    println!("{result}");
}
```

Intentionally broken: if without else has an implicit unit result for the false path; a non-unit then branch is not permitted.


### E — Function returning the selected value

```rust
fn get_discount(amount: u32) -> u32 {
    if amount >= 1000 {
        20
    } else if amount >= 500 {
        10
    } else {
        0
    }
}

fn main() {
    assert_eq!(get_discount(750), 10);
    println!("Discount: {}%", get_discount(750));
}
```

Prints Discount: 10%. These thresholds are a small lesson example; the mini-project uses different thresholds stated below.


### F — Returning a tuple

```rust
fn check_number(number: i32) -> (bool, &'static str) {
    if number > 0 {
        (true, "Positive")
    } else {
        (false, "Zero or negative")
    }
}

fn main() {
    let (status, message) = check_number(-10);
    println!("Status: {status}");
    println!("Message: {message}");
}
```

Prints Status: false and Message: Zero or negative. String literals can be borrowed for the entire program, expressed here as &'static str. Lifetimes are a later topic.


## 8. match: pattern matching

A match expression examines a value, tries arms from top to bottom, and evaluates the first matching pattern whose optional guard is true.

```rust
fn main() {
    let day = 3;
    match day {
        1 => println!("Monday"),
        2 => println!("Tuesday"),
        3 => println!("Wednesday"),
        4 => println!("Thursday"),
        5 => println!("Friday"),
        6 => println!("Saturday"),
        7 => println!("Sunday"),
        _ => println!("Invalid day"),
    }
}
```

Output: Wednesday.

| Syntax | Meaning |
|---|---|
| match value | Examine a value (the scrutinee) |
| 1 => expression | Match the literal 1 and evaluate the arm |
| _ | Wildcard: match any remaining value, without binding it |
| n | Bind a matching value to a variable named n |
| 1 \| 2 | Alternative patterns |
| 1..=5 | Inclusive range pattern |
| pattern if condition | Match guard |

Arms usually end with a comma; a block-bodied arm can omit it, although consistent commas make code easy to read. Rust does not fall through into later arms.


### A — Exhaustiveness, not a typing problem

```rust,compile_fail
fn main() {
    let number: i32 = 2;
    match number {
        1 => println!("One"),
        2 => println!("Two"),
        3 => println!("Three"),
    }
}
```

Intentionally broken: even though the value is 2, the match does not cover the entire i32 type. Literal patterns infer their compatible types; they do not need to be annotated. The missing cases are the problem.


```rust
fn main() {
    let number: i32 = 2;
    let word = match number {
        1 => "One",
        2 => "Two",
        3 => "Three",
        _ => "Other number",
    };
    assert_eq!(word, "Two");

    let status = true;
    let word = match status {
        true => "Active",
        false => "Inactive",
    };
    assert_eq!(word, "Active");
}
```

The Boolean match is exhaustive without a wildcard. A wildcard is useful when named patterns leave other possible inputs uncovered, but it is not universally required.


### B — Multiple patterns

```rust
fn main() {
    let day = 6;
    match day {
        1 | 2 | 3 | 4 | 5 => println!("Working day"),
        6 | 7 => println!("Weekend"),
        _ => println!("Invalid day"),
    }
}
```

Prints Weekend. The pattern alternatives use one vertical bar, not ||.


### C — Inclusive ranges

```rust
fn main() {
    let marks = 85;
    match marks {
        90..=100 => println!("Grade A"),
        75..=89 => println!("Grade B"),
        60..=74 => println!("Grade C"),
        40..=59 => println!("Grade D"),
        0..=39 => println!("Fail"),
        _ => println!("Invalid marks"),
    }
}
```

Prints Grade B. Range patterns include both endpoints. The fallback catches marks outside 0–100.


### D — Match expression

```rust
fn main() {
    let number = 2;
    let result = match number {
        1 => "One",
        2 => "Two",
        _ => "Unknown",
    };
    assert_eq!(result, "Two");
}
```

The result is Two.


### E — Different arm types

```rust,compile_fail
fn main() {
    let number = 2;
    let result = match number {
        1 => "One",
        2 => 200,
        _ => "Unknown",
    };
    println!("{result}");
}
```

Intentionally broken: integer and &str arms are incompatible. All arm result types are checked, regardless of which arm would execute.


```rust
fn main() {
    let number = 2;
    let result = match number {
        1 => "One",
        2 => "200",
        _ => "Unknown",
    };
    assert_eq!(result, "200");
}
```

### F — Tuple patterns

```rust
fn main() {
    let user = (true, false);
    match user {
        (true, true) => println!("Admin Dashboard"),
        (true, false) => println!("User Dashboard"),
        (false, _) => println!("Please log in"),
    }
}
```

Prints User Dashboard. The last arm covers both possibilities for the second Boolean.


### G — Pattern guards

```rust
fn main() {
    let number = 15;
    match number {
        n if n > 0 => println!("Positive"),
        n if n < 0 => println!("Negative"),
        _ => println!("Zero"),
    }
}
```

Prints Positive. A guard is evaluated after its pattern matches. The _ arm is needed for exhaustiveness: guards are not used as proof of exhaustive coverage, even when they appear to cover every possible value.


### H — Guard without fallback

```rust,compile_fail
fn main() {
    let number = 15;
    match number {
        n if n > 0 => println!("Positive"),
        n if n <= 0 => println!("Non-positive"),
    }
}
```

Intentionally broken: the guards do not establish exhaustiveness.


### I — Arm ordering

```rust
fn main() {
    let number = 2;
    let result = match number {
        _ => "Any number",
        2 => "Two",
    };
    assert_eq!(result, "Any number");
}
```

This compiles under normal compiler settings but warns about an unreachable pattern. The wildcard matches every value and shadows the next arm. Put fallback patterns last.


### Destructure and bind data

```rust
fn main() {
    let pair = (5, 10);
    let sum = match pair {
        (0, right) => right,
        (left, right) => left + right,
    };
    assert_eq!(sum, 15);
}
```

### if versus match

Use if for Boolean conditions and comparisons between computed values. Use match for distinct patterns, ranges, destructuring, and checking all cases. An if/else chain can often express the same behavior, but match adds exhaustive checking of patterns. Later lessons introduce enums, Option, Result and if let.

## 9. Early returns and guard clauses

An explicit return exits the current function immediately; it does not necessarily exit the whole program. This builds on Day 04. Use a guard clause to handle rejection or special cases before the ordinary path.

```rust
fn check_access(age: u8, is_blocked: bool) -> &'static str {
    if is_blocked {
        return "Account blocked";
    }

    if age < 18 {
        return "Underage";
    }

    "Access granted"
}

fn main() {
    assert_eq!(check_access(20, true), "Account blocked");
    assert_eq!(check_access(17, false), "Underage");
    assert_eq!(check_access(18, false), "Access granted");
}
```

The order of guards also determines the reported reason if more than one rejection condition holds. This is an educational example, not a complete real-world authentication or authorization system.

## 10. Mini-project: Order discount calculator

Try this independently before opening [the reference source](./src/main.rs) or [solutions](./SOLUTIONS.md).

### Business rules

| Condition | Result |
|---|---|
| Blocked customer | Order rejected, no quote printed |
| Amount is zero | Invalid order, no quote printed |
| Amount >= 5000 | 20% discount |
| Amount >= 2000 | 10% discount |
| Amount >= 1000 | 5% discount |
| Amount below 1000 | No discount |

All amounts are whole rupees in this exercise, and discounts round down to the nearest whole rupee using integer division. The blocked-customer check takes priority when both validation rules fail.

Write these functions:

- discount_percentage(amount: u32) -> u32
- check_order(amount: u32, is_blocked: bool) -> &'static str
- calculate_order(amount: u32) -> (u32, u32, u32) — original, discount, final
- print_order(amount: u32, is_blocked: bool) — check eligibility first, then print the quote
- main() — provide sample inputs.

For amount 5000 and an unblocked customer:

```text
Order Status: Accepted
Original Amount: 5000
Discount: 1000
Final Amount: 4000
```

Widen the intermediate multiplication to u64 before multiplying. A 20% or smaller discount is never larger than the original u32 amount; converting the result back to u32 is safe under the stated rules. The calculation function itself does not validate customer eligibility; the reporting function checks before calling it. Real payment software needs currency minor units, explicit rounding policy, stronger domain types, and appropriate validation; this is not a checkout implementation.

The reference also separates building a report into order_report so rejection output can be tested without capturing stdout. Test every threshold immediately below, exactly at, and above it. Test blocked customers, zero, and u32::MAX. Confirm that rejected orders do not display a quote.

Run cargo test to see the tests of business rules and program output.

## Completion checklist

- [ ] I can write comparisons and explain why conditions require bool.
- [ ] I can combine Boolean values and explain short-circuiting.
- [ ] I understand independent if statements versus an else-if chain.
- [ ] I can identify compiler errors, runtime panics and logical bugs.
- [ ] I can return values and tuples from conditional expressions.
- [ ] I understand exhaustive matching, pattern alternatives, ranges, guards and arm order.
- [ ] I understand explicit early returns and guard clauses.
- [ ] I implemented and tested the mini-project myself.
- [ ] I attempted the exercises and assessment before checking the answers.

## Further reading

- [The Rust Book — Control flow](https://doc.rust-lang.org/book/ch03-05-control-flow.html)
- [The Rust Book — match control flow](https://doc.rust-lang.org/book/ch06-02-match.html)
- [The Rust Book — Pattern syntax](https://doc.rust-lang.org/book/ch19-03-pattern-syntax.html)
- [Rust Reference — if expressions](https://doc.rust-lang.org/reference/expressions/if-expr.html)
- [Rust Reference — match expressions](https://doc.rust-lang.org/reference/expressions/match-expr.html)

**Next:** Day 06 — Loops and iteration (planned; not yet published). [Course index](../README.md).
